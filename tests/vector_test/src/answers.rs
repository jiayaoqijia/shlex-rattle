// Copyright 2026 The shlex-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What the library gives for a case. tests/oracle compiles this same file against the Rust crate `shlex`, and the test
// compiles it against this library.
//
// Each case has a letter:
//
// - `s` and `t`: the steps of an iterator over the input, up to the second `None`, with `line_no` and `had_error`
//   after each, and then what `split` gives. The first is for bytes, and the second for `str`.
// - `q` and `r`: the input as one quoted word, with and without `allow_nul`, and whether the result is borrowed
// - `j` and `k`: several words, joined, with and without `allow_nul`. In the input, each comes after its length.

use shlex::QuoteError;
use std::borrow::Cow;

pub fn number(out: &mut Vec<u8>, n: usize) {
    out.extend_from_slice(format!("{} ", n).as_bytes());
}

pub fn add(out: &mut Vec<u8>, word: &[u8]) {
    number(out, word.len());
    out.extend_from_slice(word);
}

// The number at `from`, and where the next one starts.
pub fn read_number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value: usize = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

fn step(out: &mut Vec<u8>, word: Option<&[u8]>, line_no: usize, had_error: bool) {
    match word {
        Some(word) => {
            out.push(b'w');
            add(out, word);
        }
        None => out.push(b'n'),
    }
    number(out, line_no);
    out.push(if had_error { b'!' } else { b'.' });
}

fn split_bytes(out: &mut Vec<u8>, input: &[u8]) {
    let mut words = shlex::bytes::Shlex::new(input);
    let mut ended = 0;
    while ended < 2 {
        let word = words.next();
        step(out, word.as_deref(), words.line_no, words.had_error);
        if word.is_none() {
            ended += 1;
        }
    }
    match shlex::bytes::split(input) {
        Some(words) => {
            for word in &words {
                add(out, word);
            }
        }
        None => out.push(b'-'),
    }
}

fn split_text(out: &mut Vec<u8>, input: &str) {
    let mut words = shlex::Shlex::new(input);
    let mut ended = 0;
    while ended < 2 {
        let word = words.next();
        match &word {
            Some(word) => step(out, Some(word.as_bytes()), words.line_no, words.had_error),
            None => {
                step(out, None, words.line_no, words.had_error);
                ended += 1;
            }
        }
    }
    match shlex::split(input) {
        Some(words) => {
            for word in &words {
                add(out, word.as_bytes());
            }
        }
        None => out.push(b'-'),
    }
}

fn error(out: &mut Vec<u8>, error: QuoteError) {
    out.push(b'e');
    add(out, format!("{} {:?}", error, error).as_bytes());
}

fn quote_bytes(out: &mut Vec<u8>, input: &[u8]) {
    for way in 0..3 {
        let quoter = shlex::bytes::Quoter::new().allow_nul(way == 1);
        let result = if way == 2 { shlex::bytes::try_quote(input) } else { quoter.quote(input) };
        match result {
            Ok(Cow::Borrowed(text)) => {
                out.push(b'b');
                add(out, text);
            }
            Ok(Cow::Owned(text)) => {
                out.push(b'o');
                add(out, &text);
            }
            Err(it) => error(out, it),
        }
    }
}

fn quote_text(out: &mut Vec<u8>, input: &str) {
    for way in 0..4 {
        let quoter = match way {
            0 => shlex::Quoter::new(),
            1 => shlex::Quoter::new().allow_nul(true),
            _ => shlex::Quoter::from(shlex::bytes::Quoter::new().allow_nul(true)),
        };
        let result = if way == 3 { shlex::try_quote(input) } else { quoter.quote(input) };
        match result {
            Ok(Cow::Borrowed(text)) => {
                out.push(b'b');
                add(out, text.as_bytes());
            }
            Ok(Cow::Owned(text)) => {
                out.push(b'o');
                add(out, text.as_bytes());
            }
            Err(it) => error(out, it),
        }
    }
}

fn joined(out: &mut Vec<u8>, result: Result<Vec<u8>, QuoteError>) {
    match result {
        Ok(text) => {
            out.push(b'o');
            add(out, &text);
        }
        Err(it) => error(out, it),
    }
}

fn join(out: &mut Vec<u8>, input: &[u8], is_text: bool) {
    let mut words: Vec<&[u8]> = Vec::new();
    let mut texts: Vec<&str> = Vec::new();
    let mut from = 0;
    while from < input.len() {
        let (len, start) = read_number(input, from);
        from = start + len;
        words.push(&input[start..from]);
        if is_text {
            texts.push(std::str::from_utf8(&input[start..from]).unwrap());
        }
    }
    if is_text {
        joined(out, shlex::try_join(texts.iter().copied()).map(|text| text.into_bytes()));
        let quoter = shlex::Quoter::new().allow_nul(true);
        joined(out, quoter.join(texts.iter().copied()).map(|text| text.into_bytes()));
    } else {
        joined(out, shlex::bytes::try_join(words.iter().copied()));
        joined(out, shlex::bytes::Quoter::new().allow_nul(true).join(words.iter().copied()));
    }
}

pub fn answer(kind: u8, input: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    match kind {
        b's' => split_bytes(&mut out, input),
        b't' => split_text(&mut out, std::str::from_utf8(input).unwrap()),
        b'q' => quote_bytes(&mut out, input),
        b'r' => quote_text(&mut out, std::str::from_utf8(input).unwrap()),
        _ => join(&mut out, input, kind == b'k'),
    }
    out
}
