// Copyright 2026 The pulldown-cmark-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `pulldown-cmark` 0.13.6. Each line is one
//! case, `xOPTIONS xTEXT xHTML xEVENTS`, in hex after an `x`:
//!
//! - the bits of the crate's `Options` that are on, one byte: tables 2, footnotes 4, strikethrough 8, task lists 16;
//! - the text: an example of the CommonMark spec or of the crate's tests of those extensions, as the crate's own
//!   test suite has it, or a random text;
//! - the HTML that `html::push_html` writes;
//! - the events of `Parser::new_ext`, in the form that `events` below gives.
//!
//! Usage: `oracle OUT [RANDOM] [SUITE]`. The 652 examples of the spec come first, without extensions; then the
//! examples of the spec and of the extensions' tests with all four on and, for the extensions' tests, without; then
//! RANDOM texts (default 20000) of each of two alphabets without extensions and with all four, and of an alphabet of
//! tables, strikethrough, task lists and footnotes without extensions, with each one, and with all four; then RANDOM
//! texts of an alphabet of code spans over the lines of list items, block quotes and footnotes, lazy or not, without
//! extensions, with footnotes and with all four. SUITE is the crate's `tests/suite` folder; by default it is looked
//! for in cargo's registry.

use pulldown_cmark::{html, CodeBlockKind, Event, LinkType, Options, Parser, Tag, TagEnd};

/// The extensions that the port has.
const ALL: u8 = 2 | 4 | 8 | 16;

/// The events in one form for both programs: a token for each, each ended by a 0 byte. Runs of text are joined, as
/// are the pieces of an HTML block and runs of inline HTML, which the two cut differently.
fn events(text: &str, options: u8) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    // the joined run: its kind (`T`, `M` or `N`) and its bytes
    let mut run: (u8, Vec<u8>) = (0, Vec::new());
    let mut in_block = false;
    let flush = |out: &mut Vec<u8>, run: &mut (u8, Vec<u8>)| {
        if run.0 != 0 {
            out.push(run.0);
            out.extend_from_slice(&run.1);
            out.push(0);
            run.0 = 0;
            run.1.clear();
        }
    };
    for e in Parser::new_ext(text, Options::from_bits_truncate(options as u32)) {
        let piece: Option<(u8, &str)> = match &e {
            Event::Text(t) => Some((if in_block { b'M' } else { b'T' }, t)),
            Event::Html(t) => Some((b'M', t)),
            Event::InlineHtml(t) => Some((b'N', t)),
            _ => None,
        };
        if let Some((kind, t)) = piece {
            if run.0 != kind {
                flush(&mut out, &mut run);
                run.0 = kind;
            }
            run.1.extend_from_slice(t.as_bytes());
            continue;
        }
        flush(&mut out, &mut run);
        let lt = |l: &LinkType| match l {
            LinkType::Inline => b'0',
            LinkType::Reference => b'1',
            LinkType::Collapsed => b'2',
            LinkType::Shortcut => b'3',
            LinkType::Autolink => b'4',
            LinkType::Email => b'5',
            _ => b'9',
        };
        let mut tok: Vec<u8> = Vec::new();
        match e {
            Event::Start(Tag::Paragraph) => tok.push(b'P'),
            Event::Start(Tag::Heading { level, .. }) => tok.extend_from_slice(format!("H{}", level as u8).as_bytes()),
            Event::Start(Tag::BlockQuote(_)) => tok.push(b'Q'),
            Event::Start(Tag::CodeBlock(CodeBlockKind::Indented)) => tok.push(b'C'),
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(i))) => {
                tok.push(b'F');
                tok.extend_from_slice(i.as_bytes());
            }
            Event::Start(Tag::HtmlBlock) => {
                in_block = true;
                tok.push(b'B');
            }
            Event::Start(Tag::List(n)) => match n {
                Some(n) => tok.extend_from_slice(format!("L{}", n).as_bytes()),
                None => tok.extend_from_slice(b"L-"),
            },
            Event::Start(Tag::Item) => tok.push(b'I'),
            Event::Start(Tag::Emphasis) => tok.push(b'E'),
            Event::Start(Tag::Strong) => tok.push(b'S'),
            Event::Start(Tag::Link { link_type, dest_url, title, .. }) => {
                tok.push(b'A');
                tok.push(lt(&link_type));
                tok.extend_from_slice(dest_url.as_bytes());
                tok.push(1);
                tok.extend_from_slice(title.as_bytes());
            }
            Event::Start(Tag::Image { link_type, dest_url, title, .. }) => {
                tok.push(b'G');
                tok.push(lt(&link_type));
                tok.extend_from_slice(dest_url.as_bytes());
                tok.push(1);
                tok.extend_from_slice(title.as_bytes());
            }
            Event::Start(Tag::Table(aligns)) => {
                tok.push(b'W');
                for a in aligns {
                    tok.push(match a {
                        pulldown_cmark::Alignment::None => b'0',
                        pulldown_cmark::Alignment::Left => b'1',
                        pulldown_cmark::Alignment::Center => b'2',
                        pulldown_cmark::Alignment::Right => b'3',
                    });
                }
            }
            Event::Start(Tag::TableHead) => tok.push(b'Y'),
            Event::Start(Tag::TableRow) => tok.push(b'R'),
            Event::Start(Tag::TableCell) => tok.push(b'Z'),
            Event::Start(Tag::Strikethrough) => tok.push(b'D'),
            Event::Start(Tag::FootnoteDefinition(name)) => {
                tok.push(b'O');
                tok.extend_from_slice(name.as_bytes());
            }
            Event::Start(_) => tok.push(b'?'),
            Event::End(t) => {
                tok.push(b'/');
                match t {
                    TagEnd::Paragraph => tok.push(b'P'),
                    TagEnd::Heading(level) => tok.extend_from_slice(format!("H{}", level as u8).as_bytes()),
                    TagEnd::BlockQuote(_) => tok.push(b'Q'),
                    TagEnd::CodeBlock => tok.push(b'C'),
                    TagEnd::HtmlBlock => {
                        in_block = false;
                        tok.push(b'B');
                    }
                    TagEnd::List(ordered) => tok.extend_from_slice(if ordered { b"L1" } else { b"L0" }),
                    TagEnd::Item => tok.push(b'I'),
                    TagEnd::Emphasis => tok.push(b'E'),
                    TagEnd::Strong => tok.push(b'S'),
                    TagEnd::Link => tok.push(b'A'),
                    TagEnd::Image => tok.push(b'G'),
                    TagEnd::Table => tok.push(b'W'),
                    TagEnd::TableHead => tok.push(b'Y'),
                    TagEnd::TableRow => tok.push(b'R'),
                    TagEnd::TableCell => tok.push(b'Z'),
                    TagEnd::Strikethrough => tok.push(b'D'),
                    TagEnd::FootnoteDefinition => tok.push(b'O'),
                    _ => tok.push(b'?'),
                }
            }
            Event::Code(t) => {
                tok.push(b'K');
                tok.extend_from_slice(t.as_bytes());
            }
            Event::SoftBreak => tok.push(b'_'),
            Event::HardBreak => tok.push(b'|'),
            Event::Rule => tok.push(b'-'),
            Event::TaskListMarker(checked) => tok.extend_from_slice(if checked { b"X1" } else { b"X0" }),
            Event::FootnoteReference(name) => {
                tok.push(b'V');
                tok.extend_from_slice(name.as_bytes());
            }
            _ => tok.push(b'?'),
        }
        out.extend_from_slice(&tok);
        out.push(0);
    }
    flush(&mut out, &mut run);
    out
}

