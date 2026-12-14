//! Persistent settings (app config dir / settings.json).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// Language of backend messages (errors shown in the UI). Set by the UI.
static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn set_english(on: bool) {
    ENGLISH.store(on, Ordering::Relaxed);
}

/// Picks the Hungarian or the English text.
pub fn tr(hu: &str, en: &str) -> String {
    if ENGLISH.load(Ordering::Relaxed) { en.to_string() } else { hu.to_string() }
}

pub const DIFF_TOOL_ARGS_DEFAULT: &str = "\"$LOCAL\" \"$REMOTE\"";

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    /// Path of git.exe; empty = "git" from PATH.
    pub git_path: String,
    /// Default parent directory for cloned repositories.
    pub git_root_path: String,
    /// "dark" | "light" | "system"
    pub theme: String,
    /// "auto" | "hu" | "en"
    pub ui_language: String,
    /// AI features on / off (off: no AI provider is ever called)
    pub ai_enabled: bool,
    /// "anthropic" | "deepseek" | "claude-cli" | "ollama" (the local Claude Code CLI with its own login)
    pub ai_provider: String,
    /// Path of the `claude` executable; empty = look it up
    pub claude_cli_path: String,
    pub anthropic_api_key: String,
    pub ai_model: String,
    pub deepseek_api_key: String,
    pub deepseek_model: String,
    /// Ollama server address (empty = http://localhost:11434)
    pub ollama_url: String,
    /// Local model run by Ollama, e.g. "qwen3:30b-a3b"
    pub ollama_model: String,
    /// Context window asked from Ollama (tokens)
    pub ollama_ctx: u32,
    /// Language of AI generated text: "hu" | "en"
    pub ai_language: String,
    /// "conventional" | "simple" | "detailed"
    pub commit_style: String,
    pub recent_repos: Vec<String>,
    pub open_repos: Vec<String>,
    pub active_repo: String,
    /// Pull button: "merge" | "rebase" | "ff" | "ask" (show the dialog every time)
    pub pull_mode: String,
    pub pull_autostash: bool,
    /// "split" | "unified"
    pub diff_mode: String,
    pub diff_context: u32,
    pub diff_ignore_ws: bool,
    pub diff_wrap: bool,
    pub log_limit: u32,
    pub font_size: u32,
    /// External compare tool (e.g. DiffStar); empty = no external tool
    pub diff_tool_path: String,
    /// Its arguments; $LOCAL = old side, $REMOTE = new side
    pub diff_tool_args: String,
    /// Folder with the installers (empty = update::UPDATE_SERVER_DEFAULT)
    pub update_server: String,
    /// Look for a new version at startup
    pub update_check: bool,
    /// Version the user chose to skip ("Skip this version")
    pub update_skip: String,
    /// Private SSH key used for git over SSH (empty = ssh's own defaults / agent)
    pub ssh_key_path: String,
    /// Zoom of the whole UI (1.0 = 100%)
    pub zoom: f64,
    /// UI layout state saved by the frontend (panel sizes, last folders...)
    pub ui_state: HashMap<String, String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            git_path: String::new(),
            git_root_path: String::new(),
            theme: "dark".into(),
            ui_language: "auto".into(),
            ai_enabled: true,
            ai_provider: "anthropic".into(),
            claude_cli_path: String::new(),
            anthropic_api_key: String::new(),
            ai_model: "claude-opus-5-5".into(),
            deepseek_api_key: String::new(),
            deepseek_model: "deepseek-flash".into(),
            ollama_url: String::new(),
            ollama_model: String::new(),
            ollama_ctx: crate::ollama::DEFAULT_CTX,
            ai_language: "hu".into(),
            commit_style: "conventional".into(),
            recent_repos: vec![],
            open_repos: vec![],
            active_repo: String::new(),
            pull_mode: "merge".into(),
            pull_autostash: true,
            diff_mode: "split".into(),
            diff_context: 3,
            diff_ignore_ws: false,
            diff_wrap: false,
            log_limit: 1500,
            font_size: 13,
            diff_tool_path: String::new(),
            diff_tool_args: DIFF_TOOL_ARGS_DEFAULT.into(),
            update_server: String::new(),
            update_check: true,
            update_skip: String::new(),
            ssh_key_path: String::new(),
            zoom: 1.0,
            ui_state: HashMap::new(),
        }
    }
}

impl Settings {
    /// API key of the selected AI provider.
    pub fn ai_key(&self) -> &str {
        match self.ai_provider.as_str() {
            "deepseek" => &self.deepseek_api_key,
            "claude-cli" => &self.claude_cli_path,
            "ollama" => &self.ollama_url,
            _ => &self.anthropic_api_key,
        }
    }

    /// Model id of the selected AI provider.
    pub fn ai_model_id(&self) -> &str {
        match self.ai_provider.as_str() {
            "deepseek" => &self.deepseek_model,
            "ollama" => &self.ollama_model,
            _ => &self.ai_model,
        }
    }
}

pub struct SettingsStore {
    pub path: PathBuf,
    pub data: Mutex<Settings>,
}

impl SettingsStore {
    pub fn load(dir: PathBuf) -> Self {
        let path = dir.join("settings.json");
        let data = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
            .unwrap_or_default();
        crate::ollama::set_ctx(data.ollama_ctx);
        SettingsStore { path, data: Mutex::new(data) }
    }

    pub fn get(&self) -> Settings {
        self.data.lock().unwrap().clone()
    }

    pub fn save(&self, s: Settings) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(&s).map_err(|e| e.to_string())?;
        std::fs::write(&self.path, json).map_err(|e| e.to_string())?;
        crate::ollama::set_ctx(s.ollama_ctx);
        *self.data.lock().unwrap() = s;
        Ok(())
    }
}
