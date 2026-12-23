// Copyright 2026 The pulldown-cmark-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

pub(crate) fn events(t: &str) -> usize {
    pulldown_cmark::parse(t).events.len()
}

pub(crate) fn html(t: &str) -> usize {
    pulldown_cmark::to_html(t).len()
}

fn main() {
    times::all();
}
