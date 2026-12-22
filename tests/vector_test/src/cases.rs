// Copyright 2026 The rand_chacha-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What a generator gives for one line of the test file. tests/oracle compiles this file too, against the Rust crate,
// so both programs make the same calls through the names of their module `api`.

use crate::api::*;
use crate::bytes::{Digest, Random};

// A place to go to: near the start, near the end of the stream, past it, or anywhere
fn place(random: &mut Random) -> u128 {
    let small = (random.next() % 300) as u128;
    let pick = random.next() % 5;
    if pick == 0 {
        small
    } else if pick == 1 {
        (1 << 68) - small - 1
    } else if pick == 2 {
        (1 << 68) + small
    } else if pick == 3 {
        ((random.next() as u128) << 64) | random.next() as u128
    } else {
        (random.next() % (1 << 20)) as u128
    }
}

// Through the traits, as generic code calls them
fn word_of<R: Rng>(rng: &mut R) -> u32 {
    rng.next_u32()
}

fn fill_of<R: Rng>(rng: &mut R, out: &mut [u8]) {
    rng.fill_bytes(out)
}

// A length for `fill_bytes`: a few bytes, up to a few blocks, or up to six buffers
fn length(random: &mut Random) -> u64 {
    let pick = random.next() % 3;
    if pick == 0 {
        random.next() % 9
    } else if pick == 1 {
        random.next() % 700
    } else {
        random.next() % 3000
    }
}

// The calls of one line, on one generator. Every result goes into the digest.
macro_rules! run {
    ($rng:ty, $from:expr, $script:expr, $steps:expr) => {{
        let mut random = Random { state: $script };
        let mut digest = Digest::new();
        let mut rng = if $from == 0 {
            let mut seed = [0u8; 32];
            for i in 0..32 {
                seed[i] = random.next() as u8;
            }
            <$rng>::from_seed(seed)
        } else {
            <$rng>::seed_from_u64(random.next())
        };
        for _ in 0..$steps {
            let pick = random.next() % 20;
            if pick < 5 {
                digest.number(rng.next_u32() as u64);
            } else if pick < 8 {
                digest.number(rng.next_u64());
            } else if pick < 11 {
                let len = length(&mut random);
                let mut buffer: Vec<u8> = Vec::new();
                for _ in 0..len {
                    buffer.push(0xa5);
                }
                rng.fill_bytes(buffer.as_mut_slice());
                digest.bytes(&buffer);
            } else if pick == 11 {
                let at = rng.get_word_pos();
                digest.number(at as u64);
                digest.number((at >> 64) as u64);
            } else if pick == 12 {
                let stream = if random.next() % 2 == 0 { random.next() % 4 } else { random.next() };
                rng.set_stream(stream);
            } else if pick == 13 {
                let at = place(&mut random);
                rng.set_word_pos(at);
            } else if pick == 14 {
                digest.number(rng.get_stream());
                digest.bytes(&rng.get_seed());
            } else if pick == 16 {
                digest.number(word_of(&mut rng) as u64);
            } else if pick == 17 {
                let len = length(&mut random);
                let mut buffer: Vec<u8> = Vec::new();
                for _ in 0..len {
                    buffer.push(0x5a);
                }
                fill_of(&mut rng, buffer.as_mut_slice());
                digest.bytes(&buffer);
            } else if pick == 18 {
                let mut other = <$rng>::from_rng(&mut rng);
                digest.number(other.next_u64());
            } else if pick == 19 {
                let mut copy = rng.clone();
                digest.number((copy == rng) as u64);
                copy.next_u32();
                digest.number((copy == rng) as u64);
            } else {
                // Up to 300 words at once, to cross the end of what is buffered
                for _ in 0..random.next() % 300 {
                    digest.number(rng.next_u32() as u64);
                }
            }
        }
        digest.finish()
    }};
}

/// The digest of a line: `rounds` is 8, 12 or 20, `from` is 0 for `from_seed` and 1 for `seed_from_u64`.
pub fn digest(rounds: u64, from: u64, script: u64, steps: u64) -> u64 {
    if rounds == 8 {
        run!(ChaCha8Rng, from, script, steps)
    } else if rounds == 12 {
        run!(ChaCha12Rng, from, script, steps)
    } else {
        run!(ChaCha20Rng, from, script, steps)
    }
}
