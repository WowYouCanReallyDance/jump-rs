use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::*;

fn jump(home: &Path) -> Command {
    let mut cmd = Command::cargo_bin("jump-rs").unwrap();
    cmd.env("JUMP_HOME", home);
    cmd
}

/// 与二进制 `paths::resolve` 保持一致：Windows 的 canonicalize 会带 `\\?\` 前缀，比较前去掉。
fn canonical(path: &Path) -> std::path::PathBuf {
    let canon = std::fs::canonicalize(path).unwrap();
    #[cfg(windows)]
    {
        let text = canon.to_string_lossy();
        if let Some(rest) = text.strip_prefix(r"\\?\")
            && !rest.starts_with(r"UNC\")
            && rest.as_bytes().get(1) == Some(&b':')
        {
            return std::path::PathBuf::from(rest);
        }
    }
    canon
}

#[test]
fn cli_output_respects_locale() {
    let tmp = tempfile::tempdir().unwrap();

    let en_help = jump(tmp.path())
        .env("LC_ALL", "en_US.UTF-8")
        .arg("--help")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&en_help.stdout).contains("Mark a directory with a tag"));

    let zh_help = jump(tmp.path())
        .env("LC_ALL", "zh_CN.UTF-8")
        .arg("--help")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&zh_help.stdout).contains("用 tag 标记目录"));

    let ja_help = jump(tmp.path())
        .env("LC_ALL", "ja_JP.UTF-8")
        .arg("--help")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&ja_help.stdout).contains("ニーモニックタグ"));

    let fr_help = jump(tmp.path())
        .env("LC_ALL", "fr_FR.UTF-8")
        .arg("--help")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&fr_help.stdout).contains("Marquer un répertoire"));

    let en_list = jump(tmp.path())
        .env("LC_ALL", "en_US.UTF-8")
        .arg("--list")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&en_list.stdout).contains("no tags yet"));

    let zh_list = jump(tmp.path())
        .env("LC_ALL", "zh_CN.UTF-8")
        .arg("--list")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&zh_list.stdout).contains("暂无标记"));
}

#[test]
fn mark_list_print_roundtrip() {
    let tmp = tempfile::tempdir().unwrap();
    let target = tmp.path().join("target");
    std::fs::create_dir_all(&target).unwrap();

    jump(tmp.path())
        .args(["-m", "work"])
        .arg(&target)
        .assert()
        .success();

    jump(tmp.path())
        .arg("--list")
        .assert()
        .success()
        .stdout(predicate::str::contains("work"));

    jump(tmp.path())
        .args(["--print", "work"])
        .assert()
        .success()
        .stdout(predicate::str::contains("target"));
}

#[test]
fn print_unknown_tag_fails() {
    let tmp = tempfile::tempdir().unwrap();
    jump(tmp.path())
        .args(["--print", "nope"])
        .assert()
        .failure();
}

#[test]
fn complete_sorts_by_heat_then_fuzzy() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("a");
    let b = tmp.path().join("b");
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();

    jump(tmp.path())
        .arg("-m")
        .arg("work")
        .arg(&a)
        .assert()
        .success();
    jump(tmp.path())
        .arg("-m")
        .arg("web")
        .arg(&b)
        .assert()
        .success();
    // 让 work 热度更高
    jump(tmp.path())
        .args(["--print", "work"])
        .assert()
        .success();

    let out = jump(tmp.path()).args(["__complete", "w"]).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let tags: Vec<&str> = text
        .lines()
        .map(|l| l.split('\t').next().unwrap())
        .collect();

    assert_eq!(tags, vec!["work", "web"]);
}

