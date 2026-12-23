<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">rand_chacha-rattle</h1>

<p align="center">
  <strong>The random number generators ChaCha8Rng, ChaCha12Rng and ChaCha20Rng, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/rust-random/rand/tree/master/rand_chacha"><code>rand_chacha</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20rand__chacha%200.10.1-7%2C200%20cases-blue" alt="tested against rand_chacha 0.10.1: 7,200 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-random/rand/tree/master/rand_chacha"><img src="https://img.shields.io/badge/port%20of-rand__chacha-dea584?logo=rust&amp;logoColor=white" alt="port of: rand_chacha" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** everything here, also the traits of `rand_core` that the generators implement. **Not proved or measured:**
> that the numbers are hard to predict, or that the timing gives nothing away.
> **Limits:** it makes no seed of its own, so give it 32 random bytes for anything secret, and the seed stays in memory
> after use. Single words take 1.7 to 3.3 times as long as in the Rust crate; 1 KiB or more at once takes less time.
> **Missing:** serde and the block cores. The [whole list](#what-is-missing) is below.

A ChaCha generator gives the words of the ChaCha key stream of its seed, one after the other. The seed is the key of 32
bytes, a stream number of 64 bits takes the place of the nonce, and the block counter has 64 bits, so each of the 2^64
streams of a seed has 2^68 words. ChaCha20Rng is the cryptographic generator of the crate `rand` (`StdRng`), and the
versions with 8 and 12 rounds are faster.

```rust
use rand_chacha::ChaCha20Rng;
use rand_core::Rng;

// A function for any generator of `rand_core`
fn roll<R: Rng>(rng: &mut R) -> u32 {
    rng.next_u32() % 6 + 1
}

let mut rng = ChaCha20Rng::seed_from_u64(42); // for tests: a real seed has 32 random bytes
let dice = roll(&mut rng);
let mut bytes = [0u8; 10];
rng.fill_bytes(&mut bytes);

// Each seed has 2^64 streams, and each stream can be read from any place.
let mut other = ChaCha20Rng::seed_from_u64(42);
other.set_stream(7);
other.set_word_pos(rng.get_word_pos());
assert!(other.get_word_pos() == 4);
other.set_stream(0);
assert!(other.next_u64() == rng.next_u64());
```

This is the function `readme` of [`example/src/main.rt`](example/src/main.rt), with `roll` beside it, and
`bazel run //example` runs it.

| Claim | Basis |
|:--|:--|
| Each number is made of the next words of the ChaCha key stream with a counter of 64 bits, for every seed, stream and place, and with 8, 12 or 20 rounds | **Proved** |
| `fill_bytes` gives the bytes of whole words, the lowest first, and drops what is left of the last word, as `rand_core` does | **Proved** |
| `seed_from_u64` makes the seed with PCG32, as `rand_core` does | **Proved** |
| `get_word_pos`, `set_word_pos` and `set_stream` read and move the place, modulo 2^68 | **Proved** |
| Through `rand_core`'s traits `TryRng`, `Rng` and `SeedableRng`, the same numbers; `clone` and `==` as in the crate | **Proved** |
| Nothing reads or writes memory that it shouldn't, nothing panics, and every call ends | **Proved**, for every input |
| It gives the same numbers as the Rust crate, in 7,200 cases | **Tested** |
| `fill_bytes` of 1 KiB or more is 1.2 to 1.3 times faster than the Rust crate, and the other calls are 1.5 to 4 times slower | **Measured**, on one machine |
| The numbers are hard to predict, and the time doesn't depend on the seed | **No claim** |

## Features

- `ChaCha8Rng`, `ChaCha12Rng` and `ChaCha20Rng`, with `from_seed`, `seed_from_u64`, `next_u32`, `next_u64`,
  `fill_bytes`, `get_word_pos`, `set_word_pos`, `set_stream`, `get_stream` and `get_seed`.
- The traits of `rand_core`: `TryRng` and so `Rng`, `TryCryptoRng` and so `CryptoRng`, and `SeedableRng` with
  `from_rng` and `fork`. A function that takes any `Rng` takes these generators, and its contract sees their numbers.
- `Clone`, `==` and `Debug`, as in the crate.
- The same numbers as the crate, from the same seed and the same calls, also across the end of a buffer and the end of
  a stream.
- Eight blocks at a time with AVX2 vectors, from
  [chacha20-rattle](https://github.com/jiayaoqijia/chacha20-rattle/tree/288cc4bf2f41279cfc2f8fa718a7e54530a24894).
  `fill_bytes` writes them straight into its buffer.
- No `unsafe`, no axioms, and no part that is only tested.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Rust](https://rustup.rs) with `cargo`, and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so build its compiler from source first. That takes four to six hours, needs 32 GiB of memory, and has to be
done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then check every proof, run the example, and compare with the Rust crate:

```bash
# Rattle, at the commit that this repository is proved with, and this repository beside it
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
git clone https://github.com/jiayaoqijia/rand_chacha-rattle.git
cd rand_chacha-rattle

# Every proof, and the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/rand_chacha.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/rand_chacha.txt
```

The first build also checks the proofs of Rattle's standard library, which takes about half an hour on 8 cores. This
library's own proofs take a few minutes.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "rand_chacha_rattle")
local_path_override(module_name = "rand_chacha_rattle", path = "../rand_chacha-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@rand_chacha_rattle//rand_chacha",
        "@rand_chacha_rattle//rand_core",  # if the code names the traits
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on
definitions on lists of numbers:

| Definition | Follows |
|:--|:--|
| [`chacha20/specs/ChaCha.antt`](chacha20/specs/ChaCha.antt) | The ChaCha block function, sections 2.1 to 2.3 of [RFC 8439](https://www.rfc-editor.org/rfc/rfc8439), with any number of double rounds |
| [`chacha20/specs/Wide.antt`](chacha20/specs/Wide.antt) | The state with a counter of 64 bits in words 12 and 13 and the stream in words 14 and 15, as in Bernstein's [ChaCha paper](https://cr.yp.to/chacha/chacha-20080128.pdf) and in the crate |
| [`rand_chacha/specs/Lib.antt`](rand_chacha/specs/Lib.antt) | What the generators give: the words in order, two of them for `next_u64`, the bytes of `fill_bytes`, and PCG32 for `seed_from_u64` |

The last one is short. This is most of it:

```
word_at r p = get_or (wide_block r.doubles r.seed r.stream (p / 16)) (p % 16) 0
next_word r = word_at r r.position
advance r (suc count) = record r { position = (r.position + suc count) % period }     -- period = 2 ^ 68
next_u64 r = next_word r + next_word (advance r 1) * 2 ^ 32

word_bytes r (suc c) = word_bytes r c ++ little_endian 4 (next_word (advance r c))
fill r n = take n (word_bytes r ((n + 3) / 4))
```

```mermaid
flowchart LR
    src["<b>src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>specs</b><br/>the definitions of ChaCha<br/>and of the generators"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a generator as a `specs.Rng`: its rounds, its seed, its stream, and the place of the next word, below
2^68.

| Method | Promise |
|:--|:--|
| `from_seed(seed)` | Stream 0 of `seed`, at word 0 |
| `seed_from_u64(state)` | The same with the seed of PCG32 from `state`: eight words, each from one step |
| `next_u32` | The next word, and the place moves by 1 |
| `next_u64` | The next two words, the first as the lower half, and the place moves by 2 |
| `fill_bytes(dest)` | `dest` becomes the first bytes of the next words, and the place moves by the words begun |
| `get_word_pos` | The place |
| `set_word_pos(w)` | The place becomes `w` modulo 2^68 |
| `set_stream(s)` | The stream becomes `s`, and the place stays |
| `get_stream`, `get_seed` | The stream and the seed |
| `try_next_u32`, `try_next_u64`, `try_fill_bytes` of `TryRng` | The same as `next_u32`, `next_u64` and `fill_bytes`, and never an error |
| `SeedableRng::from_seed` | The same as `from_seed`; `from_rng` and `fork` give a generator from 32 bytes of another |
| `clone` | The same generator |
| `==` | `true` exactly when the seed, the stream and the place are the same |

Nothing else in these functions panics, and every call ends. [`example`](example) proves with these contracts that a
generator gives the same number again after `set_word_pos(0)`, whatever its seed, and that a clone gives the same
number as the generator.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`rand_chacha/src`](rand_chacha/src),
  [`chacha20/src/wide.rt`](chacha20/src/wide.rt) and [`rand_core/src`](rand_core/src), and the definitions above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's
  [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say what the numbers are, not that they are hard to predict: that is the security of ChaCha, which is not
proved here. They say nothing about how long a call takes. In the source, branches and memory accesses depend only on
lengths and on the place, not on the seed. That was neither proved nor measured for the program that comes out. The
proofs also don't say that a seed is gone from memory after use.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Package | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `rand_chacha` | 190 | 99 | 446 |
| `chacha20` | 541 | 338 | 1,528 |
| `rand_core` | 444 | 185 | 885 |
| All | 1,175 | 622 | 2,859 |

The package `chacha20` comes from chacha20-rattle. New in it are `src/wide.rt`, `specs/Wide.antt`,
`proofs/Wide.antt` and `proofs/Writes.antt`: eight blocks with a counter of 64 bits, whose contract says which words
each lane holds, and which can be written as 512 bytes into a slice. The package `rand_core` is rand_core-rattle's,
unchanged. Most of the proofs of `rand_chacha` are about `fill_bytes` and `seed_from_u64`, which write a buffer in
pieces of four bytes or of eight blocks: a lemma says that 128 words from the start of a block are the bytes of the 8
blocks there.

## Design

```mermaid
flowchart LR
    seed["seed, stream"] --> wide["<b>Wide</b><br/>8 blocks at once,<br/>counter of 64 bits"]
    wide --> buffer["<b>buffer</b><br/>128 words"]
    buffer --> u32["next_u32"]
    buffer --> u64["next_u64: two words"]
    buffer --> fill["fill_bytes: words,<br/>lowest byte first"]
    pos["set_word_pos"] --> wide
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class wide,buffer step
    class u32,u64,fill done
```

A generator keeps its seed, its stream, the first of the 8 blocks in its buffer, which is a multiple of 8, and the
index of the next word in the buffer. When the 128 words are used up, the next 8 blocks are made. The place in the
stream is 16 times the first block plus the index, modulo 2^68. A new generator stands at the end of the 8 blocks
before block 0, so that it makes nothing until it is used. `set_word_pos` makes the 8 blocks around the new place at
once. When the buffer is used up and `fill_bytes` still has 128 words or more to give, it writes the next 8 blocks
straight into its argument, and the buffer stays used up. The crate has a buffer of 4 blocks instead, which doesn't
change the numbers.

## API

| Part | Available |
|:--|:--|
| `ChaCha8Rng`, `ChaCha12Rng`, `ChaCha20Rng` | `from_seed`, `seed_from_u64`, `next_u32`, `next_u64`, `fill_bytes`, `get_word_pos`, `set_word_pos`, `set_stream`, `get_stream`, `get_seed` |
| `ChaChaRng<R>` | The generator with the rounds of `R`, which the three names stand for |
| Traits | `TryRng`, `Rng`, `TryCryptoRng`, `CryptoRng`, `SeedableRng<32>`, `Clone`, `PartialEq`, `Eq`, `Debug` |
| `rand_core` | rand_core-rattle's package: the traits, `from_rng`, `fork`, `UnwrapErr` and the helpers |

### What is missing

- serde.
- The block cores `ChaCha8Core`, `ChaCha12Core` and `ChaCha20Core`, with the trait `Generator`, and `From` a core.

### What differs

- The methods also belong to the generators, so they can be called without importing a trait.
- `SeedableRng` takes the length of the seed as a parameter, `SeedableRng<32>`, where the crate has the type `Seed`, as
  rand_core-rattle explains.
- The program needs AVX2, as every Rattle program does. The crate looks for it when the program runs.

## Use it with an AI model

[`skills/rand_chacha-rattle`](skills/rand_chacha-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each method
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/rand_chacha-rattle
/plugin install rand_chacha-rattle@rand_chacha-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/rand_chacha-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Shuffle this deck with a ChaCha20Rng from a seed, and prove that the same seed always gives the same order.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`rand_chacha`](rand_chacha) | The generators, with their contracts, definitions and proofs, and in `rand_chacha/lemmas` the laws that other crates import as `Rattle.rand_chacha.specs.Lemmas.Words` and `.Blocks` |
| [`chacha20`](chacha20) | The ChaCha block function, eight blocks at a time |
| [`rand_core`](rand_core) | The traits of `rand_core`, from rand_core-rattle |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

Each package has `src` for the code, `specs` for the definitions and `proofs` for the proofs.

## Tests

The proved program replays 7,200 cases, and compares what it gets with what the Rust crate 0.10.1 gave. A case picks
`ChaCha8Rng`, `ChaCha12Rng` or `ChaCha20Rng`, makes it with `from_seed` or `seed_from_u64`, and then makes 1 to 60 calls
at random: `next_u32`, `next_u64`, runs of up to 300 words, `fill_bytes` of up to 3,000 bytes, `set_stream`,
`set_word_pos` near the start, near and past the end of the stream of 2^68 words, or anywhere, `get_word_pos`,
`get_stream` and `get_seed`, `next_u32` and `fill_bytes` through a function that takes any `Rng`, `from_rng`, and
`clone` with `==`. A digest of every result is compared. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Twenty-two planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `next_u32` gives the same word twice
- `next_u32` refills one block too late
- `next_u64` puts the second word low
- `fill_bytes` drops the bytes of a short last word
- `seed_from_u64` forgets the increment of PCG32
- `set_word_pos` ignores the word in the block
- `set_stream` keeps the old buffer
- `from_seed` starts in stream 1
- `get_word_pos` forgets the modulus
- `Wide::new` puts the stream's halves the other way
- `Wide::new` forgets the high word of the counter
- `fill_bytes` writes the 8 blocks 4 bytes late
- `fill_bytes` writes the blocks of the buffer that it has used
- `fill_bytes` moves 16 blocks on before it writes 8
- `fill_bytes` counts 127 words for 8 blocks
- `fill_bytes` writes 8 blocks with only 127 words left
- `write_blocks` writes the low half of each block twice
- `write_blocks` writes each high half a byte early
- `clone` forgets the place in the buffer
- `==` forgets the stream
- `try_next_u64` gives one word
- `SeedableRng::from_seed` ignores the seed

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `rand_chacha` 0.10.1, compiled by rustc 1.97 with LTO. It looks for AVX2 when it
runs. The last column lets the rest of the Rust program use AVX2 too, as Rattle always does.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `ChaCha20Rng`, `next_u32`, 1,000 words | 7.53 µs | **4.35 µs** | 4.36 µs |
| `ChaCha20Rng`, `next_u64`, 1,000 numbers | 14.7 µs | **6.85 µs** | 6.86 µs |
| `ChaCha20Rng`, `fill_bytes`, 32 bytes | 61.5 ns | **25.2 ns** | 28.6 ns |
| `ChaCha20Rng`, `fill_bytes`, 1 KiB | **510 ns** | 667 ns | 661 ns |
| `ChaCha20Rng`, `fill_bytes`, 16 KiB | **8.14 µs** | 10.7 µs | 10.6 µs |
| `ChaCha20Rng`, `from_seed` and one word | 273 ns | 176 ns | **118 ns** |
| `ChaCha20Rng`, `set_word_pos` and one word | 257 ns | 167 ns | **164 ns** |
| `ChaCha12Rng`, `next_u32`, 1,000 words | 6.94 µs | **3.37 µs** | 3.38 µs |
| `ChaCha12Rng`, `next_u64`, 1,000 numbers | 13.0 µs | 4.88 µs | **4.88 µs** |
| `ChaCha12Rng`, `fill_bytes`, 32 bytes | 55.8 ns | **16.9 ns** | 21.5 ns |
| `ChaCha12Rng`, `fill_bytes`, 1 KiB | **340 ns** | 415 ns | 408 ns |
| `ChaCha12Rng`, `fill_bytes`, 16 KiB | **5.41 µs** | 6.69 µs | 6.53 µs |
| `ChaCha12Rng`, `from_seed` and one word | 182 ns | 113 ns | **68.8 ns** |
| `ChaCha12Rng`, `set_word_pos` and one word | 167 ns | 104 ns | **101 ns** |
| `ChaCha8Rng`, `next_u32`, 1,000 words | 6.61 µs | **2.88 µs** | 2.89 µs |
| `ChaCha8Rng`, `next_u64`, 1,000 numbers | 12.6 µs | **3.91 µs** | 4.33 µs |
| `ChaCha8Rng`, `fill_bytes`, 32 bytes | 52.6 ns | **12.4 ns** | 18.0 ns |
| `ChaCha8Rng`, `fill_bytes`, 1 KiB | **251 ns** | 289 ns | 282 ns |
| `ChaCha8Rng`, `fill_bytes`, 16 KiB | **3.99 µs** | 4.66 µs | 4.53 µs |
| `ChaCha8Rng`, `from_seed` and one word | 137 ns | 81.8 ns | **44.1 ns** |
| `ChaCha8Rng`, `set_word_pos` and one word | 122 ns | 72.2 ns | **70.1 ns** |

`next_u32` and `next_u64` are timed for 1,000 calls in a row. Here eight blocks are made at a time with AVX2 vectors,
as chacha20-rattle has them, and `fill_bytes` writes them straight into its argument; the crate makes four at a time
into its buffer. One word at a time is slower here, since the buffer holds the 8 blocks side by side and each word is
picked out of them. These are the best of 5 runs of 9 each on a shared cloud machine (Intel Xeon at 2.2 GHz), while
its load fell from 23 to 8 of its 32 cores, so small differences mean little. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I use it for keys and secrets?

Not yet. Seed it with 32 bytes from the operating system, never with `seed_from_u64`, whose seed has only 64 bits. And
this code has had no audit, and nothing proves anything about timing.

### Why the same numbers as the crate?

So that a simulation or a test that was seeded in Rust gives the same results here. The tests check it, the contracts
don't: they speak of ChaCha, which the crate also follows.

### What happens at the end of a stream?

After 2^68 words, the stream starts again at word 0, as in the crate. `get_word_pos` counts modulo 2^68.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `rand_chacha` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //rand_chacha:rand_chacha.dev` is faster than a build and lists
the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/rand_chacha-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

rand_chacha-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

ChaCha is by Daniel J. Bernstein, and PCG by Melissa O'Neill. The interface follows
[`rand_chacha`](https://github.com/rust-random/rand/tree/master/rand_chacha) and
[`rand_core`](https://github.com/rust-random/rand/tree/master/rand_core), copyright the Developers of the Rand project
and The Rust Project Developers, which are under the MIT or Apache-2.0 license, as you choose. The package `chacha20`
comes from
[chacha20-rattle](https://github.com/jiayaoqijia/chacha20-rattle/tree/288cc4bf2f41279cfc2f8fa718a7e54530a24894).
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
