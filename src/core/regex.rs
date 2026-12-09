use std::iter::Peekable;
use std::ops::Range;
use std::str::CharIndices;

use regex::{Regex, RegexBuilder};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchInfo {
    pub text: String,
    pub start: usize,
    pub end: usize,
    pub groups: Vec<GroupInfo>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupInfo {
    pub index: usize,
    pub text: String,
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternTokenKind {
    Literal,
    Escape,
    CharClass,
    Quantifier,
    Anchor,
    Group,
    Alternation,
    Dot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchHighlightKind {
    Match,
    Group(usize),
}

pub fn compile_regex(
    pattern: &str,
    case_insensitive: bool,
    multi_line: bool,
    dot_matches_new_line: bool,
) -> Result<Option<Regex>, String> {
    if pattern.is_empty() {
        return Ok(None);
    }

    RegexBuilder::new(pattern)
        .case_insensitive(case_insensitive)
        .multi_line(multi_line)
        .dot_matches_new_line(dot_matches_new_line)
        .build()
        .map(Some)
        .map_err(|error| error.to_string())
}

pub fn collect_matches(regex: Option<&Regex>, text: &str) -> Vec<MatchInfo> {
    let Some(regex) = regex else {
        return Vec::new();
    };
    regex
        .captures_iter(text)
        .filter_map(|captures| {
            let mat = captures.get(0)?;
            let groups = captures
                .iter()
                .enumerate()
                .skip(1)
                .filter_map(|(i, g)| {
                    let g = g?;
                    Some(GroupInfo {
                        index: i,
                        text: g.as_str().to_owned(),
                        start: g.start(),
                        end: g.end(),
                    })
                })
                .collect();
            Some(MatchInfo {
                text: mat.as_str().to_owned(),
                start: mat.start(),
                end: mat.end(),
                groups,
            })
        })
        .collect()
}

pub fn compute_match_highlights(
    text_len: usize,
    matches: &[MatchInfo],
) -> Vec<(Range<usize>, MatchHighlightKind)> {
    struct Span {
        range: Range<usize>,
        kind: MatchHighlightKind,
        priority: usize,
    }

    let mut spans = Vec::new();
    for mat in matches {
        if mat.start < mat.end {
            spans.push(Span {
                range: mat.start..mat.end,
                kind: MatchHighlightKind::Match,
                priority: 1,
            });
        }
        for group in &mat.groups {
            if group.start < group.end {
                spans.push(Span {
                    range: group.start..group.end,
                    kind: MatchHighlightKind::Group(group.index),
                    priority: 10 + group.index,
                });
            }
        }
    }

    if spans.is_empty() {
        return Vec::new();
    }

    let mut boundaries = Vec::with_capacity(spans.len() * 2 + 2);
    boundaries.push(0);
    boundaries.push(text_len);
    for span in &spans {
        boundaries.push(span.range.start.min(text_len));
        boundaries.push(span.range.end.min(text_len));
    }
    boundaries.sort_unstable();
    boundaries.dedup();

    let mut result = Vec::new();
    for window in boundaries.windows(2) {
        let start = window[0];
        let end = window[1];
        if start >= end {
            continue;
        }
        if let Some(best) = spans
            .iter()
            .filter(|span| span.range.start <= start && end <= span.range.end)
            .max_by_key(|span| span.priority)
        {
            result.push((start..end, best.kind));
        }
    }
    result
}

pub fn tokenize_pattern(pattern: &str) -> Vec<(Range<usize>, PatternTokenKind)> {
    let mut tokens = Vec::new();
    let mut chars = pattern.char_indices().peekable();

    while let Some(&(i, ch)) = chars.peek() {
        match ch {
            '\\' => tokenize_escape(&mut chars, &mut tokens),
            '[' => tokenize_char_class(&mut chars, &mut tokens),
            '(' => tokenize_group_open(&mut chars, &mut tokens),
            ')' => {
                chars.next();
                tokens.push((i..i + 1, PatternTokenKind::Group));
            }
            '*' | '+' => {
                chars.next();
                let mut end = i + 1;
                if matches!(chars.peek(), Some(&(_, '?'))) {
                    chars.next();
                    end += 1;
                }
                tokens.push((i..end, PatternTokenKind::Quantifier));
            }
            '?' => {
                chars.next();
                tokens.push((i..i + 1, PatternTokenKind::Quantifier));
            }
            '{' => tokenize_repetition(&mut chars, &mut tokens),
            '^' | '$' => {
                chars.next();
                tokens.push((i..i + 1, PatternTokenKind::Anchor));
            }
            '|' => {
                chars.next();
                tokens.push((i..i + 1, PatternTokenKind::Alternation));
            }
            '.' => {
                chars.next();
                tokens.push((i..i + 1, PatternTokenKind::Dot));
            }
            _ => {
                chars.next();
                tokens.push((i..i + ch.len_utf8(), PatternTokenKind::Literal));
            }
        }
    }

    tokens
}

fn tokenize_escape(
    chars: &mut Peekable<CharIndices>,
    tokens: &mut Vec<(Range<usize>, PatternTokenKind)>,
) {
    let (start, _) = chars.next().unwrap();
    if let Some(&(_, esc)) = chars.peek() {
        chars.next();
        let end = start + 1 + esc.len_utf8();
        let kind = match esc {
            'b' | 'B' | 'A' | 'z' | 'Z' => PatternTokenKind::Anchor,
            _ => PatternTokenKind::Escape,
        };
        tokens.push((start..end, kind));
    } else {
        tokens.push((start..start + 1, PatternTokenKind::Escape));
    }
}

fn tokenize_char_class(
    chars: &mut Peekable<CharIndices>,
    tokens: &mut Vec<(Range<usize>, PatternTokenKind)>,
) {
    let (start, _) = chars.next().unwrap();
    let mut end = start + 1;

    if matches!(chars.peek(), Some(&(_, '^'))) {
        let (j, c) = chars.next().unwrap();
        end = j + c.len_utf8();
    }
    if matches!(chars.peek(), Some(&(_, ']'))) {
        let (j, c) = chars.next().unwrap();
        end = j + c.len_utf8();
    }

    while let Some(&(j, c)) = chars.peek() {
        chars.next();
        end = j + c.len_utf8();
        if c == '\\' {
            if let Some(&(j2, c2)) = chars.peek() {
                chars.next();
                end = j2 + c2.len_utf8();
            }
        } else if c == ']' {
            break;
        }
    }

    tokens.push((start..end, PatternTokenKind::CharClass));
}

fn tokenize_group_open(
    chars: &mut Peekable<CharIndices>,
    tokens: &mut Vec<(Range<usize>, PatternTokenKind)>,
) {
    let (start, _) = chars.next().unwrap();
    let mut end = start + 1;

    if !matches!(chars.peek(), Some(&(_, '?'))) {
        tokens.push((start..end, PatternTokenKind::Group));
        return;
    }
    chars.next();
    end += 1;

    match chars.peek() {
        Some(&(_, ':')) | Some(&(_, '=')) | Some(&(_, '!')) => {
            chars.next();
            end += 1;
        }
        Some(&(_, '<')) => {
            chars.next();
            end += 1;
            match chars.peek() {
                Some(&(_, '=')) | Some(&(_, '!')) => {
                    chars.next();
                    end += 1;
                }
                _ => {
                    while let Some(&(j, c)) = chars.peek() {
                        chars.next();
                        end = j + c.len_utf8();
                        if c == '>' {
                            break;
                        }
                    }
                }
            }
        }
        Some(&(_, 'P')) => {
            chars.next();
            end += 1;
            if matches!(chars.peek(), Some(&(_, '<'))) {
                chars.next();
                end += 1;
                while let Some(&(j, c)) = chars.peek() {
                    chars.next();
                    end = j + c.len_utf8();
                    if c == '>' {
                        break;
                    }
                }
            }
        }
        Some(&(_, c)) if "imsUux-".contains(c) => {
            while let Some(&(j, c)) = chars.peek() {
                if "imsUux-".contains(c) {
                    chars.next();
                    end = j + c.len_utf8();
                } else {
                    if c == ':' {
                        chars.next();
                        end = j + 1;
                    }
                    break;
                }
            }
        }
        _ => {}
    }

    tokens.push((start..end, PatternTokenKind::Group));
}

fn tokenize_repetition(
    chars: &mut Peekable<CharIndices>,
    tokens: &mut Vec<(Range<usize>, PatternTokenKind)>,
) {
    let (start, _) = chars.next().unwrap();
    let mut end = start + 1;
    let saved = chars.clone();

    let mut has_digit = false;
    while let Some(&(j, c)) = chars.peek() {
        if c.is_ascii_digit() {
            has_digit = true;
            chars.next();
            end = j + 1;
        } else {
            break;
        }
    }

    let mut valid = false;
    if has_digit {
        match chars.peek() {
            Some(&(j, '}')) => {
                chars.next();
                end = j + 1;
                valid = true;
            }
            Some(&(_, ',')) => {
                chars.next();
                end += 1;
                while let Some(&(j, c)) = chars.peek() {
                    if c.is_ascii_digit() {
                        chars.next();
                        end = j + 1;
                    } else {
                        break;
                    }
                }
                if let Some(&(j, '}')) = chars.peek() {
                    chars.next();
                    end = j + 1;
                    valid = true;
                }
            }
            _ => {}
        }
    }

    if valid {
        if matches!(chars.peek(), Some(&(_, '?'))) {
            chars.next();
            end += 1;
        }
        tokens.push((start..end, PatternTokenKind::Quantifier));
    } else {
        *chars = saved;
        tokens.push((start..start + 1, PatternTokenKind::Literal));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_pattern_does_not_match() {
        let regex = compile_regex("", false, true, false).unwrap();
        assert!(regex.is_none());
        assert!(collect_matches(regex.as_ref(), "some test text").is_empty());
        assert!(collect_matches(regex.as_ref(), "").is_empty());
    }

    #[test]
    fn nonempty_patterns_can_match_spaces_and_zero_width_positions() {
        let space = compile_regex(" ", false, false, false).unwrap();
        let matches = collect_matches(space.as_ref(), "a b");
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].text, " ");

        let anchor = compile_regex("^", false, false, false).unwrap();
        let matches = collect_matches(anchor.as_ref(), "a b");
        assert_eq!(matches.len(), 1);
        assert_eq!((matches[0].start, matches[0].end), (0, 0));
    }

    #[test]
    fn collects_matches_and_groups() {
        let regex = compile_regex(r"\b(\w+)@\w+\.\w+\b", false, true, false).unwrap();
        let text = "Send logs to dev@example.com and security@example.org.\nInvalid: dev@local";
        let matches = collect_matches(regex.as_ref(), text);
        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].text, "dev@example.com");
        assert_eq!(matches[0].groups[0].text, "dev");
        assert_eq!(matches[1].text, "security@example.org");
        assert_eq!(matches[1].groups[0].text, "security");
    }

    #[test]
    fn computes_non_overlapping_highlights() {
        let regex = compile_regex(r"\b(\w+)@\w+\.\w+\b", false, true, false).unwrap();
        let text = "to dev@example.com!";
        let matches = collect_matches(regex.as_ref(), text);
        let highlights = compute_match_highlights(text.len(), &matches);
        assert_eq!(
            highlights,
            vec![
                (3..6, MatchHighlightKind::Group(1)),
                (6..18, MatchHighlightKind::Match),
            ]
        );
    }

    #[test]
    fn tokenizes_regex_pattern() {
        let tokens = tokenize_pattern(r"\b(\w+)@");
        assert_eq!(tokens[0], (0..2, PatternTokenKind::Anchor));
        assert_eq!(tokens[1], (2..3, PatternTokenKind::Group));
        assert_eq!(tokens[2], (3..5, PatternTokenKind::Escape));
        assert_eq!(tokens[3], (5..6, PatternTokenKind::Quantifier));
    }
}
