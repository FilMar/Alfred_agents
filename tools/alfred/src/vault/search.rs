use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use super::page::Page;
use super::{Hit, VaultError};
use crate::sorted::sorted_by;

const MAX_HITS: usize = 10;
const SNIPPET_CHARS: usize = 200;

#[derive(Debug)]
pub struct Query {
    words: Vec<String>,
}

#[derive(Debug)]
pub struct Section {
    path: String,
    id: Option<String>,
    name: String,
    heading: String,
    folded: String,
    text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    Text = 1,
    Heading = 2,
    Name = 3,
}

impl Query {
    pub fn of(text: &str) -> Result<Query, VaultError> {
        let words: Vec<String> =
            fold(text)
                .split_whitespace()
                .fold(Vec::new(), |seen: Vec<String>, word| {
                    if seen.iter().any(|w| w == word) {
                        seen
                    } else {
                        seen.into_iter()
                            .chain(std::iter::once(word.to_string()))
                            .collect()
                    }
                });
        let result: Result<Query, VaultError> = if words.is_empty() {
            Err(VaultError::NoWords(text.to_string()))
        } else {
            Ok(Query { words })
        };
        debug_assert!(
            result.as_ref().map_or(true, |q| !q.words.is_empty()),
            "Query.of: at least one word"
        );
        debug_assert!(
            result.as_ref().map_or(true, |q| all_distinct(&q.words)),
            "Query.of: words are distinct"
        );
        result
    }
}

impl Section {
    pub fn all_of(path: &str, page: &Page) -> Vec<Section> {
        let parts = page.parts();
        let only = parts.len() == 1;
        let name = fold(&format!("{path} {}", page.title().unwrap_or("")));
        parts
            .iter()
            .map(|p| Section {
                path: path.to_string(),
                id: p.heading.as_ref().map(|h| h.id.clone()),
                name: name.clone(),
                heading: p
                    .heading
                    .as_ref()
                    .map_or_else(String::new, |h| fold(&h.title)),
                folded: fold(p.text),
                text: p.text.to_string(),
            })
            .filter(|s| only || s.id.is_some() || !s.folded.is_empty())
            .collect()
    }

    pub(crate) fn place(&self, word: &str) -> Option<Place> {
        let needle = format!(" {word}");
        [
            (Place::Name, &self.name),
            (Place::Heading, &self.heading),
            (Place::Text, &self.folded),
        ]
        .into_iter()
        .find(|(_, hay)| hay.contains(&needle))
        .map(|(place, _)| place)
    }
}

pub fn rank(query: &Query, sections: &[Section]) -> Vec<Hit> {
    let rarities: Vec<f32> = query.words.iter().map(|w| rarity(w, sections)).collect();
    let scored: Vec<(&Section, f32)> = sections
        .iter()
        .map(|s| (s, score(s, &query.words, &rarities)))
        .filter(|(_, score)| *score > 0.0)
        .collect();
    let by_page = sorted_by(scored, |a, b| {
        a.0.path.cmp(&b.0.path).then(b.1.total_cmp(&a.1))
    });
    let best: Vec<(&Section, f32)> = by_page
        .iter()
        .enumerate()
        .filter(|(i, (s, _))| *i == 0 || by_page[i - 1].0.path != s.path)
        .map(|(_, pair)| *pair)
        .collect();
    let result: Vec<Hit> = sorted_by(best, |a, b| {
        b.1.total_cmp(&a.1).then_with(|| a.0.path.cmp(&b.0.path))
    })
    .into_iter()
    .take(MAX_HITS)
    .map(|(s, score)| Hit {
        path: s.path.clone(),
        id: s.id.clone(),
        snippet: snippet(&s.text, query),
        score,
    })
    .collect();
    debug_assert!(result.len() <= MAX_HITS, "rank: at most MAX_HITS hits");
    debug_assert!(
        result.is_sorted_by(|a, b| a.score >= b.score),
        "rank: best hit first"
    );
    debug_assert!(one_per_page(&result), "rank: one hit per page");
    result
}

pub(crate) fn rarity(word: &str, sections: &[Section]) -> f32 {
    let containing = sections.iter().filter(|s| s.place(word).is_some()).count();
    if containing == 0 {
        0.0
    } else {
        (1.0 + sections.len() as f32 / containing as f32).ln()
    }
}

pub(crate) fn fold(text: &str) -> String {
    let result: String = text
        .nfd()
        .flat_map(char::to_lowercase)
        .filter(|c| !is_combining_mark(*c))
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .flat_map(|word| [" ", word])
        .collect();
    debug_assert!(
        result.is_empty() || result.starts_with(' '),
        "fold: a space before every word"
    );
    result
}

pub(crate) fn snippet(text: &str, query: &Query) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let needles: Vec<String> = query.words.iter().map(|w| format!(" {w}")).collect();
    let found = flat.split(' ').find(|token| {
        let folded = fold(token);
        needles.iter().any(|n| folded.contains(n.as_str()))
    });
    let begin = found.map_or(0, |token| start_of(&flat, token));
    let result: String = cut(&flat[begin..]).to_string();
    debug_assert!(!result.contains('\n'), "snippet: one line");
    debug_assert!(
        result.chars().count() <= SNIPPET_CHARS,
        "snippet: at most SNIPPET_CHARS"
    );
    result
}

fn all_distinct(words: &[String]) -> bool {
    words
        .iter()
        .enumerate()
        .all(|(i, w)| !words[..i].contains(w))
}

fn one_per_page(hits: &[Hit]) -> bool {
    hits.iter()
        .enumerate()
        .all(|(i, h)| hits[..i].iter().all(|other| other.path != h.path))
}

fn score(section: &Section, words: &[String], rarities: &[f32]) -> f32 {
    words
        .iter()
        .zip(rarities)
        .map(|(word, rarity)| {
            section
                .place(word)
                .map_or(0.0, |place| rarity * f32::from(place as u8))
        })
        .sum()
}

fn offset_in(part: &str, whole: &str) -> usize {
    part.as_ptr() as usize - whole.as_ptr() as usize
}

fn start_of(flat: &str, token: &str) -> usize {
    const LEAD: usize = 40;
    let at = flat[..offset_in(token, flat)].chars().count();
    if at + token.chars().count() <= SNIPPET_CHARS {
        0
    } else {
        let floor = flat
            .char_indices()
            .nth(at.saturating_sub(LEAD))
            .map_or(0, |(i, _)| i);
        flat.split(' ')
            .map(|t| offset_in(t, flat))
            .find(|b| *b >= floor)
            .unwrap_or(0)
    }
}

fn cut(tail: &str) -> &str {
    let end = tail
        .char_indices()
        .nth(SNIPPET_CHARS)
        .map_or(tail.len(), |(i, _)| i);
    let (window, rest) = tail.split_at(end);
    let mid_word = !rest.is_empty() && !rest.starts_with(' ') && !window.ends_with(' ');
    let kept = if mid_word {
        window.rfind(' ').map_or(window, |i| &window[..i])
    } else {
        window
    };
    kept.trim_end()
}
