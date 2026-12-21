---
name: shlex-rattle
description: "Use shlex-rattle, proved splitting and quoting of shell words for Rattle. Use when Rattle code (.rt files) builds a command line for sh, bash or ssh, quotes arguments or file names for a shell, or splits a command line or a variable such as CFLAGS into words, when porting Rust code that uses the `shlex` crate, or when a proof has to say what words such a text has."
license: GPL-3.0-only
---

# shlex-rattle

Splits a text into words as a POSIX shell does, and quotes words so that a shell reads them back. Its contracts are
proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `shlex-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/shlex-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "shlex_rattle")
   local_path_override(module_name = "shlex_rattle", path = "../shlex-rattle")
   ```

3. Add `"@shlex_rattle//shlex"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Before you quote for a shell

- **Start the program without a shell if you can.** Then nothing has to be quoted.
- **Never send quoted text to an interactive shell or a terminal** if others choose the words. Control characters act
  there before quotes do, and this library doesn't refuse them. Scripts and `sh -c` don't have this problem.
- **Write the command's name yourself, and quote only the arguments.** `try_quote("if")` is `if`, and as the first word
  a shell takes that for a reserved word. The same goes for names of aliases.
- **Put `--` before names that others choose**, if the program knows it. A quoted `-rf` is still an option.
- **Handle the error.** It means that a word has a nul byte, which no argument can have. Don't use `allow_nul(true)` to
  make it go away.
- **Quote a word once for each shell that reads it.** With `ssh`, the remote shell reads the command again.
- **It is for POSIX shells**, and not for Windows, fish or PowerShell.

## Call it

```rattle
use shlex::{QuoteError, Quoter, Shlex};

shlex::split("cc -O2 'my file.c' # a comment")      // Some, with "cc", "-O2" and "my file.c"
shlex::split("echo 'no end")                        // None
shlex::try_quote("it's here")                       // Ok, with "it's here" in double quotes
shlex::try_join(["echo", "a b", ""])                // Ok, with echo 'a b' ''

let mut words = Shlex::new(text);
while let Some(word) = words.next() { /* words.line_no counts the newlines read, also the one after the word */ }
if words.had_error { /* the text ended within quotes or after a backslash */ }
```

- **`split` knows only quotes, backslashes, blanks and comments.** `|`, `;`, `>`, `$HOME`, `*` and `~` are characters
  like any other. So it can't tell whether a command line is harmless.
- **A `#` starts a comment** where a word could start. `split("a #b")` is only `a`.
- **`shlex::bytes` has the same for `&[u8]`**, for file names that aren't UTF-8.
- **A `Cow` borrows if the word needs no quotes.** Rattle has `CowStr<'_>` and `CowSlice<'_, u8>` for the Rust types
  `Cow<str>` and `Cow<[u8]>`.
- **`Shlex::from_bytes` isn't `unsafe`** as in Rust. The build asks for a proof that the text is valid UTF-8.

## Prove with it

`Rattle.shlex.specs` has the definitions, on lists of bytes:

| Word | Meaning |
|:--|:--|
| `split text` | `some` words, or `none` if the text is in error |
| `quoted word`, `joined words` | What `try_quote` and `try_join` write |
| `IsQuoted allow_nul word result` | For `Ok`, the contents are `quoted word`. For `Err`, there is a nul byte that isn't allowed |
| `view it` | The `rest`, `line_no` and `had_error` of a `bytes::Shlex`. A `Shlex` is that record itself |
| `start text` | The same for a new one |

What the calls say:

| After | The fact is |
|:--|:--|
| `split(text)` | `known.split.ensures.value : result ≡ split text.now` |
| `try_quote(word)` | `known.try_quote.ensures.value : IsQuoted false word.now result` |
| `Shlex::new(text)` | `known.new.ensures.value : result ≡ start text.now` |

If the result is bound with `let quoted = ..?`, the step has that name too, such as `known.try_quote-quoted`.

`Rattle.shlex.specs.Laws` has the laws that callers need:

| Law | Says |
|:--|:--|
| `round_trip words` | `split (joined words) ≡ some words` |
| `word_comes_back word` | `split (quoted word) ≡ some [ word ]` |
| `quoted_is_safe word tail` | No special character is exposed in a quoted word, and the text after it is read as if it came first |
| `joined_is_safe words tail` | In joined words, only spaces are |
| `iterator_gives text words last` | What a new iterator has given at its end, with `had_error` and `line_no` |

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) proves that a command that it puts together has four words.
It shows that the text is `joined` of these words, and then uses `round_trip`.

These laws are about this library's `split`, and not about a real shell. Tests with bash and dash support that step.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
