// Copyright 2026 The pulldown-cmark-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and checks each case with its options: the
// HTML, the events in the form that tests/oracle describes, and that each range lies in the text. The first lines of
// tests/oracle say how to read it. A second argument says how many failures to show (10). The cases of `KNOWN` are
// counted apart; it exits with 0 only if every other case agrees and each of those differs as listed.

use pulldown_cmark::events::{Event, Tag, TagEnd};

fn nibble(b: u8) -> u8 {
    if b >= b'a' { b - b'a' + 10 } else { b.wrapping_sub(b'0') }
}

/// The hex field that starts at `from`, and where the next one starts.
fn field(data: &[u8], from: usize) -> (Vec<u8>, usize) {
    let mut end = from;
    while end < data.len() && data[end] != b' ' && data[end] != b'\n' {
        end += 1;
    }
    let mut out = Vec::new();
    let mut i = from + 1;
    while i + 1 < end + 1 && i < end {
        out.push(nibble(data[i]) * 16 + nibble(data[i + 1]));
        i += 2;
    }
    (out, end + 1)
}

fn number(out: &mut Vec<u8>, n: u64) {
    if n >= 10 {
        number(out, n / 10);
    }
    out.push(b'0' + (n % 10) as u8);
}

/// Our events in the oracle's form.
fn events(list: &[Event]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut run_kind: u8 = 0;
    let mut run: Vec<u8> = Vec::new();
    let mut in_block = false;
    for e in list {
        let piece: Option<(u8, &String)> = match e {
            Event::Text(t) => Some((if in_block { b'M' } else { b'T' }, t)),
            Event::Html(t) => Some((b'M', t)),
            Event::InlineHtml(t) => Some((b'N', t)),
            _ => None,
        };
        if let Some((kind, t)) = piece {
            if run_kind != kind {
                if run_kind != 0 {
                    out.push(run_kind);
                    out.extend_from_slice(&run);
                    out.push(0);
                    run.clear();
                }
                run_kind = kind;
            }
            run.extend_from_slice(t.as_bytes());
            continue;
        }
        if run_kind != 0 {
            out.push(run_kind);
            out.extend_from_slice(&run);
            out.push(0);
            run.clear();
            run_kind = 0;
        }
        match e {
            Event::Start(tag) => match tag {
                Tag::Paragraph => out.push(b'P'),
                Tag::Heading(level) => {
                    out.push(b'H');
                    number(&mut out, *level as u64);
                }
                Tag::BlockQuote => out.push(b'Q'),
                Tag::CodeBlock(None) => out.push(b'C'),
                Tag::CodeBlock(Some(info)) => {
                    out.push(b'F');
                    out.extend_from_slice(info.as_bytes());
                }
                Tag::HtmlBlock => {
                    in_block = true;
                    out.push(b'B');
                }
                Tag::List(start) => {
                    out.push(b'L');
                    match start {
                        Some(n) => number(&mut out, *n),
                        None => out.push(b'-'),
                    }
                }
                Tag::Item => out.push(b'I'),
                Tag::Emphasis => out.push(b'E'),
                Tag::Strong => out.push(b'S'),
                Tag::Link(kind, dest, title) | Tag::Image(kind, dest, title) => {
                    out.push(if let Tag::Link(..) = tag { b'A' } else { b'G' });
                    out.push(b'0' + *kind);
                    out.extend_from_slice(dest.as_bytes());
                    out.push(1);
                    out.extend_from_slice(title.as_bytes());
                }
                Tag::Table(aligns) => {
                    out.push(b'W');
                    for &a in aligns {
                        out.push(b'0' + a);
                    }
                }
                Tag::TableHead => out.push(b'Y'),
                Tag::TableRow => out.push(b'R'),
                Tag::TableCell => out.push(b'Z'),
                Tag::Strikethrough => out.push(b'D'),
                Tag::FootnoteDefinition(name) => {
                    out.push(b'O');
                    out.extend_from_slice(name.as_bytes());
                }
            },
            Event::End(tag) => {
                out.push(b'/');
                match tag {
                    TagEnd::Paragraph => out.push(b'P'),
                    TagEnd::Heading(level) => {
                        out.push(b'H');
                        number(&mut out, *level as u64);
                    }
                    TagEnd::BlockQuote => out.push(b'Q'),
                    TagEnd::CodeBlock => out.push(b'C'),
                    TagEnd::HtmlBlock => {
                        in_block = false;
                        out.push(b'B');
                    }
                    TagEnd::List(ordered) => out.extend_from_slice(if *ordered { b"L1" } else { b"L0" }),
                    TagEnd::Item => out.push(b'I'),
                    TagEnd::Emphasis => out.push(b'E'),
                    TagEnd::Strong => out.push(b'S'),
                    TagEnd::Link => out.push(b'A'),
                    TagEnd::Image => out.push(b'G'),
                    TagEnd::Table => out.push(b'W'),
                    TagEnd::TableHead => out.push(b'Y'),
                    TagEnd::TableRow => out.push(b'R'),
                    TagEnd::TableCell => out.push(b'Z'),
                    TagEnd::Strikethrough => out.push(b'D'),
                    TagEnd::FootnoteDefinition => out.push(b'O'),
                }
            }
            Event::Code(t) => {
                out.push(b'K');
                out.extend_from_slice(t.as_bytes());
            }
            Event::SoftBreak => out.push(b'_'),
            Event::HardBreak => out.push(b'|'),
            Event::Rule => out.push(b'-'),
            Event::TaskListMarker(checked) => out.extend_from_slice(if *checked { b"X1" } else { b"X0" }),
            Event::FootnoteReference(name) => {
                out.push(b'V');
                out.extend_from_slice(name.as_bytes());
            }
            _ => out.push(b'?'),
        }
        out.push(0);
    }
    if run_kind != 0 {
        out.push(run_kind);
        out.extend_from_slice(&run);
        out.push(0);
    }
    out
}

