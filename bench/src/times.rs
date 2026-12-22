// Copyright 2026 The rand_chacha-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the generators. This file also compiles against the Rust crate `rand_chacha`, with which it compares: see
// README.md.

use crate::api::*;
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<40} {:>10}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

macro_rules! generator {
    ($rng:ty, $title:expr, $buffer:expr) => {{
        println!("{}", $title);
        let mut rng = <$rng>::from_seed(black_box([7u8; 32]));
        time!("  next_u32, 1000 words", 20_000, {
            for _ in 0..1000 {
                black_box(rng.next_u32());
            }
        });
        time!("  next_u64, 1000 numbers", 10_000, {
            for _ in 0..1000 {
                black_box(rng.next_u64());
            }
        });
        for (name, len, rounds) in [
            ("  fill_bytes, 32 bytes", 32, 500_000),
            ("  fill_bytes, 1024 bytes", 1024, 50_000),
            ("  fill_bytes, 16384 bytes", 16384, 4_000),
        ] {
            time!(name, rounds, {
                rng.fill_bytes(black_box(&mut $buffer[..len]));
            });
        }
        time!("  from_seed and one word", 200_000, {
            black_box(<$rng>::from_seed(black_box([5u8; 32])).next_u32());
        });
        time!("  set_word_pos and one word", 200_000, {
            rng.set_word_pos(black_box(123_456_789));
            black_box(rng.next_u32());
        });
    }};
}

pub fn all() {
    let mut buffer = vec![0u8; 16384];
    generator!(ChaCha20Rng, "ChaCha20Rng", buffer);
    generator!(ChaCha12Rng, "ChaCha12Rng", buffer);
    generator!(ChaCha8Rng, "ChaCha8Rng", buffer);
    black_box(&buffer);
}
