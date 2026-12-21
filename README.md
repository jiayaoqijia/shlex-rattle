<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">shlex-rattle</h1>

<p align="center">
  <strong>Shell words, split and quoted, with proofs</strong>
  <br />
  The Rust crate <a href="https://github.com/comex/rust-shlex"><code>shlex</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-4%20calls%2C%20proved-brightgreen" alt="unsafe: 4 calls, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20shlex%202.0.1-535%2C727%20cases-blue" alt="tested against shlex 2.0.1: 535,727 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/comex/rust-shlex"><img src="https://img.shields.io/badge/port%20of-shlex-dea584?logo=rust&amp;logoColor=white" alt="port of: shlex" /></a>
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
  <a href="#before-you-give-the-text-to-a-shell">Limits of quoting</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.
>
> The proofs are about the words that this library itself reads back, and about which characters stand unquoted. That
> real shells agree is tested, not proved. **No quoting is safe for an interactive shell or a terminal**: see
> [the limits of quoting](#before-you-give-the-text-to-a-shell).

A shell cuts a command line into words. This library does the same with a text: `cc 'my file.c'` is two words. It also
goes the other way, and quotes words so that a shell reads each of them back. If the quoting has a gap, a file name such
as `x; echo oops` becomes a command. The Rust crate once had such a gap. Before version 1.2.1 it left `{` and the byte
0xA0 unquoted, so that one word could become several
([RUSTSEC-2024-0006](https://rustsec.org/advisories/RUSTSEC-2024-0006.html)). Here it is proved, for all words, that no
special character stands unquoted, and that splitting gives the same words back.

```rust
let words = shlex::split("cc -O2 'my file.c' -DNAME=\"a b\" # the rest is a comment");
// Some(["cc", "-O2", "my file.c", "-DNAME=a b"])

shlex::split("echo 'no end")                              // None
shlex::try_join(["echo", "it's", "$HOME", ""])            // Ok, with echo "it's" '$HOME' ''
shlex::try_quote("a\0b")                                  // Err: cannot shell-quote string containing nul byte
```

| Claim | Basis |
|:--|:--|
| `split` gives exactly the words that the definition says, and `None` exactly for a text that ends within quotes or after a backslash | **Proved** |
| `split` gives back any words that `try_join` wrote | **Proved** |
| No character that is special to a shell stands unquoted in what `try_quote` writes | **Proved**, for the set of characters [below](#which-characters-are-special) |
| dash and bash read the quoted words back | **Tested**, with 69,702 random words |
| It gives the same results as the Rust crate, in 535,727 cases | **Tested** |
| It is 1.3 to 12 times as fast as the Rust crate, 69 times for a long word that needs no quotes, and about the same for three short words | **Measured**, on one machine |

**Who uses the crate.** `cc`, which compiles C code for Rust packages, splits the compiler flags of variables such as
`CFLAGS` with it if it is told that they are quoted. `bindgen` splits the arguments for clang with it. Firefox has
version 2.0.1 in its source for these two, and Android has version 1.3.0 for programs that run during its build. All of
these split a text. Quoting is where a mistake is dangerous.

**Related work.** A search of GitHub found no other port of `shlex` to Rattle.
[vibed-and-tested/rust-on-rattle](https://github.com/vibed-and-tested/rust-on-rattle/tree/8ad378bc96b941671083a5199745f0a90546e1f8)
tries to compile Rust crates unchanged, and lists `shlex` 1.3.0 among those that Rattle doesn't compile.

## Features

- **Proved from a definition** that follows section 2.2 of the
  [POSIX Shell Command Language](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html), one byte at
  a time, for texts of every length.
- **Proved laws for callers**: words come back, and nothing special is left unquoted.
- **The iterator is proved too**, with the line number and the error flag after each word.
- **Borrowing is proved**: `try_quote` borrows the word if it needs no quotes.
- **SIMD code** that looks for the next byte with a meaning, 16 at a time.
- **The functions of version 2.0.1**, for `str` and for bytes, except for [one](#what-is-missing).

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/shlex-rattle.git
cd shlex-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/shlex.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/shlex.txt

# Let sh, bash and dash read what this library quotes
tests/shell_test/run.sh bazel-bin/tests/shell_test/shell_test
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "shlex_rattle")
local_path_override(module_name = "shlex_rattle", path = "../shlex-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@shlex_rattle//shlex",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition of
splitting that the contracts rest on, from [`shlex/specs/Splitting.antt`](shlex/specs/Splitting.antt). `read` in that
file takes one byte after the other, and a state says what the bytes before have led to. A word goes on until a blank:

```
unquoted word c =
    cond (eqb c 39) (single word) (           -- '
      cond (eqb c 34) (double word) (         -- "
        cond (eqb c 92) (escaped word)        -- \
          (plain (word ++ [ c ]))))

in_double c = cond (eqb c 10) [] (cond (eqb c 36 || eqb c 96 || eqb c 34 || eqb c 92) [ c ] [ 92, c ])

next between c = cond (is_blank c) between (cond (eqb c 35) comment (unquoted [] c))        -- 35 is #
next comment c = cond (eqb c 10) between comment
next (plain word) c = cond (is_blank c) between (unquoted word c)
next (escaped word) c = plain (cond (eqb c 10) word (word ++ [ c ]))
next (single word) c = cond (eqb c 39) (plain word) (single (word ++ [ c ]))
next (double word) c = cond (eqb c 34) (plain word) (cond (eqb c 92) (double_escaped word) (double (word ++ [ c ])))
next (double_escaped word) c = double (word ++ in_double c)
```

A text is in error if it ends in `escaped`, `single`, `double` or `double_escaped`.

```mermaid
flowchart LR
    src["<b>shlex/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>shlex/specs</b><br/>what the words of a text are"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>shlex/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `split` | The words of the definition, or `None` exactly if the text is in error |
| `Shlex` | Each `next` gives the next word of the definition. After it, `line_no` counts the newlines that were read, and `had_error` is set exactly if the text ended in error. After the last `None`, all newlines are counted |
| `try_quote`, `Quoter::quote` | Exactly the text of [`Quoting.antt`](shlex/specs/Quoting.antt). It is borrowed exactly if all characters can stay as they are, or if the word is empty. There is an error exactly if the word has a nul byte that isn't allowed |
| `try_join`, `Quoter::join` | The quoted words with a space between them. There is an error exactly if the iterator comes to a word with a nul byte that isn't allowed |

They are there for `str` and, in the module `bytes`, for any bytes. The results for `str` are proved to be valid UTF-8.
Nothing panics, and every call ends. For `join`, both hold if they do for the iterator that you give it.

[`shlex/specs/Laws.antt`](shlex/specs/Laws.antt) has what follows for callers:

| Law | Says |
|:--|:--|
| `round_trip` | `split (joined words) ≡ some words`, for every list of words |
| `word_comes_back` | The same for one word and `quoted` |
| `quoted_is_safe` | In a quoted word, no special character is exposed, and the quotes are closed: what comes after the word is read as if it came first |
| `joined_is_safe` | In joined words, only spaces are |
| `iterator_gives` | What the iterator has given at its end, with `had_error` and `line_no` |

[`example`](example) uses `round_trip`. It writes the command `ls -l -- NAME`, and proves that four words are read from
it, of which the last one is the name.

### Which characters are special

`quoted_is_safe` is only as good as its set of characters, and its idea of what a shell sees. Both are in
[`Shell.antt`](shlex/specs/Shell.antt), and don't mention how this library quotes:

- all that POSIX says must be quoted: `|`, `&`, `;`, `<`, `>`, `(`, `)`, `$`, backtick, `\`, `"`, `'`, space, tab and
  newline
- all that it says might need quotes, except for two: `*`, `?`, `[`, `^`, `!`, `#`, `~`, `=`, `%`, `{`, `,` and `}`
- every control character, among them nul, and every byte that isn't ASCII

Between single quotes nothing is exposed. Between double quotes, `$`, backtick, `!` and `^` are, unless a backslash
comes before.

The two are `]` and `-`. The Rust crate leaves them as they are, and so does this library. They mean something in a
pattern after a `[`, which is always quoted. The 2024 edition of POSIX lists them, and the one before didn't.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones of the public functions in [`shlex/src`](shlex/src), and the three files
  named above. The proof checker also computes [52 known texts](shlex/specs/Examples.antt) from them, most of which are
  from the tests of the Rust crate.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about any real shell, about how long a call takes, or about what can be learnt from its timing. A
program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## Before you give the text to a shell

The first three are from the crate's own
[warning](https://docs.rs/shlex/2.0.1/shlex/quoting_warning/index.html), which has more. The last two aren't in it.

- **An interactive shell or a terminal can't be made safe by quoting.** If you write to the input of `sh -i`, or to a
  terminal in its usual mode, control characters act before the shell looks at quotes. The crate's warning shows a word
  with the byte 1 that runs a command in this way. This library quotes such a word like any other, and gives no error.
  Scripts and `sh -c` don't have this problem.
- **Nul bytes** can't be in an argument. `try_quote` and `try_join` give an error for them. `allow_nul(true)` lets them
  pass, and shells then drop them or end the word there.
- **A command can be too long** for the shell or the system.
- **Quoting only keeps characters from having a meaning.** `try_quote("if")` is `if`, and the same goes for `then`,
  `time` and the name of an alias. So as the first word of a command, a shell takes those for what they are there. Give
  the name of the command yourself, and quote its arguments.
- **A word that starts with `-` stays an option.** Programs see `-rf` however it is quoted. Write `--` before names, as
  the example does.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 502 | 541 | 2,291 |

That is between four and five lines of proof for each line of code. A quarter of the specification is known texts. Most
proofs are about loops that take runs of bytes, while the definition takes one byte at a time, and about quoted pieces
of different styles that become one word again. The tables are no work, since the proof checker tries all 256 bytes.

## Design

**Splitting.** Few bytes mean something in a word, so everything up to the next one is copied as a whole:

```mermaid
flowchart LR
    in["text"] --> skip["skip blanks<br/>and comments"]
    skip --> run["<b>copy the run</b><br/>up to a blank, a quote<br/>or a backslash"]
    run -- "single or double quote" --> quotes["<b>copy</b> up to<br/>the closing one"]
    run -- "backslash" --> one["copy the<br/>byte after it"]
    quotes --> run
    one --> run
    run -- "blank or end" --> word["a word"]
    quotes -- "no closing one" --> none["had_error"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class run,quotes,one step
    class word done
    class none bad
```

To find the end of a run, two tables are looked up for 16 bytes with one instruction each. That
code is mostly from [percent-encoding-rattle](https://github.com/jiayaoqijia/percent-encoding-rattle), with other tables.

**Quoting.** This is the crate's method. A word is cut into pieces, each as long as one style can write it: as it is,
between single quotes, or between double quotes. A table has the styles for each byte as three bits, and `&` keeps those
that all bytes of a piece have. So `it's $5` becomes `"it's "'$5'`. Two rules are about interactive shells: `!` and `^`
never stand between double quotes, and a `^` always comes right after a single quote, because of a bug in Bash.

## API

| Part | Available |
|:--|:--|
| Splitting | `split`, `Shlex` with `new`, `Iterator`, `line_no` and `had_error` |
| Quoting | `try_quote`, `try_join`, `QuoteError` |
| `Quoter` | `new`, `allow_nul`, `quote`, `join`, `Clone`, `Debug`, `Default`, and `From` between the two kinds |
| `bytes` | The same for `&[u8]` |
| `Shlex::from_bytes` | Makes a `Shlex` for `str` from one for bytes |

In Rattle the two `Cow` types are written `CowStr<'_>` and `CowSlice<'_, u8>`, from `std::borrow`.

### What is missing

- `Shlex::as_bytes_mut`. In the Rust crate it is `unsafe`.
- A `no_std` build, and `#[non_exhaustive]` on `QuoteError`.

Version 2 of the crate has no `quote` and `join`, which let nul bytes pass, so there is nothing to port.
`Shlex::from_bytes` is `unsafe` in the Rust crate, since the bytes have to be valid UTF-8. Here it isn't, because the
build asks for a proof of that.

### Where splitting differs from a shell

A shell does much more with a command line. For `split`, `|`, `;`, `>`, `$HOME`, `*` and `~` are characters like any
other, and there are no here-documents, aliases or reserved words. Two more differences are easy to miss, and both
are as in the Rust crate:

- **A backslash and a newline between words.** Shells drop the two before they look for words. Here they start one, so
  `a \`, a newline and ` b` is three words, of which the second is empty. The crate has
  [an open issue](https://github.com/comex/rust-shlex/issues/34) about this. Within a word there is no difference.
- **`$'..'`**, which is new in the 2024 edition of POSIX, isn't known. It gives a `$` and what is between the quotes.

## Use it with an AI model

[`skills/shlex-rattle`](skills/shlex-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/shlex-rattle
/plugin install shlex-rattle@shlex-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/shlex-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write the command that copies a file to a server with ssh, and prove that the remote shell reads the file's name as
> one word.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`shlex/src`](shlex/src) | The code, with its contracts |
| [`shlex/specs`](shlex/specs) | The definitions, known texts, and laws for callers |
| [`shlex/proofs`](shlex/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`tests/shell_test`](tests/shell_test) | A test with real shells |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

**Against the Rust crate.** The proved program replays 535,727 cases, and compares each with what version 2.0.1 gave:
every word, `line_no` and `had_error` after every step and after the second `None`, the result of `split`, every quoted
text with and without `allow_nul`, whether it is borrowed, and the text of the error. Among the cases are:

- every text of one byte and of two bytes, split and quoted
- every text of three to five characters from space, newline, `'`, `"`, `\`, `#`, `$` and `a`, split
- every word of three and four characters from 13 that are quoted in different ways, quoted
- each byte with a meaning at every place of texts with 15 to 50 bytes, since the code looks at 16 at a time
- 40,000 random texts of several mixes, as bytes and as UTF-8, and 40,000 random lists of words

**With real shells.** [`run.sh`](tests/shell_test/run.sh) lets `sh`, `bash` and `dash` run `printf '%s\0'` with 69,702
random words that this library quoted, in 20,000 commands, and compares what they print. The other way round, it checks
that the shells find the 18,171 words that `split` finds in 9,303 random texts with quotes, backslashes, blanks and
comments. These have no newlines, because of the difference above. Both ran with bash 5.2.21 and dash 0.5.12, in two
locales. On that machine `sh` is dash.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Twenty-six planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a tab ends no word if it comes before one
- a comment ends at the next `#`, and not at a newline
- after a backslash, the backslash stays in place of the character
- the closing single quote is read twice
- an open single quote is no error
- between double quotes, a backslash stays before a backtick
- between double quotes, a backslash before a letter becomes a slash
- one newline too many is counted
- `had_error` isn't set
- an iterator at its end doesn't pass the comment there
- `split` gives no words, instead of `None`, for a text in error
- the vectors take a tab for part of a word
- the table of styles lets `{` stand without quotes
- the vectors let `{` stand without quotes
- the vectors let the bytes from 0xA0 to 0xAF stand without quotes
- a piece between double quotes may start with `^`
- a piece goes on while any of its bytes can be written
- between double quotes, a backtick gets no backslash
- single quotes stay open
- the empty word is quoted as nothing
- nul bytes give an error only if they are allowed
- the same in `join`
- a new `Quoter` allows nul bytes
- a tab stands between joined words
- a joined text starts with a space
- a word of nine bytes or more is copied, though it needs no quotes

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

A typo in the text of the error passes the build, because that text has no contract. The test finds it.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `shlex` 2.0.1, compiled by rustc 1.97 with LTO. Rattle always assumes a
processor with AVX2, and the last column lets rustc assume it too.

| Call | Input | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `split` | three short words | **151 ns** | 163 ns | 158 ns |
| | a compiler's command, 23 words | **858 ns** | 2.37 µs | 2.30 µs |
| | six words, most of them in quotes | **303 ns** | 557 ns | 550 ns |
| | one word of 4 KiB | **1.01 µs** | 11.9 µs | 11.9 µs |
| | 4 KiB in quotes | **710 ns** | 5.43 µs | 5.43 µs |
| `try_quote` | 9 bytes that need no quotes | **14.5 ns** | 47.8 ns | 47.3 ns |
| | 44 bytes that need none | **22.6 ns** | 196 ns | 197 ns |
| | 11 bytes with a space | **46.9 ns** | 84.9 ns | 83.9 ns |
| | 44 bytes with spaces | **76.2 ns** | 213 ns | 215 ns |
| | 12 bytes with both quotes | **93.8 ns** | 123 ns | 125 ns |
| | 4 KiB that need none | **294 ns** | 20.4 µs | 20.5 µs |
| | 4 KiB with spaces | **3.04 µs** | 19.9 µs | 20.2 µs |
| `try_join` | a compiler's command, 23 words | **591 ns** | 1.68 µs | 1.67 µs |
| | four words, one in quotes | **199 ns** | 302 ns | 317 ns |

These are the best of 45 runs on a cloud machine (Intel Xeon at 2.2 GHz) that others used at the same time, so small
differences mean little. For three short words the two crates are about even, since most of the time goes into
allocating. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is it safe to pass the text to `sh -c`?

For the arguments of a command that you name yourself, that is what quoting is for. [Read this
first](#before-you-give-the-text-to-a-shell). If you can start the program without a shell, do that instead.

### Does it work for Windows, fish or PowerShell?

No. Those have other rules. It is for POSIX shells.

### Why does it quote so much?

The Rust crate quotes everything that some shell might take for special, such as `,` and `%`, and all bytes that aren't
ASCII. This port writes the same text.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `shlex` there.

### Why are there `unsafe` calls?

A `str` has to be valid UTF-8, and checking the text again would take time. `from_utf8_unchecked` doesn't check it, and
the build asks for a proof instead. The proofs say that words and quoted texts are valid if the input is: every cut is
made beside an ASCII character.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //shlex:shlex.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/shlex-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

shlex-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface, the way of quoting and many of the known texts follow [`shlex`](https://github.com/comex/rust-shlex) by
comex and its other authors, which is under the MIT or Apache-2.0 license, as you choose. Its authors have no part in
this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
