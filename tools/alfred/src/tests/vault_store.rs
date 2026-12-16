use crate::vault::VaultError;
use crate::vault::store::Vault;

fn dir(name: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("alfred-vsearch-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn file(root: &std::path::Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn vault(name: &str, files: &[(&str, &str)]) -> Vault {
    let root = dir(name);
    for (rel, text) in files {
        file(&root, rel, text);
    }
    Vault::new(root)
}

fn found(v: &Vault, text: &str) -> Vec<String> {
    v.search(text)
        .unwrap()
        .into_iter()
        .map(|h| h.path)
        .collect()
}

#[test]
fn search_returns_paths_without_extension() {
    let v = vault("paths", &[("a/b/c.md", "luna\n"), ("d.md", "sole\n")]);
    assert_eq!(found(&v, "luna"), ["a/b/c"]);
}

#[test]
fn search_no_match_is_an_empty_list() {
    let v = vault("nomatch", &[("a.md", "luna\n")]);
    assert!(v.search("sole").unwrap().is_empty());
}

#[test]
fn search_without_words_is_an_error() {
    let v = vault("nowords", &[("a.md", "luna\n")]);
    for text in ["", "  ", "?!"] {
        match v.search(text) {
            Err(VaultError::NoWords(t)) => assert_eq!(t, text),
            other => panic!("expected NoWords for {text:?}, got {other:?}"),
        }
    }
}

#[test]
fn search_skips_drafts_and_unpublished_pages() {
    let v = vault(
        "hidden",
        &[
            ("ok.md", "luna\n"),
            ("draft.md", "---\ndraft: true\n---\nluna\n"),
            ("private/p.md", "luna\n"),
            ("templates/t.md", "luna\n"),
            (".obsidian/o.md", "luna\n"),
            ("a/README.md", "luna\n"),
            ("CLAUDE.md", "luna\n"),
            ("ROADMAP.md", "luna\n"),
            ("note.txt", "luna\n"),
        ],
    );
    assert_eq!(found(&v, "luna"), ["ok"]);
}

#[test]
fn search_ignores_case_and_accents() {
    let v = vault("fold", &[("a.md", "Perché no\n"), ("b.md", "altro\n")]);
    assert_eq!(found(&v, "PERCHE"), ["a"]);
}

#[test]
fn search_matches_word_prefixes() {
    let v = vault(
        "prefix",
        &[
            ("a.md", "pianeta\n"),
            ("b.md", "pianeti\n"),
            ("c.md", "impianeta\n"),
        ],
    );
    assert_eq!(found(&v, "pianet"), ["a", "b"]);
}

#[test]
fn search_name_beats_heading_beats_text() {
    let v = vault(
        "weights",
        &[
            ("zzz/luna.md", "altro\n"),
            ("aaa/b.md", "# luna\n"),
            ("mmm/c.md", "luna\n"),
        ],
    );
    assert_eq!(found(&v, "luna"), ["zzz/luna", "aaa/b", "mmm/c"]);
}

#[test]
fn search_counts_the_frontmatter_title_in_the_name() {
    let v = vault(
        "title",
        &[("a.md", "---\ntitle: Luna\n---\nx\n"), ("b.md", "luna\n")],
    );
    assert_eq!(found(&v, "luna"), ["a", "b"]);
}

#[test]
fn search_rare_word_beats_common_word() {
    let v = vault(
        "rare",
        &[
            ("a.md", "comune\n"),
            ("b.md", "comune\n"),
            ("c.md", "comune\n"),
            ("z.md", "raro\n"),
        ],
    );
    assert_eq!(found(&v, "comune raro"), ["z", "a", "b", "c"]);
}

#[test]
fn search_ties_go_to_path_order() {
    let v = vault(
        "ties",
        &[
            ("b.md", "luna\n"),
            ("a/z.md", "luna\n"),
            ("a/b.md", "luna\n"),
        ],
    );
    assert_eq!(found(&v, "luna"), ["a/b", "a/z", "b"]);
}

#[test]
fn search_gives_one_hit_per_page_with_its_best_section() {
    let v = vault("one", &[("a.md", "luna\n# Uno\nluna\n# Due luna\nx\n")]);
    let hits = v.search("luna").unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].path, "a");
    assert_eq!(hits[0].id.as_deref(), Some("due-luna"));
    assert!(hits[0].snippet.contains("luna"));
}

