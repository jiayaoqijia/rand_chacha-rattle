// Copyright 2026 The rand_chacha-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `rand_chacha` 0.10.1 gives.
//!
//! A line is `ROUNDS FROM SCRIPT STEPS DIGEST`, in base 10. ROUNDS is 8, 12 or 20, FROM is 0 for `from_seed` and 1 for
//! `seed_from_u64`, and SCRIPT picks the seed and the calls (`cases.rs`).

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;

/// What `cases.rs` uses, over the Rust crate.
mod api {
    pub use rand_chacha::rand_core::{Rng, SeedableRng};
    pub use rand_chacha::{ChaCha8Rng, ChaCha12Rng, ChaCha20Rng};
}

use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261222 };
    for _ in 0..1200 {
        for rounds in [8, 12, 20] {
            for from in 0..2 {
                let script = random.next();
                let steps = 1 + random.next() % 60;
                let digest = cases::digest(rounds, from, script, steps);
                writeln!(out, "{rounds} {from} {script} {steps} {digest}").unwrap();
            }
        }
    }
}