#[test]
fn complete_lists_one_line_per_tag_path_pair() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("a");
    let b = tmp.path().join("b");
    let c = tmp.path().join("c");
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    std::fs::create_dir_all(&c).unwrap();

    jump(tmp.path())
        .arg("-m")
        .arg("hack")
        .arg(&a)
        .assert()
        .success();
    jump(tmp.path())
        .arg("-m")
        .arg("hack")
        .arg(&b)
        .assert()
        .success();
    jump(tmp.path())
        .arg("-m")
        .arg("haha")
        .arg(&c)
        .assert()
        .success();

    let out = jump(tmp.path()).args(["__complete", ""]).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();

    // 热度均为 0：tag 字典序 hack < haha；同 tag 按插入序，
    // 每对 tag-path 独占一行，字段为 tag、path、编号（0 起）、总数
    assert_eq!(lines.len(), 3);
    let f1: Vec<&str> = lines[0].split('\t').collect();
    let f2: Vec<&str> = lines[1].split('\t').collect();
    let f3: Vec<&str> = lines[2].split('\t').collect();
    assert_eq!((f1[0], f2[0], f3[0]), ("hack", "hack", "haha"));
    assert_eq!((f1[2], f2[2], f3[2]), ("0", "1", "0"));
    assert_eq!((f1[3], f2[3], f3[3]), ("2", "2", "1"));
    assert!(f1[1].ends_with('a') && f2[1].ends_with('b') && f3[1].ends_with('c'));
}

#[test]
fn complete_sorts_rows_by_path_heat_desc() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(
        tmp.path().join("store.json"),
        r#"{"tags":{"hack":[{"path":"/hack-old","heat":7},{"path":"/hack-hot","heat":9}],"haha":[{"path":"/haha","heat":14}]},"last":{}}"#,
    )
    .unwrap();

    let out = jump(tmp.path()).args(["__complete", ""]).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let rows: Vec<Vec<&str>> = text.lines().map(|l| l.split('\t').collect()).collect();
    assert_eq!(
        rows,
        vec![
            vec!["haha", "/haha", "0", "1"],
            vec!["hack", "/hack-hot", "0", "2"],
            vec!["hack", "/hack-old", "1", "2"],
        ]
    );
}

#[test]
fn repeated_jump_rotates_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("a");
    let b = tmp.path().join("b");
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();

    jump(tmp.path())
        .arg("-m")
        .arg("hack")
        .arg(&a)
        .assert()
        .success();
    jump(tmp.path())
        .arg("-m")
        .arg("hack")
        .arg(&b)
        .assert()
        .success();

    let out1 = jump(tmp.path()).args(["--print", "hack"]).output().unwrap();
    let out2 = jump(tmp.path()).args(["--print", "hack"]).output().unwrap();
    let out3 = jump(tmp.path()).args(["--print", "hack"]).output().unwrap();

    let p1 = String::from_utf8(out1.stdout).unwrap();
    let p2 = String::from_utf8(out2.stdout).unwrap();
    let p3 = String::from_utf8(out3.stdout).unwrap();

    // 连续跳转应轮换到不同路径，再回到第一个
    assert_ne!(p1, p2);
    assert_eq!(p1, p3);
}

#[test]
fn print_with_selector_targets_nth_path() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("a");
    let b = tmp.path().join("b");
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let a = canonical(&a);
    let b = canonical(&b);

    // 单段形式：hack#1 = 热度降序第二个 = b（编号从 0 起）
    jump(tmp.path())
        .arg("-m")
        .arg("hack")
        .arg(&a)
        .assert()
        .success();
    jump(tmp.path())
        .arg("-m")
        .arg("hack")
        .arg(&b)
        .assert()
        .success();
    let out = jump(tmp.path())
        .args(["--print", "hack#1"])
        .output()
        .unwrap();
    let p = String::from_utf8(out.stdout).unwrap();
    assert_eq!(p.trim(), b.to_str().unwrap());

    // 两段形式（补全选中 hack#0 追加在 tag 之后），用独立 tag 避免热度影响
    jump(tmp.path())
        .arg("-m")
        .arg("work")
        .arg(&a)
        .assert()
        .success();
    jump(tmp.path())
        .arg("-m")
        .arg("work")
        .arg(&b)
        .assert()
        .success();
    let out = jump(tmp.path())
        .args(["--print", "work", "work#0"])
        .output()
        .unwrap();
    let p = String::from_utf8(out.stdout).unwrap();
    assert_eq!(p.trim(), a.to_str().unwrap());

    // 越界选择报错
    jump(tmp.path())
        .args(["--print", "hack#9"])
        .assert()
        .failure();
}
