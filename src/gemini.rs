use reqwest::Client;
use serde_json::{json, Value};
use std::error::Error;
use std::path::Path;
use ignore::WalkBuilder;
use tokio::sync::mpsc::UnboundedSender;
use crate::app::AppEvent;

const GEMINI_API_URL: &str = "https://generativelanguage.googleapis.com/v1alpha/models";
const SYSTEM_PROMPT: &str = "Agentic Alchemist. Issue Dialectic Actions in strict JSON. Supported action in this runtime: MUTATE_CALL with fields: file_path (string), target.name (string), mutations.rename (optional string), mutations.injectArgs (optional object).";

pub async fn consult_oracle(
    prompt: String,
    directory: String,
    api_key: String,
    model: String,
    tx: UnboundedSender<AppEvent>,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let _ = tx.send(AppEvent::OracleClear);
    let _ = tx.send(AppEvent::Log(format!("Consulting Oracle: {}...", &prompt[..std::cmp::min(30, prompt.len())])));

    // Build the system instructions and tools
    let system_instruction = json!({
        "parts": [{"text": SYSTEM_PROMPT}]
    });

    let tools = json!([{
        "functionDeclarations": [
            {
                "name": "list_files",
                "description": "List all files in the directory respecting gitignore.",
            },
            {
                "name": "read_file",
                "description": "Read the contents of a file.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": {"type": "string", "description": "Path to file"}
                    },
                    "required": ["path"]
                }
            },
            {
                "name": "transmute",
                "description": "Apply a mutation payload via Patchiest.",
                "parameters": {
                    "type": "object",
                    "properties": {}, // Accept arbitrary json
                    "description": "JSON payload conforming to Patchiest Protocol"
                }
            }
        ]
    }]);

    let request_body = json!({
        "contents": [{"parts": [{"text": prompt}]}],
        "systemInstruction": system_instruction,
        "tools": tools,
    });

    let url = format!("{}/{}:generateContent?key={}", GEMINI_API_URL, model, api_key);
    let client = Client::new();

    let res = client.post(&url)
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await?;

    if !res.status().is_success() {
        let err_text = res.text().await.unwrap_or_default();
        let _ = tx.send(AppEvent::Log(format!("ERROR: Protocol violation -> {}", err_text)));
        return Ok(());
    }

    let response_json: Value = res.json().await?;
    let mut final_text = String::new();

    // Naive parse of response text and tool calls
    if let Some(candidates) = response_json.get("candidates").and_then(|c| c.as_array()) {
        if let Some(first) = candidates.first() {
            if let Some(content) = first.get("content").and_then(|c| c.get("parts")).and_then(|p| p.as_array()) {
                for part in content {
                    if let Some(text) = part.get("text").and_then(|t| t.as_str()) {
                        final_text.push_str(text);
                    }
                    if let Some(fn_call) = part.get("functionCall") {
                        let name = fn_call.get("name").and_then(|n| n.as_str()).unwrap_or_default();
                        let args = fn_call.get("args").cloned().unwrap_or(json!({}));
                        
                        let _ = tx.send(AppEvent::Log(format!("Action: Executing tool -> {}", name)));
                        
                        let result = match name {
                            "list_files" => {
                                let mut files = vec![];
                                for result in WalkBuilder::new(&directory).build() {
                                    if let Ok(entry) = result {
                                        if entry.file_type().map_or(false, |ft| ft.is_file()) {
                                            files.push(entry.path().to_string_lossy().to_string());
                                        }
                                    }
                                }
                                files.join("\n")
                            },
                            "read_file" => {
                                let path = args.get("path").and_then(|p| p.as_str()).unwrap_or_default();
                                let _ = tx.send(AppEvent::Log(format!("Action: Reading file -> {}", path)));
                                std::fs::read_to_string(Path::new(&directory).join(path)).unwrap_or_else(|e| e.to_string())
                            },
                            "transmute" => {
                                let _ = tx.send(AppEvent::Log(format!("Action: Mutating codebase via patchiest")));
                                crate::patchiest::transmute(&args, &directory)
                            },
                            _ => "Unknown tool".to_string(),
                        };
                        final_text.push_str(&format!("\n[Tool {} returned: {}]", name, result));
                    }
                }
            }
        }
    }

    // Cost logic
    let mut usage_in = 0;
    let mut usage_out = 0;
    if let Some(meta) = response_json.get("usageMetadata") {
        usage_in = meta.get("promptTokenCount").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
        usage_out = meta.get("candidatesTokenCount").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    }

    let cost = crate::config::calculate_cost(usage_in, usage_out);
    let _ = tx.send(AppEvent::Oracle(format!("{}\nIN: {} | OUT: {} | COST: ${:.6}", final_text.trim(), usage_in, usage_out, cost)));
    let _ = tx.send(AppEvent::Log(format!("Success. Cost: ${:.6}", cost)));

    Ok(())
}
