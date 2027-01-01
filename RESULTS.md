# RESULTS — spectro-core 0.1.0

Measured on this box after PRE-REGISTRATION.md was frozen
(sha256 `a0f47f411ab565d2f9524c59627a80f830c54e6e7c3d7291b3454b189f496805`).
Kills were not re-tuned.

## Consult

Claude Haiku 4.5 and Gemini 3.5 Flash were asked the A/B verdict, the C/E′
mapping, the record layer, NFKC, and alloc before the freeze. Both mapped
A/B to `Inconclusive` and left honest-core `Refusal` closed. Haiku mapped
C/E′ to `Refuse(Inconsistent)`; Gemini mapped them to `Inconclusive`. The
freeze took neither: C/E′ are `PartiallyAdmitted` with diagnostic
`ValueMismatch`, never `Refuse(Inconsistent)`. Haiku recommended
`no_std` + alloc; Gemini recommended no-alloc. The freeze took alloc.
Both recommended omitting the record layer. The freeze kept a thin
honest-core `Chain` so P0 `verify` can catch a flipped bit, without
composing receipt-ledger or determinism-cert.

## Golden table vs the Python prototype

Python: `python3 -I scripts/spike_tier0.py` on this box, same fixtures.
Rust: `analyze` on the ported `cases.py` fixtures. Accord printed to two
decimals. Pair denominator is 6/6 on every golden case.

| Case | Python accord | Rust accord | Python mismatch | Rust mismatch | Match |
| --- | --- | --- | --- | --- | --- |
| A paraphrases | 0.00 | 0.00 | 0/6 | 0/6 | 5/5 fields |
| B echo opposition | 0.00 | 0.00 | 0/6 | 0/6 | 5/5 fields |
| C Canberra vs Sydney | 0.17 | 0.17 | 4/6 | 4/6 | 5/5 fields |
| E 6,6,6,6 | 1.00 | 1.00 | 0/6 | 0/6 | 5/5 fields |
| E′ 6,6,6,4 | 0.67 | 0.67 | 3/6 | 3/6 | 5/5 fields |

Pairwise Jaccard lines matched the prototype on 5/5 cases. Case C mismatch
pairs were exactly the four Canberra↔Sydney pairs: (0,1), (0,3), (1,2),
(2,3) — 4/6.

Case A accord 0.00 is the false divergence Tier 0 cannot avoid. It is
reported, not tuned. [measured]

## Kills

| Kill | Result | Denominator |
| --- | --- | --- |
| K1 case B accord 0.00, Inconclusive, tier-too-coarse | pass | 1/1 case; 6/6 pairs |
| K2 E 1.00 vs E′ 0.67 | pass | 2/2 cases; 6/6 pairs each |
| K3 C exactly four cross pairs, accord 0.17 | pass | 4/4 flagged pairs; 6/6 pairs |
| K4 case A stays 0.00 | pass (honest negative) | 1/1 case; 6/6 pairs |
| K5 reports never print `contradiction` | pass | 5/5 reports |
| K6 tier self-report == 0 | pass | 5/5 cases |
| K7 two-number law | pass | every rate in this file and the golden printers carries its denominator |
| K8 flipped bit named | pass | 1/1 honest verify Anchored 5/5 rows; 1/1 flipped verify FAIL seq=1 StoredHead |
| K9 tokenizer keeps `6` | pass | 1/1 string |

Charter §5.8 Tier-0 thresholds: E/E′ 1.00 vs 0.67 met (2/2); case B at 0.00 met (1/1). [measured]

## Gate

| Command | Result |
| --- | --- |
| `cargo test --locked` stable 1.99.1 | 17/17 (5 goldens + 10 kills + 2 doctests) |
| `cargo +1.70.0 test --locked` | 17/17 |
| `cargo +1.101.0 clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |

`Cargo.lock` was generated with `cargo +1.70.0 generate-lockfile` and stayed
format version 3. The lock-aside procedure was not needed. The lockfile is
gitignored in this repo and is not committed.

## What stayed [design]

- Full NFKC composition.
- MCU no-alloc Tier 0.
- Independence weighting, embeddings, NLI.
- receipt-ledger / determinism-cert record wrapping.
- CLI, Python bind, publishing.

## Blast radius

spectro-core is new. crates.io HTTP 404 on 2027-01-01T05:09Z. Direct
consumers in this tree: 0. `spectro` 0.4.2 remains the unrelated OTLP crate
and is not a consumer.
