// Copyright 2026 The pulldown-cmark-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `pulldown-cmark`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 24
    }
}

const BLOCKS: &[&str] = &[
    "# A heading with *emphasis*\n\n",
    concat!(
        "A paragraph with **strong** text, `code`, a [link](http://example.com \"title\") and an ![image](i.png).\n",
        "It goes on to a second line, with an <http://auto.link> and &amp; entities &#35;.\n\n",
    ),
    "- an item\n- another *item*\n  - a nested one\n\n",
    "1. first\n2. second with [a ref][r]\n\n",
    "> a quote\n> with two lines\n\n",
    "```rust\nfn main() {\n    println!(\"hi\");\n}\n```\n\n",
    "    indented code\n    more of it\n\n",
    "<div>\nsome html\n</div>\n\n",
    "***\n\n",
    "[r]: /url \"a title\"\n\n",
    "Setext heading\n--------------\n\n",
    "Text with _under_ and *star* and ***both*** and a hard  \nbreak.\n\n",
];

// Blocks of the extensions: tables, strikethrough, task lists and footnotes
const GFM_BLOCKS: &[&str] = &[
    "| a | b | c |\n|:--|:-:|--:|\n| one | *two* | `3` |\n| four | ~~five~~ | 6 |\n\n",
    "- [ ] to do\n- [x] done with ~struck~ text\n\n",
    "A note[^n] and another[^m].\n\n[^n]: The first note.\n\n[^m]: The second, with **strong** text.\n\n",
];

// About `size` bytes of mixed blocks, with those of the extensions if `gfm`
fn document(size: usize, gfm: bool) -> String {
    let mut r = Random { state: 20261223 };
    let mut out = String::new();
    while out.len() < size {
        let n = BLOCKS.len() + if gfm { GFM_BLOCKS.len() } else { 0 };
        let k = (r.next() % n as u64) as usize;
        out.push_str(if k < BLOCKS.len() { BLOCKS[k] } else { GFM_BLOCKS[k - BLOCKS.len()] });
    }
    out
}

// `piece` again and again, to about `size` bytes
fn repeated(piece: &str, size: usize) -> String {
    let mut out = String::new();
    while out.len() < size {
        out.push_str(piece);
    }
    out
}

const RUNS: usize = 15;

fn timed<F: FnMut() -> usize>(name: &str, mut f: F) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        black_box(f());
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{:<44} {:>12} ns", name, best);
}

// Texts made of `n` of something, for the growth table
fn case(k: usize, n: usize) -> String {
    let mut t = String::new();
    match k {
        0 => {
            t.push_str("a\n");
            t.push_str(&"b\n".repeat(n));
        }
        1 => {
            t.push_str("> a\n");
            t.push_str(&"> b\n".repeat(n));
        }
        2 => {
            t.push_str("> > a\n");
            t.push_str(&"> > b\n".repeat(n));
        }
        3 => {
            t.push_str("- a\n");
            t.push_str(&"  b\n".repeat(n));
        }
        4 => {
            t.push_str("- > a\n");
            t.push_str(&"b\n".repeat(n));
        }
        5 => {
            t.push_str("`a\n");
            t.push_str(&"b\n".repeat(n));
            t.push_str("`\n");
        }
        6 => {
            t.push_str("- `a\n");
            t.push_str(&"b\n".repeat(n));
            t.push_str("`\n");
        }
        7 => t.push_str(&"[a ".repeat(n)),
        8 => t.push_str(&"![a ".repeat(n)),
        9 => t.push_str(&"<a ".repeat(n)),
        10 => {
            for i in 0..n {
                t.push_str(&"`".repeat(i % 40 + 1));
                t.push_str("a ");
            }
        }
        11 => t.push_str(&"*a_ ".repeat(n)),
        12 => t.push_str(&"~a ".repeat(n)),
        13 => {
            for i in 0..n {
                t.push_str(&format!("[l{}]: /u{}\n", i, i));
            }
            t.push('\n');
            for i in 0..n {
                t.push_str(&format!("[l{}] ", i));
            }
        }
        14 => {
            for i in 0..n {
                t.push_str(&format!("[^f{}]: a note\n\n", i));
            }
            for i in 0..n {
                t.push_str(&format!("[^f{}] ", i));
            }
        }
        15 => {
            t.push_str("| a | b |\n|---|---|\n");
            t.push_str(&"| c | d |\n".repeat(n));
        }
        16 => {
            t.push_str(&"| a ".repeat(n));
            t.push_str("|\n");
            t.push_str(&"|---".repeat(n));
            t.push_str("|\n");
            t.push_str(&"| b ".repeat(n));
            t.push_str("|\n");
        }
        17 => {
            t.push_str(&"> ".repeat(n));
            t.push_str("a\n");
        }
        18 => {
            t.push_str(&"[".repeat(n));
            t.push('a');
            t.push_str(&"]".repeat(n));
        }
        19 => {
            t.push('a');
            t.push_str(&" ".repeat(n));
            t.push_str("\nb\n");
        }
        20 => t.push_str(&"&amp; ".repeat(n)),
        21 => {
            t.push_str("a ");
            t.push_str(&"| ".repeat(n));
            t.push_str("\n-|-\n");
        }
        22 => t.push_str(&"a <!-- ".repeat(n)),
        23 => t.push_str(&"a <? ".repeat(n)),
        24 => t.push_str(&"a <![CDATA[ ".repeat(n)),
        25 => t.push_str(&"a <!A ".repeat(n)),
        26 => {
            t.push_str("- [x\n");
            t.push_str(&"  -|-\n".repeat(n));
        }
        27 => {
            t.push_str("[a]: /u\n");
            t.push_str(&"-|-\n".repeat(n));
        }
        28 => {
            t.push_str(&"|a".repeat(n));
            t.push_str("|\n");
            t.push_str(&"|-".repeat(n));
            t.push_str("|\n");
            t.push_str(&"x\n".repeat(n));
        }
        29 => {
            for i in 1..n + 1 {
                t.push_str(&"`".repeat(i));
                t.push_str("a ");
            }
        }
        30 => {
            t.push_str(&"*a_b ".repeat(n));
            t.push_str(&"c* d_ ".repeat(n));
        }
        _ => t.push_str(&"[a]: <b\n".repeat(n)),
    }
    t
}

