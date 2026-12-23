# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## In short

This is a partial port: CommonMark, with the extensions for tables, strikethrough, task lists and footnotes. Proved:
that nothing panics, overflows or fails to end; that the events are balanced; that every row of a table has as many
cells as the table has columns; that every range is in the text at character boundaries; that `push_html` and
`push_html_escaped` write their definitions, whose escapes a browser reads back as the text; and that three block
rules are their definitions. Tested only: that the events are CommonMark's and the crate's, with each option and
without, the other rules, and the time a parse takes.

## What is proved

**The events are balanced.** [`pulldown_cmark/specs/Lib.antt`](pulldown_cmark/specs/Lib.antt) defines `Balanced`: run
over the events with a list of the ends still to come, a start adds the end that closes it, an end has to be the first
of that list, every other event leaves it as it is, and at the end the list is empty. `parse` and `Parser::new` have
this contract, and `into_offset_iter` gives the same events, and so do `parse_ext` and `Parser::new_ext` with any
options. The proof is in `Emitter`, through which every event goes: its invariant is that the events so far leave
exactly the ends of its stack, the innermost first.

**The rows of a table are full.** `RowsFull` in the same file runs over the events with the columns of the open table
and the cells of its open row so far: a table starts with as many columns as it has alignments, a head or a row starts
with no cells, a cell adds one, and the end of a head or a row needs as many cells as there are columns. A table inside
a table fails the check too. `parse`, `parse_ext`, `Parser::new`, `Parser::new_ext` and `to_html_ext` have this
contract. `Emitter` keeps it: it leaves out a cell past the last column, and a table inside a table, and fills a row
that ends short with empty cells. The parser already gives every row as many cells as its head, as the crate does,
and the tests show that the emitter never has to leave one out. The theorem `rows_prefix`, in
[`pulldown_cmark/lemmas/Rows.antt`](pulldown_cmark/lemmas/Rows.antt), says that every first part of such a list
passes the check too, for a reader that takes the events one at a time.

**Every range fits.** `Fits text ranges` says that each range starts no later than it ends, and that both are
character boundaries of the text: at 0, at its length, or at a byte that does not continue a character. `parse` has
this contract, with as many ranges as events, and so do the ranges of `into_offset_iter`. `Emitter` checks each range
when it is added, and keeps an empty range at 0 in place of one that would not fit; it counts those, and the tests
show none.

**The HTML is its definition.** [`pulldown_cmark/specs/Writer.antt`](pulldown_cmark/specs/Writer.antt) defines `html` as
a fold over the events, which follows the crate's `push_html`: what each start and end writes, where line breaks go, how
an image's text becomes its `alt`, how text, code and attributes are escaped, the alignment of each cell, the checkbox
of a task list item, and the numbers of footnotes, which go by the order in which their names first appear. `push_html`
gives exactly it, `push_html_escaped` gives `html_escaped`, which also escapes raw HTML, and `to_html` gives `html` of a
balanced list of events.

**The escapes keep markup out.** [`pulldown_cmark/lemmas/Escapes.antt`](pulldown_cmark/lemmas/Escapes.antt) proves, for
every text:

- `read_escape`: a browser that reads the entities the escapes write (`&amp;`, `&lt;`, `&gt;`, `&quot;`, `&#39;`) reads
  the text again. So every `<`, `&` and `"` of the text comes out as that character, not as markup.
- `text_has_no_lt`, `text_has_no_gt`: escaped text and attributes have no `<` or `>`.
- `attribute_has_no_quote`, `attribute_has_no_apostrophe`: an escaped attribute has no `"` or `'`, so it can't end
  early.
- `href_has_no_quote`, `href_has_no_lt`, `href_has_no_gt`: nor has an escaped link destination.

**Three rules are their definitions.** [`pulldown_cmark/specs/Rules.antt`](pulldown_cmark/specs/Rules.antt) defines a
thematic break (spec 4.1), the opening of an ATX heading (4.2) and the opening fence of a code block (4.5), over the
bytes of a line after its indentation. `scan::thematic_break`, `scan::atx_start` and `scan::open_fence` give exactly
them for every line.

**All of it ends, and nothing panics or overflows**, for every input. The crate is total.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the events those of CommonMark, and of the crate? | The vector test compares every event, its contents and its range with the crate's, on 261,472 cases: the spec's 652 examples, the crate's 83 tests of the four extensions, and random texts, each with no option and with all four, random texts of tables, strikethrough, task lists and footnotes with each option alone, and of code spans over the lines of list items and footnotes, and two tables with short rows, one past the crate's limit of 2¹⁸ empty cells, where the crate leaves a short row and this port ends the table (a known difference) |
| Do the other rules follow the spec and GFM: setext headings, list markers, HTML blocks, link reference definitions, emphasis, links, code spans, entities, tables, strikethrough, task list markers, footnote definitions and references? | Tested as above |
| Which events `to_html` writes | It is proved to be `html` of balanced events; which ones is tested |
| Is every `String` of an event UTF-8? | The bytes of text, code, info strings, destinations and titles come from the text, entities and escapes, and are made into `String`s with `from_utf8`, which would give an empty string for bytes that are not UTF-8. The tests show the text in every case, so it is never taken there; it is not proved |
| Is a range ever replaced by an empty one? | Never in the tests, which count them. Not proved |
| Are the fixed numbers of rounds enough? | The walk of the block tree in `parse` (two rounds a block), `process_emphasis` (one round a delimiter and a byte), and the binary searches of the entity, punctuation, case folding, link definition and footnote definition tables stop after a number of rounds fixed in advance. The tests compare every result with the crate's, so they were enough there. A loop that stopped early would give other events, but still balanced ones with fitting ranges |
| Does a parse take time in proportion to the text? | [Measured](README.md#how-the-time-grows) on 48 kinds of texts made to be slow, and nothing is proved; n different footnotes take time that grows with n² in the HTML writer, and so do n emphases of two kinds closed in the wrong order |
| Can a program run out of memory? | Nothing. That ends the program, and the theorem allows it |

## What the proofs rest on

- **The definitions** in [`pulldown_cmark/specs`](pulldown_cmark/specs). They are the part to review: `Balanced`,
  `RowsFull`, `Fits`, `html` and the three rules.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
