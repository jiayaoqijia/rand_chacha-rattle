// Copyright 2026 The rand_chacha-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

/// What `times.rs` uses, over the proved library.
mod api {
    pub use rand_chacha::{ChaCha8Rng, ChaCha12Rng, ChaCha20Rng};
}

fn main() {
    times::all();
}
