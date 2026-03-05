use chrono::{DateTime, Utc};

#[derive(Debug)]
pub enum AppEvent {
    Log(String),
    Oracle(String),
    OracleClear,
}

#[derive(Debug)]
pub struct PromptInput {
    pub content: String,
}

#[derive(Debug)]
pub struct LogMessage {
    pub timestamp: DateTime<Utc>,
    pub content: String,
}

pub struct App {
    pub directory: String,
    pub input: PromptInput,
    pub logs: Vec<LogMessage>,
    pub oracle_logs: Vec<LogMessage>,
    pub input_mode: bool,
    pub should_quit: bool,
    pub config: crate::config::AthanorConfig,
}

impl App {
    pub fn new(directory: String, config: crate::config::AthanorConfig) -> App {
        App {
            directory,
            input: PromptInput { content: String::new() },
            logs: vec![],
            oracle_logs: vec![],
            input_mode: true,
            should_quit: false,
            config,
        }
    }

    pub fn on_tick(&mut self) {
        // Handle tick logic if necessary
    }

    pub fn log_msg(&mut self, msg: String) {
        self.logs.push(LogMessage {
            timestamp: Utc::now(),
            content: msg,
        });
    }

    pub fn log_oracle(&mut self, msg: String) {
        self.oracle_logs.push(LogMessage {
            timestamp: Utc::now(),
            content: msg,
        });
    }

    pub fn submit_intent(&mut self) -> Option<String> {
        let content = self.input.content.trim().to_string();
        self.input.content.clear();
        if content.is_empty() {
            None
        } else {
            Some(content)
        }
    }
}
