use crate::config::Config;
use crate::error::{AppError, AppResult};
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
                return Err(AppError::invalid_args(format!(
                    "无法识别的路径选择 `{sel}`：与 tag `{tag}` 不匹配"
                )));
            }
            sel_nth
        };
        match n {
            Some(n) => nth = Some(n),
            _ => return Err(AppError::invalid_args(format!("无法识别的路径选择：{sel}"))),
        }
    }

    let path = match nth {
        Some(n) => store.resolve_nth(&tag, n).ok_or_else(|| {
            AppError::not_found(format!(
                "tag `{tag}` 没有编号 {n} 的路径，可用 `jump --list` 查看已标记的 tag"
            ))
        })?,
        None => store.resolve(&tag).ok_or_else(|| {
            AppError::not_found(format!(
                "未找到 tag `{tag}`，可用 `jump --list` 查看已标记的 tag"
            ))
        })?,
    };

    store.save(&cfg.store_path()?).await?;

    if print {
        println!("{path}");
    } else {
        eprintln!("请通过 shell 集成跳转：eval \"$(jump init zsh)\"，或手动 cd {path}");
    }
    Ok(())
}
