# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Splitting gives exactly the words of the definition**, for every text, and an error exactly for a text that ends
within quotes or after a backslash. The definition is in [`specs/Splitting.antt`](shlex/specs/Splitting.antt), and the
contracts are in [`src/lib.rt`](shlex/src/lib.rt) and [`src/bytes.rt`](shlex/src/bytes.rt).

**The iterator gives the same words**, one at a time. After each, `line_no` is one more than the number of newlines that
were read. `had_error` is set exactly if the text ended in error.

**Quoting gives exactly the text of [`specs/Quoting.antt`](shlex/specs/Quoting.antt)**, and an error exactly for a nul
byte that isn't allowed. The contract also says when a `Cow` borrows the word.

**Words come back.** Splitting what `try_join` wrote gives the same words, for every list of words.

**No special character stands unquoted** in a quoted word, and its quotes are closed.
[`specs/Shell.antt`](shlex/specs/Shell.antt) has the set of characters, and says what being unquoted means. These laws
and more are in [`specs/Laws.antt`](shlex/specs/Laws.antt).

**They never panic, and always end.** For `join` and `try_join`, both hold if they do for the iterator that the caller
gives.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- Three functions have `unsafe` blocks, four in all, which turn bytes into a `str` or a `String`. The build asks for a
  proof that they are valid UTF-8, and has it. No crate calls foreign code, sets `proved = False`, lists modules as
  `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does the time depend on the data? | Yes. Don't use it for secrets if someone can measure the time |
| Do real shells read the words like this? | bash and dash read 69,702 random quoted words back, and find the same 18,171 words in 9,303 random texts. The proofs are about the definitions, not about a shell |
| Does it behave as the Rust crate does? | 535,727 cases give the same results. The contracts say nothing of the crate |
| Is it safe for an interactive shell or a terminal? | **No**, and no quoting is. See the [README](README.md#before-you-give-the-text-to-a-shell) |
| Are `]` and `-` quoted? | No, as in the crate. The set of special characters leaves them out, and says so |
| Is a reserved word such as `if` quoted, or a word that starts with `-`? | No. Neither is a matter of special characters |
| What does the error say? | Its text has no contract. The tests compare it |
| Is `size_hint` right? | It is the default one, and has no contract |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** They are three files of about 140 lines in all, without comments. The
  [known texts](shlex/specs/Examples.antt), most of them from the tests of the Rust crate, are computed from them by the
  proof checker.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **Rattle's definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was a build from a clean clone. It took results of earlier builds from a cache where the files were the
  same, as Bazel does.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
