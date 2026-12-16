use crate::vault::page::Page;

fn parts_of(text: &str) -> Vec<(Option<String>, String)> {
    Page::parse(text)
        .parts()
        .into_iter()
        .map(|p| (p.heading.map(|h| h.id), p.text.to_string()))
        .collect()
}

fn part(id: Option<&str>, text: &str) -> (Option<String>, String) {
    (id.map(String::from), text.to_string())
}

#[test]
fn title_outcome_table() {
    let cases = [
        ("---\ntitle: Nota\n---\ncorpo\n", Some("Nota")),
        ("---\ntitle:   Nota   \n---\ncorpo\n", Some("Nota")),
        ("---\ntitle: \"Nota\"\n---\ncorpo\n", Some("Nota")),
        ("---\ntitle: 'Nota'\n---\ncorpo\n", Some("Nota")),
        ("---\ntitle: Due parole\n---\ncorpo\n", Some("Due parole")),
        ("---\ntitle: \"\"\n---\ncorpo\n", None),
        ("---\ntitle:\n---\ncorpo\n", None),
        ("---\ndraft: false\n---\ncorpo\n", None),
        ("---\n---\ncorpo\n", None),
        ("title: Nota\ncorpo\n", None),
        ("# Nota\ncorpo\n", None),
        ("", None),
    ];
    for (text, expected) in cases {
        assert_eq!(Page::parse(text).title(), expected, "{text:?}");
    }
}

#[test]
fn title_survives_other_frontmatter_lines() {
    let page = Page::parse("---\ndraft: false\ntitle: Nota\ntags: [a]\n---\ncorpo\n");
    assert_eq!(page.title(), Some("Nota"));
}

#[test]
fn parts_of_an_empty_body_is_empty() {
    assert!(parts_of("").is_empty());
    assert!(parts_of("---\ntitle: Nota\n---\n").is_empty());
}

#[test]
fn parts_without_headings_is_one_part_without_heading() {
    assert_eq!(
        parts_of("solo testo\nsu due righe\n"),
        [part(None, "solo testo\nsu due righe\n")]
    );
}

#[test]
fn parts_starts_with_the_text_before_the_first_heading() {
    assert_eq!(
        parts_of("intro\n\n# A\nx\n"),
        [part(None, "intro\n\n"), part(Some("a"), "# A\nx\n")]
    );
}

#[test]
fn parts_has_no_preface_when_the_body_starts_with_a_heading() {
    assert_eq!(
        parts_of("# A\nx\n# B\ny\n"),
        [part(Some("a"), "# A\nx\n"), part(Some("b"), "# B\ny\n")]
    );
}

#[test]
fn parts_ends_at_the_next_heading_of_any_level() {
    assert_eq!(
        parts_of("# A\nx\n## B\ny\n### C\nz\n# D\nw\n"),
        [
            part(Some("a"), "# A\nx\n"),
            part(Some("b"), "## B\ny\n"),
            part(Some("c"), "### C\nz\n"),
            part(Some("d"), "# D\nw\n"),
        ]
    );
}

#[test]
fn parts_ignores_headings_inside_code_fences() {
    assert_eq!(
        parts_of("# A\n```\n# no\n```\n"),
        [part(Some("a"), "# A\n```\n# no\n```\n")]
    );
}

#[test]
fn parts_leaves_the_frontmatter_out() {
    assert_eq!(
        parts_of("---\ntitle: Nota\n---\nintro\n# A\nx\n"),
        [part(None, "intro\n"), part(Some("a"), "# A\nx\n")]
    );
}

#[test]
fn parts_numbers_repeated_headings_like_toc() {
    assert_eq!(
        parts_of("# A\nx\n# A\ny\n"),
        [part(Some("a"), "# A\nx\n"), part(Some("a-1"), "# A\ny\n")]
    );
}

#[test]
fn parts_carry_the_toc_heading() {
    let page = Page::parse("intro\n# A\nx\n## B\ny\n");
    let toc = page.toc();
    let headings: Vec<_> = page.parts().into_iter().filter_map(|p| p.heading).collect();
    assert_eq!(headings, toc);
    assert_eq!(headings[0].level, 1);
    assert_eq!(headings[0].title, "A");
    assert_eq!(headings[1].level, 2);
}

#[test]
fn parts_keep_a_preface_of_one_character() {
    let page = Page::parse("\n# Uno\n");
    let parts = page.parts();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].text, "\n");
}
