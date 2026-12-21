// Copyright 2026 The shlex-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes what run.sh needs, to standard output:
//
// - `shell_test quoted`: a script that prints random words, which are written with `try_join` and `try_quote`
// - `shell_test quoted-words`: those words, each followed by a nul byte
// - `shell_test raw`: a script that prints the words of random texts with quotes, backslashes, blanks and comments
// - `shell_test raw-words`: the words of those texts, as `split` gives them
//
// Each line of a script is `printf '%s\\0'` with arguments, so a shell that reads it only prints. Except for `printf`,
// the letters in it are x, y and z, so nothing in it names a command if a character should turn out to be unquoted.

use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn word(&mut self) -> Vec<u8> {
        let mix = self.below(3);
        let len = self.below(12);
        let mut word = Vec::new();
        for _ in 0..len {
            let c = if mix == 0 {
                // Any byte but nul, and x for a letter or a digit
                let c = (self.below(255) + 1) as u8;
                if c.is_ascii_alphanumeric() { b'x' } else { c }
            } else {
                let from: &[u8] = b" \t\n'\"\\#$`!^{}[]*?~=%&|;<>(),-+./:@_xyz\r\x7f";
                from[self.below(from.len())]
            };
            word.push(c);
        }
        word
    }
}

const START: &[u8] = b"printf '%s\\0' ";

fn quoted(random: &mut Random, script: &mut Vec<u8>, all: &mut Vec<u8>) {
    let mut words: Vec<Vec<u8>> = Vec::new();
    for _ in 0..random.below(6) + 1 {
        words.push(random.word());
    }
    script.extend_from_slice(START);
    if words.len() == 1 {
        script.extend_from_slice(&shlex::bytes::try_quote(&words[0]).unwrap());
    } else {
        script.extend_from_slice(&shlex::bytes::try_join(words.iter().map(|word| word.as_slice())).unwrap());
    }
    script.push(b'\n');
    for word in &words {
        all.extend_from_slice(word);
        all.push(0);
    }
}

// A line that is in error is left out, since the shell would go on reading in the next one. Newlines are left out, since
// one that isn't quoted ends a command.
fn raw(random: &mut Random, script: &mut Vec<u8>, all: &mut Vec<u8>) {
    let from: &[u8] = b"   \t'''\"\"\"\\\\\\##xyz.-+/";
    let mut text: Vec<u8> = Vec::new();
    for _ in 0..random.below(24) {
        text.push(from[random.below(from.len())]);
    }
    if let Some(words) = shlex::bytes::split(&text) {
        script.extend_from_slice(START);
        script.extend_from_slice(b"x ");
        script.extend_from_slice(&text);
        script.push(b'\n');
        all.extend_from_slice(b"x\0");
        for word in &words {
            all.extend_from_slice(word);
            all.push(0);
        }
    }
}

fn main() {
    let what = std::env::args().nth(1).unwrap_or_default();
    let mut random = Random { state: 20261221 };
    let mut script: Vec<u8> = Vec::new();
    let mut words: Vec<u8> = Vec::new();
    let is_raw = what == "raw" || what == "raw-words";
    for _ in 0..20000 {
        if is_raw {
            raw(&mut random, &mut script, &mut words);
        } else {
            quoted(&mut random, &mut script, &mut words);
        }
    }
    let out = if what == "quoted" || what == "raw" { &script } else { &words };
    std::io::stdout().write_all(out).unwrap();
}
