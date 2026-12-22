// Copyright 2026 The rand_chacha-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Runs the generators as the file named on the command line says, which tests/oracle wrote. Its first lines say how to
// read it.

mod bytes;
mod cases;

/// What `cases.rs` uses, over the proved library.
mod api {
    pub use rand_chacha::{ChaCha8Rng, ChaCha12Rng, ChaCha20Rng};
    pub use rand_core::{Rng, SeedableRng};
}

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let (rounds, next) = number(&data, from);
        let (kind, next) = number(&data, next);
        let (script, next) = number(&data, next);
        let (steps, next) = number(&data, next);
        let (expected, next) = number(&data, next);
        if cases::digest(rounds, kind, script, steps) == expected {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = next;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
