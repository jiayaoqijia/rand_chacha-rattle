// Copyright 2026 The rand_chacha-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

/// What `times.rs` uses, over the Rust crate.
mod api {
    pub use rand_chacha::rand_core::{Rng, SeedableRng};
    pub use rand_chacha::{ChaCha8Rng, ChaCha12Rng, ChaCha20Rng};
}

fn main() {
    times::all();
}
