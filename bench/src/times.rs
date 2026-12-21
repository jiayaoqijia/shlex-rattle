// Copyright 2026 The shlex-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times splitting and quoting. This file also compiles against the Rust crate `shlex`, with which it compares: see
// README.md.

use std::hint::black_box;
use std::time::Instant;

// `best` is the time of all rounds together.
fn report(name: &str, text: &str, best: u64, rounds: usize) {
    let tenths = best * 10 / rounds as u64;
    println!("{:<10} {:<26} {:>8}.{} ns", name, text, tenths / 10, tenths % 10);
}

const RUNS: usize = 15;

fn split(name: &str, text: &str, rounds: usize) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(shlex::split(black_box(text)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("split", name, best, rounds);
}

fn quote(name: &str, word: &str, rounds: usize) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(shlex::try_quote(black_box(word)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("try_quote", name, best, rounds);
}

fn join(name: &str, words: &[&str], rounds: usize) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(shlex::try_join(black_box(words).iter().copied()));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("try_join", name, best, rounds);
}

const COMPILE: &str = "cc -O2 -ffunction-sections -fdata-sections -fPIC -gdwarf-4 -fno-omit-frame-pointer -m64 \
-I /usr/src/project/include -I /usr/src/project/build/generated -Wall -Wextra -DNDEBUG -DVERSION=1.2.3 \
-o /usr/src/project/build/objects/module.o -c /usr/src/project/source/module.c";

pub fn all() {
    split("3 short words", "ls -l notes.txt", 100000);
    split("a compiler's command", COMPILE, 20000);
    split("words in quotes", "echo 'it is quoted' \"and $this too\" plain\\ text 'a longer text between quotes'", 50000);
    let long = "0123456789abcdef".repeat(256);
    split("one word of 4 KiB", &long, 10000);
    split("4 KiB in quotes", &format!("'{}'", long.replace("7", " ")), 10000);

    quote("9 bytes, bare", "notes.txt", 200000);
    quote("44 bytes, bare", "/usr/src/project/build/objects/module.file.o", 200000);
    quote("11 bytes, a space", "hello world", 100000);
    quote("44 bytes, spaces", "The quick brown fox jumps over the lazy dog.", 100000);
    quote("12 bytes, both quotes", "it's `here`!", 100000);
    quote("4 KiB, bare", &long, 10000);
    quote("4 KiB, spaces", &long.replace("7", " "), 2000);

    let words: Vec<&str> = COMPILE.split(' ').collect();
    join("a compiler's command", &words, 20000);
    join("4 words, 2 in quotes", &["git", "commit", "-m", "a message with it's quotes"], 100000);
}
