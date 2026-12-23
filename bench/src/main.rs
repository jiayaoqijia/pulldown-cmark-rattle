// Copyright 2026 The pulldown-cmark-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

pub(crate) fn events(t: &str) -> usize {
    pulldown_cmark::parse(t).events.len()
}

pub(crate) fn html(t: &str) -> usize {
    pulldown_cmark::to_html(t).len()
}

pub(crate) fn html_gfm(t: &str) -> usize {
    let mut options = pulldown_cmark::Options::empty();
    options.insert(pulldown_cmark::Options::ENABLE_TABLES);
    options.insert(pulldown_cmark::Options::ENABLE_STRIKETHROUGH);
    options.insert(pulldown_cmark::Options::ENABLE_TASKLISTS);
    options.insert(pulldown_cmark::Options::ENABLE_FOOTNOTES);
    pulldown_cmark::to_html_ext(t, options).len()
}

fn main() {
    if std::env::args().any(|a| a == "growth") {
        times::growth();
    } else {
        times::all();
    }
}
