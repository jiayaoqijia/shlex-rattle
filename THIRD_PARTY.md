# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `shlex`

Copyright (c) 2015 Nicholas Allegra (comex), under the [MIT](licenses/shlex/LICENSE-MIT) or
[Apache-2.0](licenses/shlex/LICENSE-APACHE) license, as you choose. Its source is at
[comex/rust-shlex](https://github.com/comex/rust-shlex).

| Files | Follow |
|:--|:--|
| `shlex/src/lib.rt`, `shlex/src/bytes.rt` | The interface of version 2.0.1, in its `src/lib.rs` and `src/bytes.rs`: the names, the signatures, what each function does and the text of the error. The shortest functions are as there |
| `shlex/src/quote.rt`, `shlex/specs/Quoting.antt` | Its method: which characters each style can write, and that a piece is as long as one style can write it |
| `shlex/specs/Examples.antt` | Most of these texts are from its tests |
| `tests/oracle/src/main.rs` | Its way of testing many short texts |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## percent-encoding-rattle and form_urlencoded-rattle

`shlex/src/scan.rt`, `shlex/proofs/Lanes.antt` and `shlex/proofs/Runs.antt` are mostly from
[percent-encoding-rattle](https://github.com/jiayaoqijia/percent-encoding-rattle) and its sister
[form_urlencoded-rattle](https://github.com/jiayaoqijia/form_urlencoded-rattle), by the same authors and under the same
license as this repository.

## The definitions

`shlex/specs/Splitting.antt` and `shlex/specs/Shell.antt` follow sections 2.2 and 2.3 of the
[Shell Command Language](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html) in POSIX.1-2024, by
the IEEE and The Open Group. Comments there quote two short phrases from it, with the lists of characters.

## The random numbers of the tests

`tests/oracle/src/main.rs` and `tests/shell_test/src/main.rs` have SplitMix64, by Sebastiano Vigna, which is in the
public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
