use std::path::{Path, PathBuf};

pub fn expand_home(input: &str) -> PathBuf {
    if input == "~" {
        return std::env::var("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from(input));
    }
    if let Some(rest) = input.strip_prefix("~/")
        && let Ok(home) = std::env::var("HOME")
    {
        return PathBuf::from(home).join(rest);
    }
    PathBuf::from(input)
}

pub fn expand_global_root(default_root: &str) -> PathBuf {
    if let Ok(ai_workspace) = std::env::var("AI_WORKSPACE")
        && !ai_workspace.trim().is_empty()
    {
        return PathBuf::from(ai_workspace);
    }
    expand_home(default_root)
}

pub fn normalize_path_for_state(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

pub fn xdg_config_home() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.trim().is_empty()
    {
        return PathBuf::from(xdg);
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".config");
    }
    PathBuf::from(".config")
}
