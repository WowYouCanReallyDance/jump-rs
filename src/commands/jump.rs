use crate::config::Config;
use crate::error::{AppError, AppResult};
use crate::i18n;
use crate::store::{self, Store};

pub async fn run(
    tag: &str,
    selector: Option<&str>,
    print: bool,
    store: &mut Store,
    cfg: &Config,
) -> AppResult<()> {
    // 解析 `tag` / `tag#N`，以及第二参数形式的显式选择（补全选中产生）
    let (tag, mut nth) = store::split_tag_selector(tag);

    if let Some(sel) = selector
        && sel != tag
    {
        let n = if let Some(rest) = sel.strip_prefix('#') {
            rest.parse::<usize>().ok()
        } else {
            let (sel_tag, sel_nth) = store::split_tag_selector(sel);
            if sel_tag != tag {
                return Err(AppError::invalid_args(i18n::tf(
                    "jump.error.selector_mismatch",
                    &[("sel", sel), ("tag", tag.as_str())],
                )));
            }
            sel_nth
        };
        match n {
            Some(n) => nth = Some(n),
            _ => {
                return Err(AppError::invalid_args(i18n::tf(
                    "jump.error.invalid_selector",
                    &[("sel", sel)],
                )));
            }
        }
    }

    let path = match nth {
        Some(n) => {
            let n_text = n.to_string();
            store.resolve_nth(&tag, n).ok_or_else(|| {
                AppError::not_found(i18n::tf(
                    "jump.error.no_index",
                    &[("tag", tag.as_str()), ("n", n_text.as_str())],
                ))
            })?
        }
        None => store.resolve(&tag).ok_or_else(|| {
            AppError::not_found(i18n::tf("jump.error.not_found", &[("tag", tag.as_str())]))
        })?,
    };

    store.save(&cfg.store_path()?).await?;

    if print {
        println!("{path}");
    } else {
        eprintln!(
            "{}",
            i18n::tf("jump.hint.shell", &[("path", path.as_str())])
        );
    }
    Ok(())
}