fn hex(out: &mut String, bytes: &[u8]) {
    out.push('x');
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
}

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

const PIECES: &[&[&str]] = &[
    &[
        "a", "b", "foo", " ", "  ", "\t", "\n", "\n", "\n\n", "*", "**", "_", "__", "`", "``", "[", "]", "(", ")",
        "!", "<", ">", "&", "&amp;", "&#35;", "\\", "#", "## ", "- ", "+ ", "1. ", "2) ", "> ", "    ", "```", "~~~",
        "---", "===", "***", "<div>", "</div>", "<a href=\"x\">", "<!-- c -->", "http://x.y", "<http://x.y>",
        "[a]: /u", "[a]", "[a][]", "](/u \"t\")", "é", "ü", "日本", "\"", "'", ":", ";", "|", "~", "<b>", "</b>",
        "  \n", "\\\n", "\r\n",
    ],
    &[
        "x", "y z", " ", "\n", "\n", "\n\n", "> ", ">", "- ", "* ", "1. ", "10) ", "  ", "   ", "\t", "*", "**", "***",
        "_", "__", "a*", "*a", "_b_", "[", "]", "[x]", "[x]: <u v> 'w'", "[x][]", "[x][y]", "[y]: /q", "(", ")",
        "](u)", "![", "<", ">", "`", "``", "&#x1F600;", "&nbsp;", "&#0;", "&bogus;", "\\*", "\\", "—", "«", "»",
        "\u{a0}", "\u{3000}", "ẞ", "ss", "SS", "<x-y z='1'>", "</p>", "<?p ?>", "<![CDATA[x]]>", "<!X y>", "#",
        "######", "=", "-", "```", "~~~~", "    ", "<script>", "</script>", "<pre>", "foo@bar.baz", "<foo@bar.baz>",
        "\r\n",
    ],
    &[
        "a", "b c", " ", "  ", "\t", "\n", "\n", "\n", "\n\n", "|", "|", "| ", " |", "||", "\\|", "\\\\|", "-", "--",
        "---", ":-", "-:", ":-:", "|-|", "| --- |", "|:--|--:|", "~", "~~", "~~~", "~a~", "~~b~~", "[ ]", "[x]", "[X]",
        "[ ] ", "[x] ", "- ", "* ", "1. ", "- [ ] ", "- [x] ", "> ", "    ", "*", "**", "_", "`", "`|`", "[", "]",
        "[^", "[^a]", "[^1]", "[^a]: ", "[^1]: ", "]:", "^", "\\", "#", "<div>", "&#124;", "é", "\r\n", "[a]: /u",
        "[a]", "(", ")", "](u)", "!", "<b>", "\u{a0}", ".", "'", "\"t", "[a]:", " /u ",
    ],
    // Code spans over the lines of list items, block quotes and footnotes, lazy or not.
    &[
        "a", "b c", " ", "  ", "\t", "`", "``", "`", " `", "`` ", "\n", "\n", "\n ", "\n  ", "\n   ", "\n    ",
        "\n\t", "\n \t", "\r\n", "\r\n ", "\n\n", "- ", "+ ", "1. ", "10) ", "-  ", "1.   ", "> ", ">", "\n> ",
        "\n- ", "\n  - ", "\n1. ", "[^a]: ", "\n[^b]: ", "*", "-", "    ", "\\", "|", "| a |", "\n|-|", "~~",
    ],
];

