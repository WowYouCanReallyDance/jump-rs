use std::path::Path;

use crate::config::Config;
use crate::error::{AppError, AppResult};
use crate::i18n;
use crate::paths;
use crate::store::Store;

pub async fn run(tag: &str, path: &Path, store: &mut Store, cfg: &Config) -> AppResult<()> {
    validate_tag(tag)?;

    let resolved = paths::resolve(path)?;
    let path = resolved
        .to_str()
        .ok_or_else(|| AppError::invalid_path(&resolved.display().to_string()))?;

    store.mark(tag, path);
    store.save(&cfg.store_path()?).await?;

    println!(
        "{}",
        i18n::tf("mark.success", &[("tag", tag), ("path", path)])
    );
    Ok(())
}

fn validate_tag(tag: &str) -> AppResult<()> {
    if tag.is_empty() {
        return Err(AppError::invalid_args(i18n::t("mark.error.tag_empty")));
    }
    if tag.starts_with('-') {
        return Err(AppError::invalid_args(i18n::tf(
            "mark.error.tag_dash",
            &[("tag", tag)],
        )));
    }
    if tag.contains('#') {
        return Err(AppError::invalid_args(i18n::tf(
            "mark.error.tag_hash",
            &[("tag", tag)],
        )));
    }
    Ok(())
}
