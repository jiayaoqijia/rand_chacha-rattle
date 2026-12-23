---
name: rand_chacha-rattle
description: "Use rand_chacha-rattle, the proved random number generators ChaCha8Rng, ChaCha12Rng and ChaCha20Rng for Rattle. Use when Rattle code (.rt files) needs seeded random numbers, uses `ChaCha20Rng`, `ChaCha12Rng`, `ChaCha8Rng`, `seed_from_u64`, `fill_bytes`, `set_stream` or `set_word_pos`, when porting Rust code that uses the `rand_chacha` crate, or when a proof has to say which numbers a seeded generator gives."
license: GPL-3.0-only
---

# rand_chacha-rattle

The generators of the Rust crate `rand_chacha` 0.10.1: the ChaCha key stream with 8, 12 or 20 rounds, a block counter
of 64 bits and 2^64 streams for each seed. Their contracts say exactly which words they give, so your own proofs can
build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `rand_chacha-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/rand_chacha-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "rand_chacha_rattle")
   local_path_override(module_name = "rand_chacha_rattle", path = "../rand_chacha-rattle")
   ```

3. Add `"@rand_chacha_rattle//rand_chacha"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`. Add `"@rand_chacha_rattle//rand_core"` too if the code names the traits.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Before you use it

Tell the user about these, if they matter for the task:

- **The proofs say which numbers come out, not that they are hard to predict.** Nobody has audited the code.
- **`seed_from_u64` is for tests and simulations.** Its seed has 64 bits. A secret needs 32 random bytes and
  `from_seed`.
- **Nothing is proved or measured about time, and seeds aren't erased.**

## Call it

```rattle
use rand_chacha::{ChaCha8Rng, ChaCha12Rng, ChaCha20Rng};

let mut rng = ChaCha20Rng::from_seed(seed);          // seed: [u8; 32]; stream 0, word 0
let mut rng = ChaCha20Rng::seed_from_u64(42);        // the seed of rand_core's PCG32
let word = rng.next_u32();
let number = rng.next_u64();                         // two words, the first as the lower half
rng.fill_bytes(&mut buffer);                         // buffer: &mut [u8]
rng.set_stream(7);                                   // same place, other stream
rng.set_word_pos(1000);                              // modulo 2^68
let at: u128 = rng.get_word_pos();
```

- The methods also belong to the types, so no trait has to be imported for these calls.
- The generators implement `rand_core`'s `TryRng` (and so `Rng`), `TryCryptoRng` (and so `CryptoRng`) and
  `SeedableRng<32>`, from the package `rand_core` of this repository. A function that takes `R: Rng` takes them, and
  `ChaCha20Rng::from_rng(&mut other)` makes one from 32 bytes of another generator.
- `clone` gives the same generator, and `==` compares the seed, the stream and the place.

## Prove with it

`Rattle.rand_chacha.specs` has the definitions. A contract sees a generator as a record `Rng` with `doubles` (half the
rounds), `seed`, `stream` and `position`, the place of the next word, below `period` = 2^68.

| Word | Meaning |
|:--|:--|
| `new doubles seed` | Stream 0 at word 0 |
| `word_at r p` | Word `p` of `r`'s stream |
| `next_word r` | `word_at r r.position` |
| `advance r n` | `r` moved by `n` words, modulo 2^68; `advance r 0` is `r` |
| `next_u64 r` | `next_word r + next_word (advance r 1) * 2 ^ 32` |
| `word_bytes r c`, `fill r n` | The bytes of the next `c` words; the first `n` of those of `(n + 3) / 4` words |
| `seek r w`, `with_stream r s` | `r` at word `w % period`; `r` with stream `s` |
| `seed_of state` | The seed that `seed_from_u64` makes |

| After | The fact is |
|:--|:--|
| `ChaCha20Rng::from_seed(seed)` | `result ≡ new 10 seed` (10 double rounds; 6 and 4 for the others) |
| `ChaCha20Rng::seed_from_u64(s)` | `result ≡ new 10 (seed_of s)` |
| `rng.next_u32()` | `value`: `result ≡ next_word rng.old`. `next`: `rng.new ≡ advance rng.old 1` |
| `rng.next_u64()` | `value`: `result ≡ next_u64 rng.old`. `next`: `rng.new ≡ advance rng.old 2` |
| `rng.fill_bytes(dest)` | `bytes`: `dest.new ≡ fill rng.old (length dest.old)`. `next`: `rng.new ≡ advance rng.old ((length dest.old + 3) / 4)` |
| `rng.set_word_pos(w)`, `rng.set_stream(s)` | `rng.new ≡ seek rng.old w`, `rng.new ≡ with_stream rng.old s` |
| `rng.get_word_pos()`, `get_stream`, `get_seed` | `result ≡ rng.now.position`, `.stream`, `.seed` |

Through the traits, `R-TryRng.gives_u32 before value after` is
`(value ≡ next_word before) × (after ≡ advance before 1)`, and `gives_u64` and `gives_bytes` say the same as the rows
above. `SeedableRng<32>`'s `seeded seed made` is `made ≡ new doubles seed`. `clone` gives `result ≡ self.now`, and `==`
is `same`, which compares `stream`, `position` and `seed`.

`Rattle.rand_chacha.specs.Lemmas.Words` has laws such as `advance-advance` and `length-word_bytes`, and
`Rattle.rand_chacha.specs.Lemmas.Blocks` has `word_bytes-split`, for any crate to import.
[`example/src/main.rt`](../../example/src/main.rt) proves that a generator gives the same number again after
`set_word_pos(0)`, and that a clone gives the same number, which the default tactic does alone. Its `fill_then_draw`
is proved by citing `advance-advance`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
