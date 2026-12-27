//! 子序列模糊匹配：`needle` 的字符按顺序出现在 `haystack` 中即命中。
//! 返回评分（越高越好），不匹配返回 None。

pub fn fuzzy_match(needle: &str, haystack: &str) -> Option<i64> {
    if needle.is_empty() {
        return Some(0);
    }

    let needle: Vec<char> = needle.chars().collect();
    let hay: Vec<char> = haystack.chars().collect();

    let mut score: i64 = 0;
    let mut ni = 0usize;
    let mut last: i64 = -1;

    for (hi, hc) in hay.iter().enumerate() {
        if ni >= needle.len() {
            break;
        }
        if !hc.eq_ignore_ascii_case(&needle[ni]) {
            continue;
        }

        let hi = hi as i64;
        if last < 0 {
            // 首个匹配：越靠前评分越高
            score += 10 - hi.min(9);
        } else {
            let gap = hi - last - 1;
            score -= gap * 2; // 间隔惩罚
            if gap == 0 {
                score += 3; // 连续匹配奖励
            }
        }
        if *hc == needle[ni] {
            score += 1; // 大小写精确匹配奖励
        }

        last = hi;
        ni += 1;
    }

    (ni == needle.len()).then_some(score)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_needle_matches_all() {
        assert_eq!(fuzzy_match("", "abc"), Some(0));
    }

    #[test]
    fn exact_match_scores_higher_than_subsequence() {
        assert!(fuzzy_match("work", "work") > fuzzy_match("work", "wo/rk"));
    }

    #[test]
    fn non_match_returns_none() {
        assert_eq!(fuzzy_match("xyz", "abc"), None);
    }

    #[test]
    fn case_insensitive() {
        assert!(fuzzy_match("FOO", "foo").is_some());
    }

    #[test]
    fn prefix_scores_higher_than_later_match() {
        assert!(fuzzy_match("ab", "abc") > fuzzy_match("ab", "zab"));
    }
}
