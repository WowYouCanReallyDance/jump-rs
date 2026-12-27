//! `jump-rs __complete <partial...>`：供 shell 钩子查询动态补全候选。
//! 每行输出 4 个 TAB 分隔字段：`tag`、`path`、`编号`（同 tag 内按路径热度降序，从 0 起）、
//! `总数`。行按路径热度降序排列（热度优先），同热度按 tag 总热度、模糊评分、字典序排序。

use crate::config::Config;
use crate::error::AppResult;
use crate::fuzzy;
use crate::store::Store;

pub async fn run(partial: Vec<String>) -> AppResult<()> {
    let cfg = Config::load()?;
    let store = Store::load(&cfg.store_path()?).await?;
    let prefix = partial.last().map(String::as_str).unwrap_or("");

    // (路径热度, tag 总热度, 模糊评分, tag, path, 同 tag 内编号, 总数)
    let mut rows: Vec<(u64, u64, i64, String, String, usize, usize)> = Vec::new();
    for tag in store.tags.keys() {
        let Some(score) = fuzzy::fuzzy_match(prefix, tag) else {
            continue;
        };
        let entries = store.entries_of(tag);
        let total = entries.len();
        for (idx, entry) in entries.into_iter().enumerate() {
            rows.push((
                entry.heat,
                store.tag_heat(tag),
                score,
                tag.clone(),
                entry.path.clone(),
                idx,
                total,
            ));
        }
    }

    rows.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then(b.1.cmp(&a.1))
            .then(b.2.cmp(&a.2))
            .then(a.3.cmp(&b.3))
            .then(a.5.cmp(&b.5))
    });

    for (_, _, _, tag, path, idx, total) in rows {
        println!("{tag}\t{path}\t{idx}\t{total}");
    }
    Ok(())
}