fn random_text(r: &mut Random, alphabet: &[&str], most: usize) -> String {
    let n = 1 + r.below(most);
    let mut s = String::new();
    for _ in 0..n {
        s.push_str(alphabet[r.below(alphabet.len())]);
    }
    s
}

/// The examples of one file of the crate's test suite.
fn spec_examples(path: &std::path::Path) -> Vec<String> {
    let src = std::fs::read_to_string(path).expect("read a file of the crate's tests/suite");
    let mut out = Vec::new();
    let mut rest = &src[..];
    let start = "let original = r##\"";
    while let Some(k) = rest.find(start) {
        rest = &rest[k + start.len()..];
        let e = rest.find("\"##;").expect("the end of an example");
        out.push(rest[..e].to_string());
        rest = &rest[e..];
    }
    out
}

fn find_spec() -> std::path::PathBuf {
    let home = std::env::var("CARGO_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from(std::env::var("HOME").expect("HOME")).join(".cargo"));
    let registry = home.join("registry").join("src");
    for entry in std::fs::read_dir(&registry).expect("cargo's registry") {
        let p = entry.expect("an entry").path().join("pulldown-cmark-0.13.6/tests/suite");
        if p.join("spec.rs").exists() {
            return p;
        }
    }
    panic!("no pulldown-cmark-0.13.6/tests/suite under {}", registry.display());
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).expect("name the file to write");
    let random: usize = args.get(2).map(|x| x.parse().expect("a count")).unwrap_or(20000);
    let suite = match args.get(3) {
        Some(p) => std::path::PathBuf::from(p),
        None => find_spec(),
    };
    let spec = spec_examples(&suite.join("spec.rs"));
    assert_eq!(spec.len(), 652, "the spec has 652 examples");
    let mut cases: Vec<(u8, String)> = spec.iter().map(|t| (0, t.clone())).collect();
    cases.extend(spec.iter().map(|t| (ALL, t.clone())));
    for f in ["table", "gfm_table", "strikethrough", "gfm_strikethrough", "gfm_tasklist", "footnotes"] {
        for t in spec_examples(&suite.join(format!("{}.rs", f))) {
            cases.push((0, t.clone()));
            cases.push((ALL, t));
        }
    }
    // A table whose short rows need more empty cells than the crate adds, 1 << 18, and one that needs fewer.
    for rows in [200usize, 300] {
        cases.push((2, wide_table(1000, rows)));
    }
    for (k, alphabet) in PIECES.iter().enumerate() {
        let options: &[u8] = match k {
            0 | 1 => &[0, ALL],
            2 => &[0, 2, 4, 8, 16, ALL],
            _ => &[0, 4, ALL],
        };
        for &o in options {
            let mut r = Random(0x9E37_79B9_7F4A_7C15 + k as u64 + o as u64 * 0x100);
            for _ in 0..random {
                cases.push((o, random_text(&mut r, alphabet, if k == 2 { 40 } else { 30 })));
            }
        }
    }
    let mut out = String::new();
    for (o, t) in &cases {
        let mut h = String::new();
        html::push_html(&mut h, Parser::new_ext(t, Options::from_bits_truncate(*o as u32)));
        hex(&mut out, &[*o]);
        out.push(' ');
        hex(&mut out, t.as_bytes());
        out.push(' ');
        hex(&mut out, h.as_bytes());
        out.push(' ');
        hex(&mut out, &events(t, *o));
        out.push('\n');
    }
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir).expect("make the folder for the cases");
    }
    std::fs::write(path, out).expect("write the cases");
    println!("oracle: {} cases", cases.len());
}

/// A head of `cols` columns, its delimiter row, and `rows` rows of one cell each, `x0` and on, then `after`.
pub fn wide_table(cols: usize, rows: usize) -> String {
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
