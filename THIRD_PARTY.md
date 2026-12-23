# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `pulldown-cmark`

Copyright 2015 Google Inc., with Raph Levien, Marcus Klaas de Vries and other contributors, under the
[MIT license](licenses/pulldown-cmark/LICENSE).

| Files | Follow |
|:--|:--|
| `pulldown_cmark/src` | The interface and behaviour of version 0.13.6 with its feature `html` and no extensions: `Parser`, `into_offset_iter`, `Event`, `Tag`, `TagEnd`, `html::push_html`, and its rules for blocks, inlines, link reference definitions, entities and HTML, from `src/parse.rs`, `src/firstpass.rs`, `src/scanners.rs`, `src/linklabel.rs`, `src/tree.rs`, `src/html.rs` and `src/lib.rs` |
| `pulldown_cmark/src/entities.rt` | The table of 2,125 named entities of `src/entities.rs`, packed into arrays |
| `pulldown_cmark/src/punct.rt` | The table of Unicode punctuation of `src/puncttable.rs`, and the Unicode whitespace of `src/scanners.rs` |
| `pulldown_cmark/specs` | The HTML that `push_html` writes, written as a definition |

The file headers say GPL-3.0-only, which covers what is new in them. The parts that follow the crate stay under its
MIT license as well, and are marked as changed by this list. The code is new: the text is parsed whole before the
events are given, events hold `String`s instead of `CowStr`s, and loops that run until nothing changes have a fixed
number of rounds.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.
The oracle reads the examples of the CommonMark spec from the crate's test suite in `cargo`'s copy, and writes them
into `tests/vectors`, which is not part of this repository.

## The Rust crate `pulldown-cmark-escape`

Copyright 2015 Google Inc., under the [MIT license](licenses/pulldown-cmark-escape/LICENSE).
`pulldown_cmark/src/html.rt` and `pulldown_cmark/specs/Writer.antt` follow its `escape_html`, `escape_html_body_text` and `escape_href`.

## The Rust crate `unicase`

Version 2.8.1, Copyright (c) 2014-2017 Sean McArthur, under the [MIT](licenses/unicase/LICENSE-MIT) or
[Apache-2.0](licenses/unicase/LICENSE-APACHE) license, as you choose. `pulldown_cmark/src/fold.rt` has its table of
Unicode case folding, which the crate uses to compare link labels, packed into arrays.

## Unicode

The tables of punctuation and case folding come from the Unicode Character Database, Copyright (c) 1991-2025 Unicode,
Inc., under the [Unicode license](https://www.unicode.org/license.txt), through the two crates above.

## CommonMark

The rules follow the [CommonMark spec](https://spec.commonmark.org/0.31.2/) 0.31.2, by John MacFarlane, under the
[Creative Commons Attribution-ShareAlike 4.0](https://creativecommons.org/licenses/by-sa/4.0/) license. Its examples
are used by the tests, read from the crate's copy, and not copied into this repository.

## The random numbers of the tests

`tests/oracle/src/main.rs` has a xorshift generator, written anew after George Marsaglia's paper of 2003.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