const CASES: &[(&str, usize)] = &[
    ("lines in a paragraph", 10_000),
    ("lines in a quote", 10_000),
    ("lines in a nested quote", 10_000),
    ("lines in a list item", 10_000),
    ("lazy lines of a quote in an item", 10_000),
    ("one code span over n lines", 10_000),
    ("a code span over lazy lines", 10_000),
    ("unclosed [", 10_000),
    ("unclosed ![", 10_000),
    ("unclosed <", 10_000),
    ("backtick runs of 1 to 40", 2_000),
    ("*a_ pairs", 10_000),
    ("~ (extensions)", 10_000),
    ("link reference definitions and uses", 2_000),
    ("footnotes and uses (extensions)", 2_000),
    ("a table with n rows (extensions)", 10_000),
    ("a table with n columns (extensions)", 2_000),
    ("quotes n deep", 2_000),
    ("brackets n deep", 2_000),
    ("trailing spaces", 20_000),
    ("entities", 10_000),
    ("| before a delimiter row (extensions)", 10_000),
    ("unclosed <!--", 10_000),
    ("unclosed <?", 10_000),
    ("unclosed <![CDATA[", 10_000),
    ("unclosed <!A", 10_000),
    ("lines -|- in an item after [x (extensions)", 2_500),
    ("lines -|- after a definition (extensions)", 2_500),
    ("n columns, n rows of x (extensions)", 250),
    ("backtick runs of lengths 1 to n", 100),
    ("*a_b, then c* d_", 2_500),
    ("lines [a]: <b", 10_000),
];

/// How the time grows: each text at n, 2n and 4n, and the time at 4n over that at n (4 if it grows with the length).
pub fn growth() {
    println!("{:<44} {:>8} {:>12} {:>12} {:>12} {:>6}", "growth", "n", "n", "2n", "4n", "4n/n");
    for (k, &(name, n)) in CASES.iter().enumerate() {
        let gfm = name.contains("(extensions)");
        let mut times = [0u64; 3];
        for (j, m) in [n, 2 * n, 4 * n].iter().enumerate() {
            let t = case(k, *m);
            let mut best = u64::MAX;
            for _ in 0..5 {
                let start = Instant::now();
                black_box(if gfm { crate::html_gfm(black_box(&t)) } else { crate::html(black_box(&t)) });
                best = best.min(start.elapsed().as_nanos() as u64);
            }
            times[j] = best;
        }
        let ratio = times[2] as f64 / times[0].max(1) as f64;
        println!("{:<44} {:>8} {:>12} {:>12} {:>12} {:>6.1}", name, n, times[0], times[1], times[2], ratio);
    }
}

pub fn all() {
    let doc = document(100_000, false);
    timed("events of a 100 kB document", || crate::events(black_box(&doc)));
    timed("HTML of a 100 kB document", || crate::html(black_box(&doc)));
    let gfm = document(100_000, true);
    timed("HTML of a 100 kB document with extensions", || crate::html_gfm(black_box(&gfm)));
    // Texts that make a parser do the most work for each byte, at two sizes: the time should grow with the size.
    let hard = [
        ("emphasis", "*a _b "),
        ("open brackets", "[a "),
        ("links", "[a](b "),
        ("backticks", "`a ``b "),
        ("angles", "<a <b "),
        ("quotes", "> "),
        ("list items", "- "),
    ];
    for (name, piece) in hard.iter() {
        for size in [25_000usize, 100_000] {
            let t = repeated(piece, size);
            timed(&format!("HTML of {} {} kB", name, size / 1000), || crate::html(black_box(&t)));
        }
    }
    // The same for the extensions, with all four on
    let hard_gfm = [
        ("table cells", "| a ", true),
        ("tildes", "~a ~~b ", false),
        ("footnote references", "[^a] ", false),
    ];
    for (name, piece, table) in hard_gfm.iter() {
        for size in [25_000usize, 100_000] {
            let mut t = String::new();
            if *table {
                t.push_str("| x | y |\n|---|---|\n");
            }
            t.push_str(&repeated(piece, size));
            timed(&format!("HTML of {} {} kB", name, size / 1000), || crate::html_gfm(black_box(&t)));
        }
    }
}