#[test]
fn search_hit_without_heading_has_no_id() {
    let v = vault("noid", &[("a.md", "luna\n")]);
    assert_eq!(v.search("luna").unwrap()[0].id, None);
}

#[test]
fn search_scores_go_from_best_to_worst() {
    let v = vault(
        "order",
        &[("a.md", "luna\n"), ("luna.md", "x\n"), ("b.md", "# luna\n")],
    );
    let hits = v.search("luna").unwrap();
    assert_eq!(hits.len(), 3);
    assert!(hits[0].score >= hits[1].score && hits[1].score >= hits[2].score);
}

#[test]
fn search_caps_at_ten_with_nine_ten_and_eleven_pages() {
    for (count, expected) in [(9_usize, 9_usize), (10, 10), (11, 10)] {
        let root = dir(&format!("cap{count}"));
        for i in 0..count {
            file(&root, &format!("p{i:02}.md"), "luna\n");
        }
        let got = found(&Vault::new(root), "luna");
        let want: Vec<String> = (0..expected).map(|i| format!("p{i:02}")).collect();
        assert_eq!(got, want);
    }
}

#[test]
fn search_unreadable_file_is_an_io_error() {
    let root = dir("io");
    file(&root, "a.md", "luna\n");
    std::fs::write(root.join("bad.md"), [0xff_u8, 0xfe, 0xfd]).unwrap();
    assert!(matches!(
        Vault::new(root).search("luna"),
        Err(VaultError::Io(_))
    ));
}

#[test]
fn read_exact_path_wins_over_same_name_elsewhere() {
    let v = vault(
        "exact",
        &[
            ("index.md", "root\n"),
            ("a/index.md", "a\n"),
            ("b/index.md", "b\n"),
        ],
    );
    assert_eq!(v.read("index", None).unwrap(), "root\n");
    assert_eq!(v.read("a/index", None).unwrap(), "a\n");
    assert_eq!(v.read("b/index", None).unwrap(), "b\n");
}

#[test]
fn read_shared_name_without_root_file_stays_ambiguous() {
    let v = vault("ambig", &[("a/index.md", "a\n"), ("b/index.md", "b\n")]);
    match v.read("index", None) {
        Err(VaultError::Ambiguous { name, paths }) => {
            assert_eq!(name, "index");
            assert_eq!(paths, ["a/index", "b/index"]);
        }
        other => panic!("expected Ambiguous, got {other:?}"),
    }
}

#[test]
fn read_draft_root_page_is_no_page() {
    let v = vault(
        "draftroot",
        &[
            ("index.md", "---\ndraft: true\n---\nroot\n"),
            ("a/index.md", "a\n"),
            ("b/index.md", "b\n"),
        ],
    );
    assert!(matches!(v.read("index", None), Err(VaultError::NoPage(n)) if n == "index"));
}

#[test]
fn read_unpublished_exact_path_is_no_page() {
    let v = vault("unpub", &[("private/x.md", "x\n")]);
    assert!(matches!(
        v.read("private/x", None),
        Err(VaultError::NoPage(_))
    ));
}

#[test]
fn read_a_directory_named_like_a_page_is_no_page() {
    let root = dir("dirpage");
    std::fs::create_dir_all(root.join("d.md")).unwrap();
    assert!(matches!(
        Vault::new(root).read("d", None),
        Err(VaultError::NoPage(_))
    ));
}

#[test]
fn read_unique_name_still_found_by_name() {
    let v = vault("byname", &[("a/solo.md", "uno\n"), ("b/altro.md", "due\n")]);
    assert_eq!(v.read("solo", None).unwrap(), "uno\n");
}
