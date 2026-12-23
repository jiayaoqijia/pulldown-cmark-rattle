// Copyright 2026 The pulldown-cmark-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

use pulldown_cmark::{html, Parser};

pub(crate) fn events(t: &str) -> usize {
    Parser::new(t).count()
}

pub(crate) fn html(t: &str) -> usize {
    let mut s = String::new();
    html::push_html(&mut s, Parser::new(t));
    s.len()
}

fn main() {
    times::all();
}
