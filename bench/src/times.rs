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

// About `size` bytes of mixed blocks
fn document(size: usize) -> String {
    let mut r = Random { state: 20261223 };
    let mut out = String::new();
    while out.len() < size {
        out.push_str(BLOCKS[(r.next() % BLOCKS.len() as u64) as usize]);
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

pub fn all() {
    let doc = document(100_000);
    timed("events of a 100 kB document", || crate::events(black_box(&doc)));
    timed("HTML of a 100 kB document", || crate::html(black_box(&doc)));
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
}
