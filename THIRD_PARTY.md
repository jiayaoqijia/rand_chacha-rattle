# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crates `rand_chacha` and `rand_core`

Copyright the Developers of the Rand project and The Rust Project Developers, under the
[MIT](licenses/rand_chacha/LICENSE-MIT) or [Apache-2.0](licenses/rand_chacha/LICENSE-APACHE) license, as you choose.
`rand_core` has [the same terms](licenses/rand_core).

| Files | Follow |
|:--|:--|
| `rand_chacha/src` | The interface of `rand_chacha` 0.10.1: the names, a counter of 64 bits and a stream of 64 bits, the place counted in words modulo 2^68, and what `set_stream` keeps |
| `rand_chacha/src/rng.rt`, `rand_chacha/specs/Lib.antt` | How `rand_core` 0.10.1 makes numbers from words: two words for `next_u64`, the bytes of whole words for `fill_bytes`, and PCG32 with its constants for `seed_from_u64` |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## rand_core-rattle

The package [`rand_core`](rand_core) is a copy of the one in
[rand_core-rattle](https://github.com/jiayaoqijia/rand_core-rattle) at commit `74a3f5b`, with its proofs, unchanged, as
[rand_pcg-rattle](https://github.com/jiayaoqijia/rand_pcg-rattle) also has it. That repository is under the same
license and has the same authors. It is a port of the Rust crate `rand_core` 0.10.1, whose notices are in
[`licenses/rand_core`](licenses/rand_core). `rand_chacha/src/rng.rt` implements its traits.

## chacha20-rattle

The package `chacha20`, with its definitions and proofs, is copied from
[chacha20-rattle](https://github.com/jiayaoqijia/chacha20-rattle/tree/288cc4bf2f41279cfc2f8fa718a7e54530a24894) at
commit `288cc4b`, which is under the GPL-3.0 too. Its interface follows the Rust crate `chacha20`
([MIT](licenses/chacha20/LICENSE-MIT) or [Apache-2.0](licenses/chacha20/LICENSE-APACHE)), and its eight-block code
follows the idea of [sidewinder](https://github.com/oddurs/sidewinder/tree/072f36b712726cc71ec07649cce7b59151d3a535)
([MIT](licenses/sidewinder/LICENSE)), as its own THIRD_PARTY.md says.

New in that package here: `chacha20/src/wide.rt`, `chacha20/specs/Wide.antt`, `chacha20/proofs/Wide.antt` and
`chacha20/proofs/Writes.antt`, the functions `put_row` in `src/xor.rt` and `write_blocks` in `src/eight.rt`, the last
four lemmas of `specs/Lemmas.antt`, and the lines in `src/lib.rt`, `specs/Lib.antt`, `proofs/Lib.antt` and
`proofs/Invariants.antt` that name them. The rest is unchanged.

## The definitions

The block function follows [RFC 8439](https://www.rfc-editor.org/rfc/rfc8439) by Yoav Nir and Adam Langley, with the
counter and nonce of Daniel J. Bernstein's [ChaCha paper](https://cr.yp.to/chacha/chacha-20080128.pdf). ChaCha is by
Bernstein, and PCG by Melissa O'Neill. `example/src/main.rt` checks test vectors 1, 2 and 5 of
[draft-nir-cfrg-chacha20-poly1305-04](https://datatracker.ietf.org/doc/html/draft-nir-cfrg-chacha20-poly1305-04), as
the crate's own tests do.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
