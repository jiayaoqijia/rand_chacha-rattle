# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

Every part of the library is proved. No part is only tested.

## What is proved

**The numbers are the words of the ChaCha key stream.** For every seed, stream and place, and with 8, 12 or 20 rounds,
`next_u32` gives word `p % 16` of the block `p / 16`, where `p` is the place, and moves the place by one. The block
is ChaCha's, as RFC 8439 defines it, with a counter of 64 bits in words 12 and 13 and the stream in words 14 and 15.
`next_u64` gives two words, the first as the lower half. `fill_bytes` gives the bytes of whole words, the lowest
first, and drops the bytes of the last word that don't fit. The contracts are in [`rand_chacha/src`](rand_chacha/src),
and the definitions in [`rand_chacha/specs`](rand_chacha/specs) and [`chacha20/specs`](chacha20/specs).

**Seeding and seeking do what the crate does.** `from_seed` starts at word 0 of stream 0. `seed_from_u64` makes the
seed with eight steps of PCG32, as `rand_core` 0.10.1 does. `set_word_pos` goes to its argument modulo 2^68,
`get_word_pos` gives the place, and `set_stream` changes the stream and keeps the place.

**The traits of `rand_core` say the same.** `TryRng`'s three methods give the same words as `next_u32`, `next_u64` and
`fill_bytes`, and never fail, so `Rng`, `SeedableRng::from_rng` and the other methods of the traits have exact
contracts too. A clone is the same generator, and `==` compares the seed, the stream and the place, as the crate does.
`Debug` shows nothing of the state, and isn't proved.

**Nothing panics, and every call ends.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the numbers hard to predict? | Nothing. That is the security of ChaCha, which many have studied, and which isn't proved here |
| Is the seed good? | Nothing checks it. `seed_from_u64` has only 64 bits, and is meant for tests and simulations |
| Does the time depend on the seed? | In the source, branches and memory accesses depend only on lengths and on the place. Nothing about time is proved or measured, and a compiler may add branches that the source doesn't have |
| Are the seed and the buffer erased from memory? | No |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | The tests give the same numbers. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** They are a few pages. The block function is chacha20-rattle's, whose proof checker computes test
  vectors of RFC 8439 from it (`chacha20/proofs/Examples.antt`). `example/src/main.rt` checks known answers of the
  ChaCha draft when it runs.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library, with those
  of its vectors.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
