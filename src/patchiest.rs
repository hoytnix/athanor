use std::process::Command;
use serde_json::Value;

pub fn resolve_patchiest_command() -> Option<Vec<String>> {
    if let Ok(env_bin) = std::env::var("PATCHIEST_BIN") {
        return Some(vec![env_bin]);
    }

    if let Ok(in_path) = which::which("patchiest") {
        return Some(vec![in_path.to_string_lossy().into_owned()]);
    }

    // Fallback to cargo run for patchiest
    let current_dir = std::env::current_dir().unwrap_or_default();
    let parent = current_dir.parent().unwrap_or(&current_dir);
    let manifest = parent.join("patchiest").join("Cargo.toml");
    
    if manifest.exists() && which::which("cargo").is_ok() {
        return Some(vec![
            "cargo".to_string(),
            "run".to_string(),
            "--quiet".to_string(),
            "--manifest-path".to_string(),
            manifest.to_string_lossy().into_owned(),
            "--".to_string()
        ]);
    }

    None
}

pub fn transmute(payload: &Value, directory: &str) -> String {
    let cmd_parts = match resolve_patchiest_command() {
        Some(cmd) => cmd,
        None => return "ROLLBACK: Critical failure in Patchiest bridge: Rust patchiest binary not found. Set PATCHIEST_BIN or install `patchiest` in PATH.".to_string(),
    };

    let mut command = Command::new(&cmd_parts[0]);
    if cmd_parts.len() > 1 {
        command.args(&cmd_parts[1..]);
    }

    command.current_dir(directory);
    
    use std::io::Write;
    use std::process::Stdio;

    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = match command.spawn() {
        Ok(c) => c,
        Err(e) => return format!("ROLLBACK: Critical failure running patchiest: {}", e),
    };

    if let Some(mut stdin) = child.stdin.take() {
        let json_str = payload.to_string();
        if let Err(e) = stdin.write_all(json_str.as_bytes()) {
            return format!("ROLLBACK: Failed to write to patchiest stdin: {}", e);
        }
    }

    let output = match child.wait_with_output() {
        Ok(out) => out,
        Err(e) => return format!("ROLLBACK: Failed to wait for patchiest: {}", e),
    };

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();

    if !output.status.success() {
        let detail = if !stderr.is_empty() { stderr } else if !stdout.is_empty() { stdout } else { "unknown subprocess error".to_string() };
        return format!("ROLLBACK: Critical failure in Patchiest bridge: {}", detail);
    }

    if stdout.is_empty() {
        "NO_MUTATIONS: Patchiest returned no output.".to_string()
    } else {
        stdout
    }
}
