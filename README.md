# treebind

treebind copies the integer constants of a Rust source file into a
repair-lang model. It is one errand-lang file, `treebind.lang`.

## Why

A law program proves facts about a model. The model needs the limits of the
source code. When a person copies these limits by hand, two errors are
possible:

- The source changes, and the model keeps the old number.
- The source has a second limit next to the first one, and the model does not
  have it. Each law stays green, but the model is not complete.

treebind finds each item whose name matches a regex and writes the numbers to
the model. The model has one law, `fixtureBinding`, which compares the limits
that the model uses with all the limits that treebind found. When the source
gets a new matching item, the subsequent splice makes the list longer and the
law goes red.

treebind does not run the laws. Run your repair-lang checker after the splice.

## Requirements

You need `langc`, the errand-lang compiler. The commands below use `langc` on
the `PATH`. There is no build step.

## Emit

```
langc run treebind.lang main SRC REGEX OUT
```

This command reads the Rust file `SRC` and writes the fragment to `OUT`. If
`OUT` exists, treebind replaces it.

Example:

```
langc run treebind.lang main examples/sealed_batch_excerpt.rs '^max_batch_' fragment.lang
```

`fragment.lang` then contains:

```
def maxBatchGas : Nat := 30000000
def maxBatchSize : Nat := 1000000
def sourceLimits : List Nat := cons 30000000 (cons 1000000 nil)
def treebindCount : Nat := 2
```

- Each matching item becomes one def. `max_batch_gas` and `MAX_BATCH_GAS` both
  become `maxBatchGas`.
- `sourceLimits` contains all the values, in the order of the source file.
- `treebindCount` is the number of items.

treebind reads three forms: `pub fn`, `pub const fn` and `pub const`. The body
must be one integer literal.

## Splice

```
langc run treebind.lang main SRC REGEX --splice MODEL
```

This command writes the same fragment into the model file `MODEL`. The model
must contain these two marker lines, one time each and in this order:

```
def treebindBegin : Nat := 0
def treebindEnd : Nat := 0
```

treebind replaces all the lines between the two markers. It does not change the
markers or the other lines. Do not write your own defs between the markers.

A second splice from the same source changes nothing.

## The binding block

Write this block one time by hand. This is the block of
`examples/envelope.lang` before its first splice:

```
def treebindBegin : Nat := 0
def treebindEnd : Nat := 0
def batchLimit : Nat := maxBatchSize
def gasLimit : Nat := maxBatchGas
def modeledLimits : List Nat := cons maxBatchGas (cons maxBatchSize nil)
law def fixtureBinding : Path (List Nat) modeledLimits sourceLimits := refl
```

- `batchLimit` and `gasLimit` are the names that the model uses. They have no
  numbers of their own.
- `modeledLimits` is the list of the limits that the model uses. Write it in
  the order of the source file.
- `fixtureBinding` says that this list and `sourceLimits` are equal.

If the source gets a third limit, for example `max_batch_txs`, `sourceLimits`
has three values and `modeledLimits` has two. The law is then false. Add the new
limit to the model and to `modeledLimits`, or use a smaller regex.

`examples/envelope.lang` is a full model after a splice from
`examples/sealed_batch_excerpt.rs`. To do the splice again:

```
langc run treebind.lang main examples/sealed_batch_excerpt.rs '^max_batch_' --splice examples/envelope.lang
```

## Regex subset

errand-lang has no regex at run time, so treebind has its own subset:

| Sign | Meaning |
| --- | --- |
| `^` `$` | start and end of the name |
| `.` | one character |
| `*` `+` `?` | zero or more, one or more, zero or one |
| `\|` | one of two alternatives |
| `( )` | group |
| `[a-z]` `[^a-z]` | character class and negated class |
| `\d` `\w` | digit and word character |
| `\` and a sign | the sign itself |

The regex matches the Rust name, not the def name. It can match any part of the
name, so use `^` and `$` to fix the ends. Matching is case-sensitive:
`^max_batch_` does not find `MAX_BATCH_GAS`.

treebind refuses all other syntax, for example `{n}`, `(?i)` and `(?:`.

## Refusals

treebind writes one line to stderr and changes no file when:

- A matching item has a body that is not one integer literal. Negative numbers,
  expressions and `return 5;` are in this group.
- No item matches the regex.
- Two items give the same def name.
- An item gives a def name that treebind uses: `sourceLimits`, `treebindCount`,
  `treebindBegin` or `treebindEnd`.
- A marker is missing, occurs more than one time, or is in the wrong order.
- The regex is not in the subset.
- A file is not readable, is not UTF-8, or is larger than 4 MiB.

Example:

```
treebind: item max_batch_size: the body is not a single integer literal
```

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | the file is written |
| 1 | refused: one line on stderr, no file changed |
| 2 | bad command line |

## Limits

- Hexadecimal, octal and binary literals become decimal numbers.
- treebind ignores the text in comments, strings and character literals.
- treebind does not find `pub(crate)` items, `pub unsafe fn`, `pub async fn`,
  `pub static`, or items that a macro makes. It does not refuse them, so
  `fixtureBinding` cannot show that one of them is missing.
- treebind does not evaluate `#[cfg]`. It reads an item even when the build
  leaves it out.
- Comments and array brackets nest to a depth of 8.
- treebind reads one source file for each run.

## Tests

```
langc run tests/run.lang main [REPO_ROOT]
```

The default `REPO_ROOT` is the current directory. The command prints one `FAIL`
line for each failed case, then `PASS` and the number of passed cases. The exit
code is 0 when no case fails.

One case tests a refusal through the command line entry. It prints one
`treebind: marker must occur one time` line on stderr. This is correct.

## Licence

Apache-2.0 (`LICENSE-APACHE`) or MIT (`LICENSE-MIT`), at your option:
`MIT OR Apache-2.0`.
