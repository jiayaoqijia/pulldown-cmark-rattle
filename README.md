<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">pulldown-cmark-rattle</h1>

<p align="center">
  <strong>A CommonMark parser and HTML writer, with proofs that the events nest and the HTML is escaped</strong>
  <br />
  The Rust crate <a href="https://github.com/pulldown-cmark/pulldown-cmark"><code>pulldown-cmark</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/port-partial-yellow" alt="port: partial" />
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20pulldown--cmark%200.13.6-40%2C652%20cases-blue" alt="tested against pulldown-cmark 0.13.6: 40,652 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/pulldown-cmark/pulldown-cmark"><img src="https://img.shields.io/badge/port%20of-pulldown--cmark-dea584?logo=rust&amp;logoColor=white" alt="port of: pulldown-cmark" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **A partial port: CommonMark only.** **Proved:** every function ends and none panics or overflows, for every text; the
> events of `Parser::new` and `parse` are balanced, each end closing the tag opened last; each range of
> `into_offset_iter` and `parse` starts and ends at characters inside the text; `push_html` and `push_html_escaped`
> write exactly what their definitions say, and those escape the text so that a browser reads it back as the text, with
> no `<` or `>` in text and no `"` or `'` in an attribute; the rules for thematic breaks, ATX heading openings and code
> fence openings are their definitions. **Tested only:** that the events are CommonMark's (the 652 examples of the spec
> and 40,000 random texts, all as the crate gives them), what `to_html` writes beyond being `push_html` of balanced
> events, the other block and inline rules. **Slow:** a paragraph of many lines takes time that grows with
> the square of its lines (40,000 short lines, 80 kB, took 2.9 s), and so do many unclosed `<!--`, `<?` or `<![CDATA[`
> in a paragraph (10,000 of them took 0.26 s), so limit the length of a text from strangers; a fix is being made.
> **Missing:** every
> extension (tables, footnotes, strikethrough, task lists, smart punctuation, heading attributes, metadata blocks, math,
> definition lists, wiki links, superscript and subscript, GFM block quotes), `Options`, broken-link callbacks,
> `CowStr`, `TextMergeStream`, `push_html` to a `fmt::Write` or `io::Write`, and `Event`s for extensions. **Limits:**
> some loops stop after a fixed number of rounds that is proved to be enough only by the tests (named in
> [SOUNDNESS.md](SOUNDNESS.md)); a text whose `<` or `&` is raw HTML gets through `push_html`, as in the crate, and only
> `push_html_escaped` escapes it; links may point anywhere, `javascript:` too, so filter them in text from strangers.
> The [whole list](#what-is-missing) is below.

`pulldown-cmark` reads Markdown as CommonMark defines it, and gives a stream of events: a start and an end around each
paragraph, heading, list or emphasis, and text, code and breaks between them. `push_html` turns the events into HTML.
Here the contracts say that the events always nest, that every range points at characters of the text, and that the
HTML is exactly what a short definition says, with every `<`, `>` and `&` of the text escaped. These are proved for
every input. Every function ends, and none panics or overflows.

```rust
let text = "# Hello\n\nSome *emphasis* and a [link](https://example.com).\n";
let mut html = String::new();
pulldown_cmark::html::push_html(&mut html, events(text).as_slice());
print!("{}", html);             // <h1>Hello</h1>
                                // <p>Some <em>emphasis</em> and a <a href="https://example.com">link</a>.</p>
for (event, (start, end)) in Parser::new("* one\n* two\n").into_offset_iter() {
    println!("{}..{} {}", start, end, kind(&event));     // 0..11 start, 0..5 start, 2..5 text, 0..5 end, ...
}
print!("{}", pulldown_cmark::to_html("a < b & \"c\"\n"));   // <p>a &lt; b &amp; "c"</p>
```

`events` is the events of `parse`, with a contract of its own, and `kind` names an event, both in
[`example`](example/src/main.rt).

| Claim | Basis |
|:--|:--|
| Nothing panics or overflows, every call ends, and every `String` is made from UTF-8 | **Proved**, for every input |
| The events nest: each end closes the tag opened last, and every tag is closed | **Proved**, for every text |
| Each range lies in the text, from one character boundary to another | **Proved**, for every text |
| `push_html` writes its definition; text is escaped so that it reads back as itself, with no `<`, `>` in text or `"` in attributes | **Proved**, for all events |
| Thematic breaks, ATX heading openings and code fence openings follow their definitions | **Proved**, for every line |
| The events and the HTML are the crate's, and so CommonMark's | **Tested**, the spec's 652 examples and 40,000 random texts |
| The time grows with the length of the text | **Not for a paragraph of many lines, nor for many unclosed `<!--`, `<?` or `<![CDATA[`**, where it grows with the square; **measured** for the texts in [Benchmarks](#benchmarks) |

## Features

- **CommonMark 0.31.2**, the version the crate follows: block quotes, lists, indented and fenced code, HTML blocks,
  ATX and setext headings, thematic breaks, link reference definitions, paragraphs, emphasis and strong emphasis,
  code spans, links and images (inline, full, collapsed and shortcut references), autolinks, raw HTML, entities and
  numeric character references, backslash escapes, hard and soft breaks.
- **Events** as the crate's: `Start(Tag)`, `End(TagEnd)`, `Text`, `Code`, `Html`, `InlineHtml`, `SoftBreak`,
  `HardBreak`, `Rule`, with the tags of CommonMark.
- **Ranges**: each event with the bytes of the text that it came from, as `into_offset_iter` gives them.
- **HTML** as the crate writes it, byte for byte, with `push_html`, and `push_html_escaped` to escape raw HTML too.
- **Unicode** case folding for link labels, Unicode punctuation and whitespace for emphasis, and all 2,125 named
  entities of HTML 5.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [rustup](https://rustup.rs) and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so its compiler is built from source first. That takes four to six hours, needs 32 GiB of memory, and has to
be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository beside it: check every proof, and run the example
git clone https://github.com/jiayaoqijia/pulldown-cmark-rattle.git
cd pulldown-cmark-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt 20000)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt
```

The oracle reads the 652 examples of the spec from the crate's own test suite, which `cargo` downloads with it. The
first build took about twenty minutes on a shared machine with 32 cores, most of it for the proofs of Rattle's standard
library.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "pulldown_cmark_rattle")
local_path_override(module_name = "pulldown_cmark_rattle", path = "../pulldown-cmark-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@pulldown_cmark_rattle//pulldown_cmark",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on the
definitions in [`pulldown_cmark/specs`](pulldown_cmark/specs). This is the core:

```
-- One event, on the ends still to come, the innermost first: a start adds its end, an end has to be the first.
step pending (Start tag) = Some (end_of tag ∷ pending)
step [] (End _) = None
step (last ∷ pending) (End tag) = cond (eqb (code last) (code tag)) (Some pending) None
step pending (Text _) = Some pending                   -- and so for every event that opens and closes nothing

-- Each end closes the tag opened last and still pending, and every tag is closed.
Balanced events = run (Some []) events ≡ Some []

-- Every range is in the text, and starts and ends at characters.
Fits text (range ∷ rest) = IsRange text range.0 range.1 × Fits text rest

-- What a byte of text becomes: `&`, `<` and `>` become entities, and in an attribute `"` and `'` too.
piece_body c = cond (eqb c 38) amp (cond (eqb c 60) [ 38, 108, 116, 59 ] (cond (eqb c 62) [ 38, 103, 116, 59 ] [ c ]))

-- The HTML of the events, one at a time: what each writes, whether the output then ends a line, how deep in an
-- image's text the writer is, and that image's title.
go raw nl depth title (event ∷ rest) = let r = write raw nl depth title event in r.0 ++ go raw r.1 r.2 r.3 rest
html events = go true true 0 [] events

-- A thematic break: three or more of the same `*`, `-` or `_`, and between them only spaces and tabs.
thematic (c ∷ r) = (eqb c 42 || eqb c 45 || eqb c 95) && only c (c ∷ r) && leb 3 (count c (c ∷ r))
```

And these theorems about the escapes, in [`pulldown_cmark/proofs/Escapes.antt`](pulldown_cmark/proofs/Escapes.antt):

```
read_escape : (body : Bool) (s : List ℕ) → unescape 0 (escape (piece body) s) ≡ s
text_has_no_lt : (body : Bool) (s : List ℕ) → contains 60 (escape (piece body) s) ≡ false
attribute_has_no_quote : (s : List ℕ) → contains 34 (escape (piece false) s) ≡ false
href_has_no_quote : (s : List ℕ) → contains 34 (escape piece_href s) ≡ false
```

`unescape` is how a browser reads the entities that the escapes write. So no `<`, `&` or `"` of the input can come out
as markup: a browser reads it back as the byte it was.

```mermaid
flowchart LR
    src["<b>pulldown_cmark/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>pulldown_cmark/specs</b><br/>balanced events, ranges,<br/>HTML, block rules"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>pulldown_cmark/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Its contract |
|:--|:--|
| `Parser::new(text)` | Its events, as the iterator gives them one at a time, are `Balanced` |
| `Parser::into_offset_iter` | The same events, each with a range of the text that `Fits`: in the text, at character boundaries |
| `parse(text)` | `Balanced result.events`, `Fits text result.ranges`, and as many ranges as events |
| `to_html(text)` | The HTML of some balanced list of events, by the definition `html` |
| `html::push_html(out, events)` | `out.new ≡ out.old ++ html events` |
| `html::push_html_escaped(out, events)` | `out.new ≡ out.old ++ html_escaped events`, which escapes raw HTML as text |
| `html::escape_html(out, s, body)` | `s` escaped by `piece body`, appended to `out` |
| `html::escape_href(out, s)` | `s` escaped by `piece_href`, appended to `out` |
| `scan::thematic_break`, `atx_start`, `open_fence` | For the bytes of a line, `thematic`, `atx_open` and `fence_open` |
| every function | It ends, and doesn't panic or overflow. Each `String` is made from bytes that are proved to be UTF-8, or from `from_utf8` of bytes that may not be, which then gives an empty string: [SOUNDNESS.md](SOUNDNESS.md) says where |

### What is only tested

- That the events are CommonMark's. The block parser and the inline parser are proved to end, to stay in bounds and to
  give balanced events with fitting ranges, but which events they give is compared with the crate, on the spec's 652
  examples and 40,000 random texts.
- `to_html` is proved to be `push_html` of balanced events, but not of which ones.
- The rules of the spec other than thematic breaks, ATX openings and code fence openings: setext headings, list
  markers, HTML block starts, link reference definitions, emphasis, links and the rest.
- How long a parse takes. The benchmarks time some texts made to be slow, but a paragraph, or a quote, of many lines
  takes time that grows with the square of its lines: 0.3 s for 10,000 lines of one character, 2.9 s for 40,000, and
  many unclosed `<!--`, `<?` or `<![CDATA[` take time that grows with the square of their number.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`pulldown_cmark/src`](pulldown_cmark/src), and the definitions
  above.
- **That they are the crate's.** `html` follows the crate's `push_html`, and the tests compare the answers, but
  nothing proves that they agree.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones, in `pulldown_cmark`, not counting the generated tables of entities, Unicode
punctuation and case folding:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 3,450 | 390 | 510 |

The parser follows the crate's idea of two passes, blocks first and then the inlines of each, and writes its events
through a small `Emitter` whose invariant is that the events so far, with the tags still open, are balanced, and that
every range fits. Every event goes through it, so the parsers themselves only had to be proved to end and to stay in
bounds. The HTML writer is a fold over the events, and its definition is the same fold, so its proof is one invariant
per loop. The escapes are each a small lemma by induction on the text.

## Design

```mermaid
flowchart LR
    text["text"] --> blocks["<b>blocks</b><br/>the tree of blocks,<br/>link definitions"]
    blocks --> walk["<b>parse</b><br/>walks the tree"]
    walk --> inline["<b>inline</b><br/>emphasis, links,<br/>code, HTML"]
    inline --> em["<b>Emitter</b><br/>events and ranges"]
    walk --> em
    em --> it["<b>Parser</b>, <b>OffsetIter</b>"]
    it --> html["<b>push_html</b>"]
    classDef proved fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class em,it,html,walk proved
    class blocks,inline step
```

**Two passes.** As in the crate, the first pass finds the blocks of each line and the link reference definitions; the
second parses the inlines of each paragraph and heading once every definition is known.

**One door for events.** Every event goes through `Emitter`, which opens a tag, closes the last one open, or adds a
leaf, and keeps the range of each. A range is checked once, where it is added, and one that would not fit is replaced
by an empty range at 0, which the tests show never happens. So the parsers need no proof about nesting.

**Events, then an iterator.** `Parser::new` parses the whole text first and then gives its events one at a time,
where the crate parses each block as the iterator reaches it. The events are the same.

**Owned text.** Events hold `String`s where the crate holds `CowStr`s that borrow from the text.

**Bounded loops.** The loops that walk lists of delimiters or brackets, which the crate runs until nothing changes,
have a number of rounds fixed in advance, from the length of the text. The tests show that it is never reached.

## API

| Part | Available |
|:--|:--|
| Parsing | `Parser::new`, `Parser::into_offset_iter`, `OffsetIter`, `parse`, `to_html` |
| Events | `Event`, `Tag`, `TagEnd`, with the variants of CommonMark |
| HTML | `html::push_html`, `html::push_html_escaped`, `html::escape_html`, `html::escape_href` |

`Tag::Link` and `Tag::Image` hold the kind of link as a number, then its destination and title; `Tag::CodeBlock` holds
the info string, or none for indented code. Events hold `String`s, where the crate's hold `CowStr`s.

### What is missing

- Every extension, and so `Options`: tables, footnotes (both kinds), strikethrough, task lists, smart punctuation,
  heading attributes, YAML and TOML metadata blocks, math, definition lists, wiki links, superscript, subscript,
  GFM block quote kinds, and the events and tags they have.
- `Parser::new_with_broken_link_callback`, `Parser::reference_definitions`, `CowStr`, `InlineStr`, `TextMergeStream`,
  `Event::into_static`, and the writers to `fmt::Write` and `io::Write` (`write_html_fmt`, `write_html_io`).
- The `id` and `classes` of a heading, which only the heading attributes extension sets.

## Use it with an AI model

[`skills/pulldown-cmark-rattle`](skills/pulldown-cmark-rattle/SKILL.md) is a skill for Claude Code and other tools that
read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/pulldown-cmark-rattle
/plugin install pulldown-cmark-rattle@pulldown-cmark-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/pulldown-cmark-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Turn a README into HTML, and prove that the output has no `<script` that the text didn't have as raw HTML.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`pulldown_cmark/src`](pulldown_cmark/src) | The code, with its contracts |
| [`pulldown_cmark/specs`](pulldown_cmark/specs) | The definitions: balanced events, ranges, the HTML, three block rules |
| [`pulldown_cmark/proofs`](pulldown_cmark/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 40,652 cases, and compares each with what the Rust crate 0.13.6 gave, built with its
feature `html` and no extensions. They are the 652 examples of CommonMark 0.31.2, which the oracle reads from the
crate's own test suite, and 20,000 random texts from each of two alphabets of pieces, up to 60 pieces a text. The first
has `*`, `_` and `` ` `` in ones and twos, brackets, parentheses, `!`, `<`, `>`, `&`, entities, backslashes, `#`, list
markers, `>`, fences, thematic breaks, setext underlines, HTML tags and comments, autolinks, link definitions and
references, letters of two and three bytes, quotes, spaces, tabs, hard breaks and both line endings. The second adds
runs of three delimiters, link titles in `<>` and `''`, numeric and unknown entities, `&#0;`, NBSP and U+3000, `ẞ`
and `ss` for case folding, the starts of each kind of HTML block, email autolinks and Unicode punctuation.

Each case compares the HTML of `push_html`, every event with its contents, and every range, which also has to fit the
text. All 40,652 agree.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Seventeen planted bugs: the build refused all of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time, and the
build refused each of them with a goal that it could not prove, or a proof that fails over a value. The last one
breaks every call, and the build refuses it as it should:

- `Emitter::close` ends a tag with the end of a paragraph
- `Emitter::open` remembers the end of another tag
- `Emitter` lets a range end inside a character
- `parse` writes a thematic break as a start
- `Parser::new` keeps the text but takes the events of another
- `Parser`'s `next` gives an event but keeps its range
- the offset iterator gives a range the wrong way round
- `<` in text becomes `&gt;`
- the hexadecimal digits of an escaped link are lower case
- a thematic break after the first line has no line end before it
- `push_html_escaped` lets raw HTML through
- `to_html` escapes raw HTML
- two marks make a thematic break
- seven `#` open a heading
- the backtick rule of fences is applied to tilde fences instead
- a run of bytes counts the byte that ends it
- `at` reads one past the end of the bytes, always

One more was refused too, but only because a step of the code had a new name, so it isn't counted.

The parts that are only tested were checked against the [tests](#tests) instead: with a setext underline of `-`
allowed to have text after it, the build accepts the code, and 588 of the 40,652 cases fail.

</details>

## Benchmarks

The best of 15 runs, and the lower the better. `Rust` is `pulldown-cmark` 0.13.6 with its feature `html` and no
extensions, as here, compiled by rustc 1.97 with LTO. Rattle always assumes a processor with AVX2, and the last column
lets rustc assume it too. The document is 100 kB of every kind of block, with inlines in them. The other texts repeat a
piece to make a parser work hard: `*a _b ` for emphasis, `[a ` for brackets that never close, `[a](b ` for links that
never end, `` `a ``b `` for code spans, `<a <b ` for HTML that never closes, `> ` for block quotes nested ever deeper,
and `- ` for list items.

| Text | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| events of a 100 kB document | 3.00 ms | **1.53 ms** | 1.56 ms |
| HTML of a 100 kB document | 3.38 ms | **1.65 ms** | 1.68 ms |
| HTML of emphasis, 25 kB | 1.98 ms | **1.05 ms** | 1.06 ms |
| HTML of emphasis, 100 kB | 9.54 ms | 4.28 ms | **4.27 ms** |
| HTML of open brackets, 25 kB | 2.00 ms | **833 µs** | 860 µs |
| HTML of open brackets, 100 kB | 8.63 ms | **3.37 ms** | 3.46 ms |
| HTML of links, 25 kB | 2.41 ms | **1.24 ms** | 1.24 ms |
| HTML of links, 100 kB | 10.47 ms | **5.00 ms** | 5.01 ms |
| HTML of backticks, 25 kB | 647 µs | **450 µs** | 469 µs |
| HTML of backticks, 100 kB | 2.63 ms | **1.91 ms** | 1.99 ms |
| HTML of angles, 25 kB | 2.04 ms | **1.09 ms** | 1.10 ms |
| HTML of angles, 100 kB | 8.93 ms | **4.35 ms** | 4.44 ms |
| HTML of quotes, 25 kB | 1.79 ms | **1.50 ms** | 1.60 ms |
| HTML of quotes, 100 kB | 7.98 ms | **6.13 ms** | 6.45 ms |
| HTML of list items, 25 kB | **65 µs** | 70 µs | 89 µs |
| HTML of list items, 100 kB | **260 µs** | 279 µs | 353 µs |

This was a shared cloud machine with 32 cores, which others were using at the time, so small differences mean little.
Each text takes about four times as long at four times the size, here and in the crate, so neither has a case that
grows faster than the text among these. None of them has a paragraph of thousands of lines, which this crate takes
much longer for. This crate parses the whole text into events first, holds each text as a
`String` of its own, and checks every event and range as it is added; that costs it about twice the crate's time.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Are the events CommonMark's?

The tests say so for the 652 examples of the spec and 40,000 random texts, in which every event and every range is the
crate's. The proofs say that the events nest, that their ranges fit and that the HTML is their definition; which events
a text gives is tested, not proved.

### Is the HTML safe to put in a page?

Text, code and attributes are escaped, and that is proved. Raw HTML in the Markdown is passed through by `push_html`,
as CommonMark says and the crate does; use `push_html_escaped` to escape it too, which is also proved. Links can still
point anywhere, `javascript:` too, as in the crate.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `pulldown-cmark` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //pulldown_cmark:pulldown_cmark.dev` is faster than a build and
lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/pulldown-cmark-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

pulldown-cmark-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The parser, its events, their names and its HTML follow
[`pulldown-cmark`](https://github.com/pulldown-cmark/pulldown-cmark) by Raph Levien, Marcus Klaas de Vries and
others, which is under the [MIT](licenses/pulldown-cmark/LICENSE) license. [THIRD_PARTY.md](THIRD_PARTY.md)
says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
