---
name: pulldown-cmark-rattle
description: "Use pulldown-cmark-rattle, CommonMark for Rattle with proofs. Use when Rattle code (.rt files) parses Markdown, walks Markdown events or their ranges in the text, or writes HTML from Markdown; when porting Rust code that uses the `pulldown-cmark` crate; or when a proof has to say that events nest, that table rows are full, that ranges fit the text or that HTML output is escaped. Also for GitHub tables, strikethrough, task lists and footnotes."
license: GPL-3.0-only
---

# pulldown-cmark-rattle

The Rust crate `pulldown-cmark` 0.13.6 with its feature `html` and the extensions for tables, strikethrough, task lists
and footnotes: CommonMark parsed into events, each with its range in the text, and `push_html`. A partial port. Proved:
nothing panics or overflows and every call ends; the events are balanced; every row of a table has as many cells as the
table has columns; every range is in the text at character boundaries; `push_html` writes its definition, and its
escapes leave no `<` or `>` in text and no `"` in attributes; thematic breaks, ATX openings and code fences follow their
definitions. Tested only: that the events are CommonMark's and GFM's, against the crate.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `pulldown-cmark-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/pulldown-cmark-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "pulldown_cmark_rattle")
   local_path_override(module_name = "pulldown_cmark_rattle", path = "../pulldown-cmark-rattle")
   ```

3. Add `"@pulldown_cmark_rattle//pulldown_cmark"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use pulldown_cmark::{Event, Parser, Tag, TagEnd};

let html = pulldown_cmark::to_html("# Hi\n\n*there*\n");      // "<h1>Hi</h1>\n<p><em>there</em></p>\n"
let mut out = String::new();
let parsed = pulldown_cmark::parse("a < b");
pulldown_cmark::html::push_html(&mut out, parsed.events.as_slice());  // "<p>a &lt; b</p>\n"
for (event, (start, end)) in Parser::new("* one\n").into_offset_iter() { /* … */ }
```

- `Parser::new(text)` is an iterator of `Event`s; `into_offset_iter` gives `(Event, (start, end))`, where the crate
  gives a `Range<usize>`.
- `push_html` takes a slice of events, where the crate takes an iterator, and appends to a `String`.
- Events hold `String`s. `Tag::Link(kind, dest, title)` and `Tag::Image(…)` have the kind of link as a number;
  `Tag::CodeBlock(None)` is indented code, `Some(info)` fenced; `Tag::List(Some(n))` is ordered, from `n`.
- `parse_ext(text, options)`, `Parser::new_ext` and `to_html_ext` take `Options`. Join them with `insert`, as
  `let mut o = Options::empty(); o.insert(Options::ENABLE_TABLES);`, since there is no `|` on them. There are
  `ENABLE_TABLES`, `ENABLE_STRIKETHROUGH`, `ENABLE_TASKLISTS` and `ENABLE_FOOTNOTES`, and no other extension: no smart
  punctuation, heading attributes, metadata blocks or math.
- `Tag::Table(aligns)` holds a `Vec<u8>`, 0 none, 1 left, 2 center, 3 right. `Event::TaskListMarker(checked)` and
  `Event::FootnoteReference(name)` are the new leaves; `Tag::TableHead`, `TableRow`, `TableCell`, `Strikethrough` and
  `FootnoteDefinition(name)` the new tags. A `match` on `Event` has to name all of them.

## Prove with it

`Rattle.pulldown_cmark.specs` has the definitions. Import them in a `ghost { from Rattle.pulldown_cmark.specs use … };`
line.

| Word | Meaning |
|:--|:--|
| `Balanced events` | Each end closes the tag opened last and not yet closed, and every tag is closed |
| `RowsFull events` | No table is in a table, and every head and row of a table has as many cells as it has columns |
| `Fits text ranges` | Each range is in the text, starts no later than it ends, and both ends are character boundaries |
| `html events`, `html_escaped events` | The bytes `push_html` and `push_html_escaped` write |
| `escape (piece body) s`, `escape piece_href s` | Text or an attribute, and a link destination, escaped |
| `thematic l`, `atx_open l`, `fence_open l` | Three rules of CommonMark over the bytes of a line |

| After | The fact is |
|:--|:--|
| `Parser::new(text)` | Its model is the text and the events still to come; the events are `Balanced` |
| `into_offset_iter()` | The same text and events, each with a range; the ranges `Fits` the text |
| `parse(text)`, `parse_ext(text, o)` | `Balanced result.events`, `RowsFull result.events`, `Fits text.now result.ranges`, as many ranges as events |
| `push_html(out, events)` | `out.new ≡ out.old ++ html events.now` |
| `to_html(text)` | `result.now ≡ html events` for some `events` with `Balanced events` |

`Rattle.pulldown_cmark.specs.Lemmas.Rows` has `rows_prefix`: every first part of a list with `RowsFull` passes the check
too. `Rattle.pulldown_cmark.specs.Lemmas.Escapes` has the lemmas on the escapes: `read_escape`, `text_has_no_lt`,
`attribute_has_no_quote`, `href_has_no_quote` and others. That the events are CommonMark's is tested against the
crate, not proved.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes several minutes on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
