use crate::vault::search::{Query, snippet};

fn q(text: &str) -> Query {
    Query::of(text).unwrap()
}

#[test]
fn snippet_collapses_spaces_and_newlines() {
    assert_eq!(snippet("a  b\n\nc   d", &q("zzz")), "a b c d");
    assert_eq!(snippet("uno\ndue", &q("zzz")), "uno due");
}

#[test]
fn snippet_keeps_leading_markdown_headings() {
    assert!(snippet("# Titolo\ncorpo qui\n", &q("zzz")).starts_with("# Titolo corpo qui"));
    assert!(snippet("## Sotto\ncorpo\n", &q("zzz")).starts_with("## Sotto corpo"));
}

#[test]
fn snippet_edge_of_a_single_word_at_199_200_201() {
    for (len, expected) in [(199_usize, 199_usize), (200, 200), (201, 200)] {
        let text = "a".repeat(len);
        let got = snippet(&text, &q("zzz"));
        assert_eq!(got, "a".repeat(expected));
    }
}

#[test]
fn snippet_edge_counts_characters_not_bytes() {
    assert_eq!(snippet(&"é".repeat(200), &q("zzz")), "é".repeat(200));
    assert_eq!(snippet(&"é".repeat(201), &q("zzz")), "é".repeat(200));
}

#[test]
fn snippet_edge_of_many_words_at_199_200_201() {
    let words = |last: &str| format!("{}{last}", "abcd ".repeat(39));
    assert_eq!(snippet(&words("abcd"), &q("zzz")), words("abcd"));
    assert_eq!(snippet(&words("abcde"), &q("zzz")), words("abcde"));
    let cut = snippet(&words("abcdef"), &q("zzz"));
    assert_eq!(cut.trim_end(), "abcd ".repeat(39).trim_end());
}

fn long_text(before: usize, middle: &str) -> String {
    let words: Vec<String> = (0..before).map(|i| format!("w{i:03}")).collect();
    format!(
        "{} {middle} {}",
        words.join(" "),
        "zz yy xx ww vv ".repeat(30)
    )
}

#[test]
fn snippet_starts_near_the_first_matching_word() {
    let text = long_text(100, "luna");
    let got = snippet(&text, &q("luna"));
    assert!(got.split_whitespace().any(|t| t == "luna"), "{got}");
    assert!(!got.starts_with("w000"));
}

#[test]
fn snippet_never_cuts_a_word() {
    let text = long_text(100, "luna");
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let got = snippet(&text, &q("luna"));
    assert!(got.split_whitespace().all(|t| tokens.contains(&t)), "{got}");
}

#[test]
fn snippet_matches_word_starts_only() {
    let text = format!("luna {}", long_text(100, "una"));
    let got = snippet(&text, &q("una"));
    assert!(got.split_whitespace().any(|t| t == "una"), "{got}");
    assert!(!got.starts_with("luna"));
}

#[test]
fn snippet_matches_prefixes_and_ignores_accents() {
    let got = snippet(&long_text(100, "Pianeta"), &q("pianet"));
    assert!(got.contains("Pianeta"), "{got}");
    let got = snippet(&long_text(100, "Perché"), &q("PERCHE"));
    assert!(got.contains("Perché"), "{got}");
}

#[test]
fn snippet_takes_the_first_matching_word_of_the_text() {
    let text = long_text(100, "sole");
    let text = format!("{text} {}", long_text(100, "luna"));
    let got = snippet(&text, &q("luna sole"));
    assert!(got.split_whitespace().any(|t| t == "sole"), "{got}");
}

#[test]
fn snippet_without_match_starts_at_the_beginning() {
    let text = long_text(100, "luna");
    assert!(snippet(&text, &q("zzzz")).starts_with("w000 w001"));
}

#[test]
fn snippet_starts_at_the_beginning_when_the_word_ends_at_200() {
    let before = "abcd ".repeat(39);
    let rest = " efgh".repeat(20);
    assert!(snippet(&format!("{before}soles{rest}"), &q("sole")).starts_with("abcd abcd"));
    assert_eq!(
        snippet(&format!("{before}soles{rest}"), &q("sole")).len(),
        200
    );
}
