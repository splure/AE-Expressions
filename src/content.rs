//! Reads `assets/expressions.md`.
//!
//! `##` starts a section, `###` an entry, `>` lists the properties it goes on,
//! fences are code. Text right after a `##` is the section's summary.

#[derive(Default)]
pub struct Library {
    pub sections: Vec<Section>,
    pub entries: Vec<Entry>,
}

pub struct Section {
    pub title: String,
    pub summary: String,
}

#[derive(Default)]
pub struct Entry {
    pub section: usize,
    pub title: String,
    pub tags: Vec<String>,
    pub text: Vec<String>,
    pub code: Option<String>,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Style {
    Plain,
    Bold,
    Code,
}

pub fn parse(source: &str) -> Library {
    let mut lib = Library::default();
    let mut in_entry = false;
    let mut lines = source.lines();
    while let Some(line) = lines.next() {
        if let Some(title) = line.strip_prefix("## ") {
            lib.sections.push(Section {
                title: title.into(),
                summary: String::new(),
            });
            in_entry = false;
            continue;
        }
        if let Some(title) = line.strip_prefix("### ") {
            lib.entries.push(Entry {
                section: lib.sections.len().saturating_sub(1),
                title: title.into(),
                ..Entry::default()
            });
            in_entry = true;
            continue;
        }
        if line.trim().is_empty() {
            continue;
        }
        if !in_entry {
            if let Some(section) = lib.sections.last_mut() {
                section.summary = line.into();
            }
            continue;
        }
        let Some(entry) = lib.entries.last_mut() else {
            continue;
        };
        if let Some(tags) = line.strip_prefix("> ") {
            entry.tags = tags.split(',').map(|t| t.trim().to_owned()).collect();
        } else if line.starts_with("```") {
            let code: Vec<&str> = lines
                .by_ref()
                .take_while(|l| !l.starts_with("```"))
                .collect();
            entry.code = Some(code.join("\n"));
        } else {
            entry
                .text
                .push(line.strip_prefix("- ").unwrap_or(line).into());
        }
    }
    lib
}

impl Library {
    /// Properties used by at least two entries, most common first.
    pub fn common_tags(&self) -> Vec<String> {
        let mut counts: Vec<(String, usize)> = Vec::new();
        for tag in self.entries.iter().flat_map(|e| &e.tags) {
            match counts.iter_mut().find(|(t, _)| t == tag) {
                Some((_, n)) => *n += 1,
                None => counts.push((tag.clone(), 1)),
            }
        }
        counts.retain(|(_, n)| *n >= 2);
        counts.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        counts.into_iter().map(|(t, _)| t).collect()
    }

    /// Entries containing every word of `query`, title matches first.
    pub fn search(&self, query: &str) -> Vec<usize> {
        let query = query.to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        if words.is_empty() {
            return Vec::new();
        }
        let has_all = |text: &str| {
            let text = text.to_lowercase();
            words.iter().all(|w| text.contains(w))
        };
        let (mut hits, mut rest) = (Vec::new(), Vec::new());
        for (i, e) in self.entries.iter().enumerate() {
            if has_all(&e.title) {
                hits.push(i);
            } else if has_all(&format!(
                "{} {} {} {} {}",
                e.title,
                self.sections[e.section].title,
                e.tags.join(" "),
                e.text.join(" "),
                e.code.as_deref().unwrap_or_default()
            )) {
                rest.push(i);
            }
        }
        hits.append(&mut rest);
        hits
    }
}

/// Splits `**bold**` and `` `code` `` out of a line of text.
pub fn inline(mut text: &str) -> Vec<(Style, &str)> {
    let mut spans = Vec::new();
    while !text.is_empty() {
        let next = [("**", Style::Bold), ("`", Style::Code)]
            .into_iter()
            .filter_map(|(mark, style)| {
                let start = text.find(mark)?;
                let inner = start + mark.len();
                let end = inner + text[inner..].find(mark)?;
                Some((start, inner, end, mark.len(), style))
            })
            .min_by_key(|(start, ..)| *start);
        let Some((start, inner, end, mark_len, style)) = next else {
            spans.push((Style::Plain, text));
            break;
        };
        if start > 0 {
            spans.push((Style::Plain, &text[..start]));
        }
        spans.push((style, &text[inner..end]));
        text = &text[end + mark_len..];
    }
    spans
}

/// Splits a line of code into literals (numbers and strings, `true`) and the rest.
pub fn literals(source: &str) -> Vec<(bool, &str)> {
    let bytes = source.as_bytes();
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'$';
    let mut spans = Vec::new();
    let (mut start, mut i) = (0, 0);
    while i < bytes.len() {
        let end = if bytes[i] == b'"' {
            source[i + 1..].find('"').map_or(bytes.len(), |n| i + n + 2)
        } else if bytes[i].is_ascii_digit() && (i == 0 || !word(bytes[i - 1])) {
            let number = |b: &u8| b.is_ascii_digit() || *b == b'.';
            i + bytes[i..].iter().take_while(|b| number(b)).count()
        } else {
            i += 1;
            continue;
        };
        if start < i {
            spans.push((false, &source[start..i]));
        }
        spans.push((true, &source[i..end]));
        (start, i) = (end, end);
    }
    if start < bytes.len() {
        spans.push((false, &source[start..]));
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = include_str!("../assets/expressions.md");

    #[test]
    fn bundled_file_parses() {
        let lib = parse(SOURCE);
        assert_eq!(lib.sections.len(), 9);
        assert!(lib.sections.iter().all(|s| !s.summary.is_empty()));
        let code = lib.entries.iter().filter(|e| e.code.is_some());
        assert_eq!(code.clone().count(), SOURCE.matches("```js").count());
        assert!(code.clone().all(|e| !e.tags.is_empty()));
    }

    #[test]
    fn search_puts_title_matches_first() {
        let lib = parse(SOURCE);
        let hits = lib.search("WIGGLE");
        assert!(hits.len() > 2);
        assert!(lib.entries[hits[0]].title.contains("iggle"));
        assert!(lib.search("  ").is_empty());
        assert!(lib.search("zzzz").is_empty());
    }

    #[test]
    fn literals_are_split_out() {
        assert_eq!(
            literals(r#"v2 = f("a 1", 0.5);"#),
            [
                (false, "v2 = f("),
                (true, "\"a 1\""),
                (false, ", "),
                (true, "0.5"),
                (false, ");"),
            ]
        );
        for line in SOURCE.lines() {
            let joined: String = literals(line).iter().map(|(_, s)| *s).collect();
            assert_eq!(joined, line);
        }
    }

    #[test]
    fn inline_styles() {
        assert_eq!(
            inline("**Use on:** press `*` now"),
            [
                (Style::Bold, "Use on:"),
                (Style::Plain, " press "),
                (Style::Code, "*"),
                (Style::Plain, " now"),
            ]
        );
    }
}
