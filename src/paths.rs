//! 跨平台路径工具（纯文件系统辅助）

use std::path::{Component, Path, PathBuf};

use crate::error::AppResult;

/// 已存在则 canonicalize（解析符号链接）；否则相对 cwd 绝对化并词法规范化。
pub fn resolve(path: &Path) -> AppResult<PathBuf> {
    if path.exists() {
        return Ok(std::fs::canonicalize(path)?);
    }
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    Ok(normalize(&abs))
}

/// 词法规范化（消除 `.`/`..`，不触碰文件系统、不解析符号链接）。
pub fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_dot_segments() {
        assert_eq!(
            normalize(Path::new("/a/b/../c/./d")),
            PathBuf::from("/a/c/d")
        );
    }
}
