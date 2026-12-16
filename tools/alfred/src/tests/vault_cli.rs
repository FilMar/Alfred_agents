use crate::vault::Hit;
use crate::vault::cli::render_hits;

fn hit(path: &str, id: Option<&str>, snippet: &str) -> Hit {
    Hit {
        path: path.to_string(),
        id: id.map(String::from),
        snippet: snippet.to_string(),
        score: 1.5,
    }
}

#[test]
fn render_hits_without_results_says_so() {
    assert_eq!(render_hits("luna piena", &[]), "no page has: luna piena\n");
    assert_eq!(render_hits("x", &[]), "no page has: x\n");
}

#[test]
fn render_hits_with_a_section_prints_path_two_spaces_id() {
    let out = render_hits("luna", &[hit("dir/nota", Some("perche"), "la luna piena")]);
    assert_eq!(out, "dir/nota  perche\n    la luna piena\n");
}

#[test]
fn render_hits_without_a_section_prints_the_path_alone() {
    let out = render_hits("luna", &[hit("dir/nota", None, "la luna piena")]);
    assert_eq!(out, "dir/nota\n    la luna piena\n");
}

#[test]
fn render_hits_has_no_blank_line_between_results() {
    let out = render_hits(
        "luna",
        &[
            hit("a", Some("x"), "uno"),
            hit("b/c", None, "due"),
            hit("d", Some("y"), "tre"),
        ],
    );
    assert_eq!(out, "a  x\n    uno\nb/c\n    due\nd  y\n    tre\n");
    assert_eq!(out.lines().count(), 6);
}

#[test]
fn render_hits_cleans_wiki_links_in_the_snippet() {
    let out = render_hits(
        "luna",
        &[hit("a", None, "vedi [[pagina|testo]] e [[altra]] ok")],
    );
    assert_eq!(out, "a\n    vedi testo (pagina) e altra ok\n");
}

#[test]
fn render_hits_never_prints_the_score() {
    let out = render_hits("luna", &[hit("a", None, "uno")]);
    assert!(!out.contains("1.5"));
}
