// Copyright 2026 The pulldown-cmark-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

use pulldown_cmark::{html, Options, Parser};

pub(crate) fn events(t: &str) -> usize {
    Parser::new(t).count()
}

pub(crate) fn html(t: &str) -> usize {
    let mut s = String::new();
    html::push_html(&mut s, Parser::new(t));
    s.len()
}

pub(crate) fn html_gfm(t: &str) -> usize {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES;
    let mut s = String::new();
    html::push_html(&mut s, Parser::new_ext(t, options));
    s.len()
}

fn main() {
    if std::env::args().any(|a| a == "growth") {
        times::growth();
    } else {
        times::all();
    }
}