/// The cases, of the oracle's default count, where this port and the crate are known to differ: the options, why,
/// and the text. The test fails if one of them agrees, so that the list stays true. Three reasons:
///
/// - "tabs": tabs before the lines of a code block in nested list items, where the crate keeps one space more or
///   less of the line than this port;
/// - "loose": whether a list item with a footnote definition in it is loose. The crate decides it with one flag for
///   the whole text, which an empty footnote definition sets as a blank line does, and which the next block clears.
/// - "limit": a table whose short rows need more than 1 << 18 empty cells. The crate stops at the row that passes
///   that, leaves it short, and reads the rest of the text, that row's too, as a paragraph inside the table; this port
///   ends the table before that row, so that every row stays full, and the rest is a paragraph after it.
fn known_cases() -> Vec<(u8, &'static str, String)> {
    let mut v: Vec<(u8, &'static str, String)> = Vec::new();
    for (o, w, t) in known_texts() {
        v.push((o, w, t.to_string()));
    }
    v.push((2, "limit", wide_table(1000, 300)));
    v
}

/// The text of the oracle's `wide_table`: a head of `cols` columns, its delimiter row, `rows` rows of one cell each.
fn wide_table(cols: usize, rows: usize) -> String {
    let mut t = "|a".repeat(cols);
    t.push_str("|\n");
    t.push_str(&"|-".repeat(cols));
    t.push_str("|\n");
    for i in 0..rows {
        t.push_str(&format!("x{}\n", i));
    }
    t.push_str("after\n");
    t
}

/// Whether `needle` is in `hay`.
fn has(hay: &[u8], needle: &[u8]) -> bool {
    if needle.len() > hay.len() {
        return false;
    }
    for i in 0..hay.len() - needle.len() + 1 {
        if &hay[i..i + needle.len()] == needle {
            return true;
        }
    }
    false
}

fn known_texts() -> Vec<(u8, &'static str, &'static str)> {
    vec![
        (0, "tabs", "\n>       \n   `1. \n   \n|-|\\\n \n    ~~| a |\n- |\r\n*  \n    *\n-  \n\t``` \n \t\n\t"),
        (0, "tabs", "-  \n \t10)  `*\n\t``` |b c\n     + \n\n1.       -  > \n- \n   \n \t"),
        (4, "tabs", "```\t- \n\n```\n\t10) ``` 10) \n- \n\t```- \n  \n\t\n    "),
        (4, "loose", "\n[^b]: >-  \n   \n|-|\n- - > 10) [^a]: \n- a\n> 10) - \n\t\n\n*    \n- \n  - \r\n-"),
        (30, "loose", "`` \r\n\r\n - >-  [^a]: \n   |\n\n\t\t\n[^b]: "),
        (30, "loose", "\n    1. \n  ``~~`b c `1.   ``\\\n  `` \r\n `b c\n1. -  >[^a]: \n\t`` \n- | a |"),
        (30, "tabs", "-  \n  10) `\n \t```\n    ~~`` \n\\\n|-|\n\n``\n   \n|-|\n    \n10) \n  - 1.   "),
        (30, "loose", "1.   b c[^a]: ~~\r\n ~~> ``| a |\n  -       a1. \n1. \n- `\r\n-  >[^a]: \n \t1. \n- \n|-|"),
        (30, "loose", "- >    >[^a]: \n    `\n|-|[^a]: | a |\n1. \n\n    \n- "),
        (30, "loose", "+ \n     - >  [^a]: \n\t    `\n  - > \n|-|"),
        (30, "loose", "\r\n `\n>  `\n1. [^a]: 1.   `1. ``b c `1.     \r\n \n\t\t[^a]: - \n   \t*``\n \n "),
    ]
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let show: usize = std::env::args().nth(2).and_then(|x| x.parse().ok()).unwrap_or(10);
    let mut passed = 0;
    let mut failed = 0;
    let mut known = 0;
    let known_list = known_cases();
    let mut bad_ranges = 0;
    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let (options, next) = field(&data, from);
        let (text, next) = field(&data, next);
        let (want_html, next) = field(&data, next);
        let (want_events, next) = field(&data, next);
        from = next;
        let text = match std::str::from_utf8(&text) {
            Ok(t) => t,
            Err(_) => {
                println!("line {}: the text isn't UTF-8", line);
                failed += 1;
                continue;
            }
        };
        let bits = if options.len() > 0 { options[0] as u32 } else { 0 };
        let parsed = pulldown_cmark::parse_ext(text, pulldown_cmark::Options::from_bits_truncate(bits));
        let mut html = String::new();
        pulldown_cmark::html::push_html(&mut html, &parsed.events);
        bad_ranges += parsed.bad;
        let mut wrong = 0;
        if html.as_bytes() != want_html.as_slice() {
            wrong = 1;
        } else if events(&parsed.events) != want_events {
            wrong = 2;
        }
        for &(s, e) in &parsed.ranges {
            if !(s <= e && text.is_char_boundary(s) && text.is_char_boundary(e)) {
                wrong = 3;
            }
        }
        let listed = known_list.iter().find(|k| k.0 as u32 == bits && k.2 == text);
        if let Some(k) = listed {
            // past the limit, the table ends before the row that would pass it
            let ends = k.1 != "limit" || has(html.as_bytes(), b"</tbody></table>\n<p>x262\nx263");
            if wrong == 1 && ends {
                known += 1;
            } else {
                failed += 1;
                println!("line {}: a known difference ({}) is gone or changed: {:?}", line, k.1, text);
                let mut at_p = html.len().saturating_sub(120);
                for i in 0..html.len().saturating_sub(3) {
                    if &html.as_bytes()[i..i + 3] == b"<p>" {
                        at_p = i.saturating_sub(80);
                        break;
                    }
                }
                let to = if at_p + 160 < html.len() { at_p + 160 } else { html.len() };
                println!("  got: ..{:?}..", String::from_utf8_lossy(&html.as_bytes()[at_p..to]));
            }
        } else if wrong == 0 {
            passed += 1;
        } else {
            failed += 1;
            if failed <= show {
                let what = if wrong == 1 { "HTML" } else if wrong == 2 { "events" } else { "ranges" };
                println!("wrong {}: line {}, options {}: {:?}", what, line, bits, text);
                if wrong == 1 {
                    println!("  want {:?}", String::from_utf8_lossy(&want_html));
                    println!("  got  {:?}", html);
                }
            }
        }
    }
    println!(
        "vector_test: {} agree, {} known differences, {} failed; {} ranges that didn't fit",
        passed, known, failed, bad_ranges
    );
    if known != known_list.len() {
        println!("{} of the {} known differences weren't seen", known_list.len() - known, known_list.len());
    }
    if failed != 0 || known != known_list.len() || passed < 652 {
        std::process::exit(1);
    }
}
