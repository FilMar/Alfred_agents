use crate::vault::page::Page;
use crate::vault::search::{Place, Query, Section, fold, rank, rarity};
use crate::vault::{Hit, VaultError};

fn q(text: &str) -> Query {
    Query::of(text).unwrap()
}

fn secs(items: &[(&str, &str)]) -> Vec<Section> {
    items
        .iter()
        .flat_map(|(path, text)| Section::all_of(path, &Page::parse(text)))
        .collect()
}

fn hits(items: &[(&str, &str)], query: &str) -> Vec<Hit> {
    rank(&q(query), &secs(items))
}

fn paths(hits: &[Hit]) -> Vec<&str> {
    hits.iter().map(|h| h.path.as_str()).collect()
}

fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 1e-4, "{a} is not {b}");
}

#[test]
fn fold_outcome_table() {
    assert_eq!(fold("Perché, L'Erede"), " perche l erede");
    assert_eq!(fold("pianeta"), " pianeta");
    assert_eq!(fold("ABC"), " abc");
    assert_eq!(fold("Città"), " citta");
    assert_eq!(fold("Pàgina"), " pagina");
    assert_eq!(fold("e\u{301}"), " e");
    assert_eq!(fold("a\nb  c"), " a b c");
    assert_eq!(fold("a1 b_2"), " a1 b 2");
    assert_eq!(fold(""), "");
    assert_eq!(fold("  ,. !? "), "");
}

#[test]
fn query_of_rejects_no_words() {
    for text in ["", "   ", "?!", " , . "] {
        match Query::of(text) {
            Err(VaultError::NoWords(t)) => assert_eq!(t, text),
            other => panic!("expected NoWords for {text:?}, got {other:?}"),
        }
    }
}

#[test]
fn query_of_keeps_distinct_words_in_arrival_order() {
    let query = format!("{:?}", q("Luna casa LUNA, casa"));
    assert_eq!(query.matches("luna").count(), 1);
    assert_eq!(query.matches("casa").count(), 1);
    assert!(query.find("luna").unwrap() < query.find("casa").unwrap());
}

#[test]
fn all_of_makes_one_section_per_part() {
    let page = Page::parse("---\ntitle: Il Titolo\n---\nintro\n# Perché\ncorpo qui\n## Sotto\nx\n");
    let all = Section::all_of("dir/nota", &page);
    assert_eq!(all.len(), 3);
    let first = format!("{:?}", all[0]);
    assert!(first.contains("id: None"), "{first}");
    assert!(first.contains("name: \" dir nota il titolo\""), "{first}");
    assert!(first.contains("heading: \"\""), "{first}");
    assert!(first.contains("folded: \" intro\""), "{first}");
    assert!(first.contains("text: \"intro\\n\""), "{first}");
    let second = format!("{:?}", all[1]);
    assert!(second.contains("id: Some(\"perché\")"), "{second}");
    assert!(second.contains("heading: \" perche\""), "{second}");
    assert!(second.contains("folded: \" perche corpo qui\""), "{second}");
    assert!(
        second.contains("text: \"# Perché\\ncorpo qui\\n\""),
        "{second}"
    );
    let third = format!("{:?}", all[2]);
    assert!(third.contains("id: Some(\"sotto\")"), "{third}");
    assert!(third.contains("text: \"## Sotto\\nx\\n\""), "{third}");
}

#[test]
fn place_name_beats_heading_beats_text() {
    let all = secs(&[(
        "x/luna",
        "---\ntitle: Giove\n---\n# Marte rosso\nvenere giove marte\n",
    )]);
    assert_eq!(all.len(), 1);
    let s = &all[0];
    assert_eq!(s.place("giove"), Some(Place::Name));
    assert_eq!(s.place("luna"), Some(Place::Name));
    assert_eq!(s.place("x"), Some(Place::Name));
    assert_eq!(s.place("marte"), Some(Place::Heading));
    assert_eq!(s.place("ros"), Some(Place::Heading));
    assert_eq!(s.place("venere"), Some(Place::Text));
    assert_eq!(s.place("ven"), Some(Place::Text));
    assert_eq!(s.place("plutone"), None);
}

#[test]
fn place_matches_only_word_starts() {
    let all = secs(&[("x/luna", "# Marte\nvenere\n")]);
    let s = &all[0];
    assert_eq!(s.place("una"), None);
    assert_eq!(s.place("arte"), None);
    assert_eq!(s.place("enere"), None);
}

#[test]
fn rarity_is_ln_of_one_plus_total_over_containing() {
    let all = secs(&[
        ("p1", "alfa beta delta\n"),
        ("p2", "alfa delta\n"),
        ("p3", "alfa gamma\n"),
        ("p4", "alfa\n"),
    ]);
    near(rarity("alfa", &all), 0.6931);
    near(rarity("alf", &all), 0.6931);
    near(rarity("delta", &all), 1.0986);
    near(rarity("beta", &all), 1.6094);
    near(rarity("p1", &all), 1.6094);
    near(rarity("p", &all), 0.6931);
    near(rarity("zeta", &all), 0.0);
}

