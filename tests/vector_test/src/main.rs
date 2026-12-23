// Copyright 2026 The pulldown-cmark-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and checks each case: the HTML, the events in
// the form that tests/oracle describes, and that each range lies in the text. The first lines of tests/oracle say
// how to read it.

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
                }
            }
            Event::Code(t) => {
                out.push(b'K');
                out.extend_from_slice(t.as_bytes());
            }
            Event::SoftBreak => out.push(b'_'),
            Event::HardBreak => out.push(b'|'),
            Event::Rule => out.push(b'-'),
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
    let mut passed = 0;
    let mut failed = 0;
    let mut bad_ranges = 0;
    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let (text, next) = field(&data, from);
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
        let parsed = pulldown_cmark::parse(text);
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
        if wrong == 0 {
            passed += 1;
        } else {
            failed += 1;
            if failed <= 10 {
                let what = if wrong == 1 { "HTML" } else if wrong == 2 { "events" } else { "ranges" };
                println!("wrong {}: line {}: {:?}", what, line, text);
                if wrong == 1 {
                    println!("  want {:?}", String::from_utf8_lossy(&want_html));
                    println!("  got  {:?}", html);
                }
            }
        }
    }
    println!("vector_test: {} passed, {} failed; {} ranges that didn't fit", passed, failed, bad_ranges);
    if failed != 0 || passed < 652 {
        std::process::exit(1);
    }
}
