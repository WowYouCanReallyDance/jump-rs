//! 跨平台路径工具（纯文件系统辅助）

use std::path::{Component, Path, PathBuf};

use crate::error::AppResult;

/// 已存在则 canonicalize（解析符号链接）；否则相对 cwd 绝对化并词法规范化。
pub fn resolve(path: &Path) -> AppResult<PathBuf> {
    if path.exists() {
        return Ok(strip_verbatim(std::fs::canonicalize(path)?));
    }
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    Ok(normalize(&abs))
}

/// Windows 的 `canonicalize` 返回 `\\?\C:\...` 扩展长度前缀，PowerShell 等 shell 的 cd 不接受，
/// 对盘符路径去除该前缀；UNC 路径（`\\?\UNC\...`）保持原样。
#[cfg(windows)]
fn strip_verbatim(path: PathBuf) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\")
        && !rest.starts_with(r"UNC\")
        && rest.as_bytes().get(1) == Some(&b':')
    {
        return PathBuf::from(rest.into_owned());
    }
    path
}

#[cfg(not(windows))]
fn strip_verbatim(path: PathBuf) -> PathBuf {
    path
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
