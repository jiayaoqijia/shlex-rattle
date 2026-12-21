// Copyright 2026 The shlex-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `shlex` 2.0.1. ../vector_test/src says how to
//! read them.

#[path = "../../vector_test/src/answers.rs"]
mod answers;

use std::io::Write;

/// The bytes that mean something to one of the functions, or are next to one that does in a table
const NASTY: &[u8] = b" \t\n'\"\\#$`!^{}[]*?~=%&|;<>(),-+./:@_aZ09\x00\x01\r\x1f\x7f\x80\xa0\xff";
/// What splitting depends on, and two bytes that it doesn't
const SPLITTING: &[u8] = b" \n'\"\\#$a";
/// What quoting depends on, with a byte of each set of styles
const QUOTING: &[u8] = b"a '\"\\^$!`{\n\0\xff";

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

    fn pick(&mut self, from: &[u8]) -> u8 {
        from[self.below(from.len())]
    }

    /// Bytes of one of several mixes
    fn bytes(&mut self, len: usize) -> Vec<u8> {
        let mix = self.below(5);
        (0..len)
            .map(|_| match mix {
                0 => self.next() as u8,
                1 => self.pick(NASTY),
                2 => self.pick(SPLITTING),
                3 => self.pick(QUOTING),
                _ => {
                    if self.below(12) == 0 {
                        self.pick(NASTY)
                    } else {
                        b'a' + self.below(26) as u8
                    }
                }
            })
            .collect()
    }

    fn text(&mut self, len: usize) -> String {
        const OTHERS: &[char] = &['é', 'ß', '\u{a0}', '\u{85}', '‘', '你', '\u{feff}', '🦀', '\u{10ffff}'];
        let bytes = self.bytes(len);
        let some = self.below(2) == 0;
        bytes
            .into_iter()
            .map(|b| if b >= 128 || (some && self.below(8) == 0) { OTHERS[self.below(OTHERS.len())] } else { b as char })
            .collect()
    }
}

struct Cases {
    out: std::io::BufWriter<std::fs::File>,
    count: usize,
}

impl Cases {
    fn case(&mut self, kind: u8, input: &[u8]) {
        let output = answers::answer(kind, input);
        writeln!(self.out, "{} {} {}", kind as char, input.len(), output.len()).unwrap();
        self.out.write_all(input).unwrap();
        self.out.write_all(&output).unwrap();
        self.out.write_all(b"\n").unwrap();
        self.count += 1;
    }

    /// Splits the input and quotes it, as bytes and, if it is valid UTF-8, as a `str`.
    fn all(&mut self, input: &[u8]) {
        self.case(b's', input);
        self.case(b'q', input);
        if std::str::from_utf8(input).is_ok() {
            self.case(b't', input);
            self.case(b'r', input);
        }
    }
}

/// Every text of so many bytes from a few
fn each(from: &[u8], len: usize, mut then: impl FnMut(&[u8])) {
    for mut n in 0..from.len().pow(len as u32) {
        let mut text = Vec::new();
        for _ in 0..len {
            text.push(from[n % from.len()]);
            n /= from.len();
        }
        then(&text);
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let mut cases = Cases { out: std::io::BufWriter::new(std::fs::File::create(path).unwrap()), count: 0 };
    let mut random = Random { state: 20261221 };

    cases.all(b"");
    for a in 0..=255 {
        cases.all(&[a]);
        for b in 0..=255 {
            cases.case(b'q', &[a, b]);
            cases.case(b's', &[a, b]);
        }
    }
    for len in 2..=5 {
        each(SPLITTING, len, |text| cases.case(b's', text));
    }
    for len in 3..=4 {
        each(QUOTING, len, |text| cases.case(b'q', text));
    }

    // Each byte that means something at each place of a group of 16 bytes, and of the groups next to it
    for len in [15, 16, 17, 31, 32, 33, 47, 50] {
        for i in 0..len {
            for &c in NASTY {
                let mut text = vec![b'a'; len];
                text[i] = c;
                cases.all(&text);
                let mut text = b"b'".to_vec();
                text.resize(len + 2, b' ');
                text[i + 2] = c;
                text.extend_from_slice(b"' \"c d\" #e\nf");
                cases.case(b's', &text);
            }
        }
    }

    for i in 0..40000 {
        let len = random.below(if i % 10 == 0 { 400 } else { 40 });
        let bytes = random.bytes(len);
        cases.all(&bytes);
        let text = random.text(len);
        cases.case(b't', text.as_bytes());
        cases.case(b'r', text.as_bytes());

        let (mut words, mut texts) = (Vec::new(), Vec::new());
        for _ in 0..random.below(6) {
            let len = random.below(20);
            answers::add(&mut words, &random.bytes(len));
            answers::add(&mut texts, random.text(len).as_bytes());
        }
        cases.case(b'j', &words);
        cases.case(b'k', &texts);
    }
    cases.out.flush().unwrap();
    println!("wrote {} cases", cases.count);
}