#[test]
fn rank_name_beats_heading_beats_text() {
    let found = hits(
        &[
            ("zzz/luna", "altro\n"),
            ("aaa/b", "# luna\n"),
            ("mmm/c", "luna\n"),
        ],
        "luna",
    );
    assert_eq!(paths(&found), ["zzz/luna", "aaa/b", "mmm/c"]);
    near(found[0].score, 2.0794);
    near(found[1].score, 1.3862);
    near(found[2].score, 0.6931);
}

#[test]
fn rank_rare_word_beats_common_word() {
    let found = hits(
        &[
            ("p1", "raro\n"),
            ("p2", "comune\n"),
            ("p3", "comune\n"),
            ("p4", "comune\n"),
            ("p5", "comune\n"),
        ],
        "comune raro",
    );
    assert_eq!(paths(&found), ["p1", "p2", "p3", "p4", "p5"]);
    near(found[0].score, 1.7917);
    near(found[1].score, 0.8109);
}

#[test]
fn rank_sums_words_and_needs_not_all() {
    let found = hits(
        &[
            ("a", "raro comune\n"),
            ("b", "raro\n"),
            ("c", "comune\n"),
            ("d", "x\n"),
            ("e", "y\n"),
        ],
        "raro comune",
    );
    assert_eq!(paths(&found), ["a", "b", "c"]);
    near(found[0].score, 2.5055);
    near(found[1].score, 1.2527);
    near(found[2].score, 1.2527);
}

#[test]
fn rank_ties_go_to_path_order() {
    let found = hits(
        &[("zeta", "luna\n"), ("alfa", "luna\n"), ("mu", "luna\n")],
        "luna",
    );
    assert_eq!(paths(&found), ["alfa", "mu", "zeta"]);
}

#[test]
fn rank_drops_zero_scores_and_returns_empty_without_match() {
    let found = hits(&[("a", "luna\n"), ("b", "sole\n")], "luna");
    assert_eq!(paths(&found), ["a"]);
    near(found[0].score, 1.0986);
    assert!(hits(&[("a", "luna\n")], "sole").is_empty());
    assert!(rank(&q("luna"), &[]).is_empty());
}

#[test]
fn rank_ignores_case_and_accents_both_ways() {
    let found = hits(&[("a", "Perché no\n"), ("b", "altro\n")], "PERCHE");
    assert_eq!(paths(&found), ["a"]);
    let found = hits(&[("a", "perche no\n"), ("b", "altro\n")], "Perché");
    assert_eq!(paths(&found), ["a"]);
}

#[test]
fn rank_matches_word_prefixes() {
    let found = hits(
        &[
            ("a", "pianeta\n"),
            ("b", "pianeti\n"),
            ("c", "impianeta\n"),
            ("d", "x\n"),
        ],
        "pianet",
    );
    assert_eq!(paths(&found), ["a", "b"]);
}

#[test]
fn rank_counts_the_frontmatter_title_as_name() {
    let found = hits(&[("a", "---\ntitle: Luna\n---\nx\n"), ("b", "y\n")], "luna");
    assert_eq!(paths(&found), ["a"]);
    near(found[0].score, 3.2958);
}

#[test]
fn rank_keeps_the_best_section_of_a_page() {
    let found = hits(&[("a", "luna\n# Uno\nluna\n# Due luna\nx\n")], "luna");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, "a");
    assert_eq!(found[0].id.as_deref(), Some("due-luna"));
    near(found[0].score, 1.3862);
}

#[test]
fn rank_first_section_wins_a_tie_within_a_page() {
    let found = hits(&[("a", "# Uno\nluna\n# Due\nluna\n")], "luna");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id.as_deref(), Some("uno"));
    let found = hits(&[("a", "luna\n# Uno\nluna\n")], "luna");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, None);
}

#[test]
fn rank_caps_at_ten_with_nine_ten_and_eleven_pages() {
    for (count, expected) in [(9_usize, 9_usize), (10, 10), (11, 10)] {
        let all: Vec<Section> = (0..count)
            .flat_map(|i| Section::all_of(&format!("p{i:02}"), &Page::parse("luna\n")))
            .collect();
        let found = rank(&q("luna"), &all);
        assert_eq!(found.len(), expected);
        let want: Vec<String> = (0..expected).map(|i| format!("p{i:02}")).collect();
        assert_eq!(paths(&found), want);
    }
}

#[test]
fn all_of_drops_a_blank_preface_but_keeps_a_blank_page() {
    let blank_preface = Section::all_of("a", &Page::parse("\n# Uno\nx\n"));
    assert_eq!(blank_preface.len(), 1);
    assert!(format!("{:?}", blank_preface[0]).contains("id: Some(\"uno\")"));
    assert_eq!(Section::all_of("a", &Page::parse("\n")).len(), 1);
}
