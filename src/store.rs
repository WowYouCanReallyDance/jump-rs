//! tag → 目录 数据存储：一对多，每个目录带热度计数。
//! 跳转时按热度降序轮换（记录上次跳转路径），保证同 tag 的多路径均可被访问。

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::AppResult;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Store {
    /// tag → 目录条目列表（一对多）
    pub tags: BTreeMap<String, Vec<Entry>>,
    /// tag → 上次跳转的 path（轮换指针；旧数据文件无此字段，默认空）
    #[serde(default)]
    pub last: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub path: String,
    pub heat: u64,
}

/// 解析 `tag` / `tag#N` 形式的参数，返回 (tag, 显式选择的序号，从 0 起)。
pub fn split_tag_selector(arg: &str) -> (String, Option<usize>) {
    match arg.rsplit_once('#') {
        Some((tag, n)) if !tag.is_empty() => match n.parse::<usize>() {
            Ok(n) => (tag.to_owned(), Some(n)),
            _ => (arg.to_owned(), None),
        },
        _ => (arg.to_owned(), None),
    }
}

impl Store {
    /// 读取数据；文件不存在时返回空存储。
    pub async fn load(path: &Path) -> AppResult<Self> {
        match tokio::fs::read_to_string(path).await {
            Ok(text) => Ok(serde_json::from_str(&text)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub async fn save(&self, path: &Path) -> AppResult<()> {
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let text = serde_json::to_string_pretty(self)?;
        tokio::fs::write(path, text).await?;
        Ok(())
    }

    /// 用 tag 标记目录；tag→path 已存在则幂等，否则追加（热度 0）。
    pub fn mark(&mut self, tag: &str, path: &str) {
        let entries = self.tags.entry(tag.to_owned()).or_default();
        if !entries.iter().any(|e| e.path == path) {
            entries.push(Entry {
                path: path.to_owned(),
                heat: 0,
            });
        }
    }

    /// 热度降序的条目索引（热度相同按插入序）。
    fn heat_order(entries: &[Entry]) -> Vec<usize> {
        let mut order: Vec<usize> = (0..entries.len()).collect();
        order.sort_by(|&a, &b| entries[b].heat.cmp(&entries[a].heat).then(a.cmp(&b)));
        order
    }

    /// 轮换跳转：按热度降序取「上次跳转路径的下一个」，热度 +1 并记录轮换指针。
    /// 首次跳转取热度最高者；连续跳转同一 tag 会依次访问其全部路径。
    pub fn resolve(&mut self, tag: &str) -> Option<String> {
        let entries = self.tags.get_mut(tag)?;
        if entries.is_empty() {
            return None;
        }
        let order = Self::heat_order(entries);
        let next = match self.last.get(tag) {
            Some(last) => order
                .iter()
                .position(|&i| entries[i].path == *last)
                .map_or(0, |i| (i + 1) % order.len()),
            None => 0,
        };
        let entry = &mut entries[order[next]];
        entry.heat += 1;
        let path = entry.path.clone();
        self.last.insert(tag.to_owned(), path.clone());
        Some(path)
    }

    /// 显式选择：取热度降序第 n 个路径（n 从 0 起），热度 +1 并记录轮换指针。
    /// 补全选中 `tag#N` 时使用；tag 不存在或 n 越界返回 None。
    pub fn resolve_nth(&mut self, tag: &str, n: usize) -> Option<String> {
        let entries = self.tags.get_mut(tag)?;
        let order = Self::heat_order(entries);
        let i = *order.get(n)?;
        let entry = &mut entries[i];
        entry.heat += 1;
        let path = entry.path.clone();
        self.last.insert(tag.to_owned(), path.clone());
        Some(path)
    }

    /// tag 下按热度降序（热度相同按插入序）的条目，编号与 `resolve_nth` 一致。
    pub fn entries_of(&self, tag: &str) -> Vec<&Entry> {
        let Some(entries) = self.tags.get(tag) else {
            return Vec::new();
        };
        Self::heat_order(entries)
            .into_iter()
            .map(|i| &entries[i])
            .collect()
    }

    /// tag 下按热度降序的全部路径（补全展示用）。
    pub fn paths_of(&self, tag: &str) -> Vec<String> {
        self.entries_of(tag)
            .into_iter()
            .map(|e| e.path.clone())
            .collect()
    }

    /// tag 的总热度（用于补全热度排序）。
    pub fn tag_heat(&self, tag: &str) -> u64 {
        self.tags
            .get(tag)
            .map(|es| es.iter().map(|e| e.heat).sum())
            .unwrap_or(0)
    }

    /// 列出 tag → (path, heat) 行：tag 字典序，同 tag 按热度降序（热度相同按插入序）。
    pub fn rows(&self) -> Vec<(String, String, u64)> {
        let mut rows = Vec::new();
        for (tag, entries) in &self.tags {
            for i in Self::heat_order(entries) {
                let e = &entries[i];
                rows.push((tag.clone(), e.path.clone(), e.heat));
            }
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mark_is_idempotent() {
        let mut s = Store::default();
        s.mark("work", "/a");
        s.mark("work", "/a");
        assert_eq!(s.tags["work"].len(), 1);
    }

    #[test]
    fn first_jump_prefers_highest_heat() {
        let mut s = Store::default();
        s.mark("hack", "/a");
        s.mark("hack", "/b");
        s.tags.get_mut("hack").unwrap()[0].heat = 5;
        assert_eq!(s.resolve("hack").as_deref(), Some("/a"));
        assert_eq!(s.resolve("hack").as_deref(), Some("/b"));
    }

    #[test]
    fn rotation_visits_all_paths_in_turn() {
        let mut s = Store::default();
        s.mark("hack", "/a");
        s.mark("hack", "/b");
        s.mark("hack", "/c");
        assert_eq!(s.resolve("hack").as_deref(), Some("/a"));
        assert_eq!(s.resolve("hack").as_deref(), Some("/b"));
        assert_eq!(s.resolve("hack").as_deref(), Some("/c"));
        assert_eq!(s.resolve("hack").as_deref(), Some("/a"));
    }

    #[test]
    fn resolve_nth_selects_by_heat_order() {
        let mut s = Store::default();
        s.mark("hack", "/a");
        s.mark("hack", "/b");
        s.mark("hack", "/c");
        s.tags.get_mut("hack").unwrap()[1].heat = 5; // b 最热
        assert_eq!(s.resolve_nth("hack", 0).as_deref(), Some("/b"));
        assert_eq!(s.resolve_nth("hack", 1).as_deref(), Some("/a"));
        assert_eq!(s.resolve_nth("hack", 2).as_deref(), Some("/c"));
        assert_eq!(s.resolve_nth("hack", 3), None);
        assert_eq!(s.resolve_nth("nope", 0), None);
    }

    #[test]
    fn split_tag_selector_parses() {
        assert_eq!(split_tag_selector("hack"), ("hack".to_owned(), None));
        assert_eq!(split_tag_selector("hack#2"), ("hack".to_owned(), Some(2)));
        assert_eq!(split_tag_selector("hack#0"), ("hack".to_owned(), Some(0)));
        assert_eq!(split_tag_selector("hack#x"), ("hack#x".to_owned(), None));
        assert_eq!(split_tag_selector("#2"), ("#2".to_owned(), None));
    }

    #[test]
    fn resolve_missing_returns_none() {
        let mut s = Store::default();
        assert!(s.resolve("nope").is_none());
    }

    #[test]
    fn paths_of_sorted_by_heat_desc() {
        let mut s = Store::default();
        s.mark("hack", "/a");
        s.mark("hack", "/b");
        s.tags.get_mut("hack").unwrap()[1].heat = 3;
        assert_eq!(s.paths_of("hack"), vec!["/b".to_owned(), "/a".to_owned()]);
    }

    #[test]
    fn loads_legacy_store_without_last_field() {
        let s: Store = serde_json::from_str(r#"{"tags":{"hack":[{"path":"/a","heat":2}]}}"#).unwrap();
        assert!(s.last.is_empty());
        assert_eq!(s.tags["hack"].len(), 1);
    }

    #[test]
    fn rows_sorted_by_heat_desc() {
        let mut s = Store::default();
        s.mark("work", "/a");
        s.mark("work", "/b");
        s.tags.get_mut("work").unwrap()[1].heat = 1;
        let rows = s.rows();
        assert_eq!(
            rows,
            vec![
                ("work".to_owned(), "/b".to_owned(), 1),
                ("work".to_owned(), "/a".to_owned(), 0),
            ]
        );
    }

    #[test]
    fn tag_heat_sums_entries() {
        let mut s = Store::default();
        s.mark("work", "/a");
        s.mark("work", "/b");
        s.tags.get_mut("work").unwrap()[0].heat = 2;
        assert_eq!(s.tag_heat("work"), 2);
    }
}
