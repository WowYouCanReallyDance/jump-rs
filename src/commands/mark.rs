use std::path::Path;

use crate::config::Config;
use crate::error::{AppError, AppResult};
use crate::paths;
use crate::store::Store;

pub async fn run(tag: &str, path: &Path, store: &mut Store, cfg: &Config) -> AppResult<()> {
    validate_tag(tag)?;

    let resolved = paths::resolve(path)?;
    let path = resolved
        .to_str()
        .ok_or_else(|| AppError::InvalidPath(resolved.display().to_string()))?;

    store.mark(tag, path);
    store.save(&cfg.store_path()?).await?;

    println!("已标记 {tag} -> {path}");
    Ok(())
}

fn validate_tag(tag: &str) -> AppResult<()> {
    if tag.is_empty() {
        return Err(AppError::invalid_args("tag 不能为空"));
    }
    if tag.starts_with('-') {
        return Err(AppError::invalid_args(format!("tag 不能以 `-` 开头：{tag}")));
    }
    if tag.contains('#') {
        return Err(AppError::invalid_args(format!(
            "tag 不能包含 `#`（保留给路径选择符 tag#N）：{tag}"
        )));
    }
    Ok(())
}
