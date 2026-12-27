use std::path::PathBuf;

use clapfig::{Clapfig, Schema, SearchPath};
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

/// 数据目录（默认 `~/.jump-rs`，可用 `JUMP_HOME` 环境变量覆盖）。
pub fn data_dir() -> AppResult<PathBuf> {
    if let Some(dir) = std::env::var_os("JUMP_HOME") {
        return Ok(PathBuf::from(dir));
    }
    let mut dir = dirs::home_dir().ok_or(AppError::NoHomeDir)?;
    dir.push(".jump-rs");
    Ok(dir)
}

/// 应用配置，由 clapfig 从 `~/.jump-rs/jump-rs.toml` + `JUMP__*` 环境变量加载。
#[derive(Debug, Clone, Schema, Serialize, Deserialize)]
pub struct Config {
    /// 数据存储文件名（位于数据目录下）
    #[clapfig(default = "store.json")]
    pub store_file: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            store_file: "store.json".to_owned(),
        }
    }
}

impl Config {
    pub fn load() -> AppResult<Self> {
        let dir = data_dir()?;
        std::fs::create_dir_all(&dir)?;
        Clapfig::typed::<Config>()
            .app_name("jump-rs")
            .env_prefix("JUMP")
            .search_paths(vec![SearchPath::Path(dir)])
            .load()
            .map_err(|e| AppError::config(e.to_string()))
    }

    pub fn store_path(&self) -> AppResult<PathBuf> {
        Ok(data_dir()?.join(&self.store_file))
    }
}
