# PRE-REGISTRATION — spectro-core 0.1.0

Frozen before the first `cargo test`. Kills below are not re-tuned after any run.
A kill that fails stays a failed kill. Negatives are deliverables.

## Start point

- Crate: new `spectro-core` 0.1.0. crates.io `spectro-core` HTTP 404 on 2027-01-01T05:06:09Z. crates.io `spectro` remains 0.4.2 (OTLP); that name is not used.
- Source of truth: refined charter `SPECTRO_CHARTER.md` (519 lines), `scripts/cases.py`, `scripts/spike_tier0.py`, `evidence/spike_tier0_output.txt`.
- Python prototype re-run on this box before the freeze reproduced the goldens: A 0.00; B 0.00; C 0.17 with 4/6 value-mismatch pairs; E 1.00 vs E′ 0.67 with 3/6 mismatches.
- Worktree: `/home/proart/tmp/wt-grok2-spectro-core` on branch `grok/grok2-spectro-core-20270101` from main `f35dae201f97d106bdfaaf57be2481d4b9918ff9`.
- Local calendar date at freeze is 20261231; UTC date is 2027-01-01. Branch suffix is `20270101` to match the charter date and the prior 2027-01-01 wave. Disclosed.
- Composed organ, verified live: `honest-core` 0.1.4, rust-version 1.70, `Admission::PartiallyAdmitted` present. Pin `=0.1.4`.
- Not composed in 0.1.0: `receipt-ledger` (live max 0.2.2, rust-version 1.70) and `determinism-cert` (live max 0.2.0, rust-version 1.75). Lexical math stays self-contained. MSRV stays 1.70.

## Consult that changed the freeze

Claude Haiku 4.5 and Gemini 3.5 Flash were asked the A/B verdict, the C/E′ mapping, the record layer, NFKC, and alloc. They agreed on A/B and disagreed on C/E′ and alloc.

Agreed and frozen:

- Cases A and B map to `honest_core::Verdict::Inconclusive`. honest-core `Refusal` is a closed set and is not extended. spectro-core carries its own diagnostic (`TierTooCoarse`).
- NFKC tables are not shipped in 0.1.0. Goldens are ASCII. Disclosure is required. Unicode letters still tokenize via `char::is_alphabetic`; full NFKC stays `[design]`.

Disagreed:

- Haiku mapped C and E′ to `Refuse(Inconsistent)`. Gemini mapped them to `Inconclusive` because Tier 0 must not claim contradiction.
- Haiku recommended `no_std` + alloc. Gemini recommended `no_std` no-alloc.
- Both recommended omitting the record layer. Haiku incorrectly stated that receipt-ledger requires rustc 1.75; live receipt-ledger 0.2.2 is rust-version 1.70. determinism-cert 0.2.0 is rust-version 1.75.

Frozen choices owned by this lane:

- C and E′ are **not** `Refuse(Inconsistent)`. Mapping a value mismatch onto `Inconsistent` would claim contradiction by another name. Frozen: `Admission::PartiallyAdmitted` when at least one corroborating pair and at least one value-mismatch pair exist; diagnostic `ValueMismatch` / opposition candidate; the public report never prints `contradiction`. `why` is `Refusal::Evidence` (the mismatched pairs are not corroborated).
- `no_std` + `alloc`. Charter architecture is `no_std` + alloc. Token sets need owned strings. MCU no-alloc stays `[design]`.
- A thin honest-core `Chain` record **is** in 0.1.0, against both consults' omit recommendation. Charter P0 lists a chain record and `verify` catching a flipped bit. honest-core 0.1.4 already ships `Chain`/`Verifier` with no extra dependency and no MSRV bump. receipt-ledger and determinism-cert stay out. Lexical math does not depend on the record module.

## Scope frozen

1. Port of `spike_tier0.py`: NFKC skipped (ASCII identity), lowercase, Unicode-letter words of length ≥ 2, ASCII numbers `\d+(?:\.\d+)?`, stopword removal, echo masking of the prompt's content tokens and numbers, value sets of numbers plus capitalized ASCII entities not in the prompt, pairwise content Jaccard, accord = mean pairwise Jaccard, empty union → 0.0.
2. Fixtures from `cases.py` ship in the crate so the suite is standalone.
3. Tier self-report: every spectrum carries `tier = 0`.
4. Headline number is **accord**, never confidence.
5. `#![forbid(unsafe_code)]`. Zero third-party deps. One estate dep: honest-core 0.1.4.
6. README outsider voice, compiling as a doctest. LICENSE-MIT + LICENSE-APACHE. `exclude = ["target"]`.
7. Independence weighting, embeddings, NLI, CLI, Python bind: out of 0.1.0, labelled `[design]`.

## Pair classes (frozen)

For each unordered voice pair:

- **value-mismatch**: value sets differ.
- **corroborating**: value sets equal and Jaccard > 0.
- **silent**: value sets equal and Jaccard == 0.

## Verdict mapping (frozen)

| Case | Frozen ensemble admission | Diagnostic |
|---|---|---|
| fewer than 2 voices | `Decided(CouldNotLook)` | `TooFewVoices` |
| A, B (all pairs silent) | `Decided(Inconclusive)` | `TierTooCoarse` |
| C, E′ (corroborating > 0 and mismatch > 0) | `PartiallyAdmitted` | `ValueMismatch` |
| E (every pair corroborating) | `Decided(Accept)` — lexical accord, not truth | none |
| mismatch > 0 and corroborating == 0 | `Decided(Inconclusive)` | `ValueMismatch` |

`Accept` means the Tier-0 agreement check passed. It does not mean the answer is true.

## Goldens (frozen, two-decimal print)

From `evidence/spike_tier0_output.txt`, reproduced by the Python prototype on this box:

| Case | accord | value-mismatch pairs | notes |
|---|---|---|---|
| A | 0.00 | 0/6 | false divergence Tier 0 cannot avoid; report honestly |
| B | 0.00 | 0/6 | v0.1 wrongly read 1.00 |
| C | 0.17 | 4/6 | the four Canberra↔Sydney pairs |
| E | 1.00 | 0/6 | |
| E′ | 0.67 | 3/6 | |

Pairwise Jaccard printed to two decimals must match the prototype lines.

## Kills (frozen)

### K1 — case B accord is 0.00

- Procedure: analyze fixture B.
- Pass: accord prints `0.00`; value-mismatch `0/6`; admission is `Inconclusive`; diagnostic `TierTooCoarse`.
- Denominator: 1 case; 6/6 pairs.

### K2 — E / E′ separation

- Procedure: analyze fixtures E and E′.
- Pass: E accord `1.00` with `0/6` mismatches; E′ accord `0.67` with `3/6` mismatches.
- Denominator: 2 cases; 6/6 pairs each.

### K3 — case C flags exactly the four cross pairs

- Procedure: analyze fixture C.
- Pass: value-mismatch `4/6`; the mismatch pairs are exactly (0,1), (0,3), (1,2), (2,3); accord prints `0.17`.
- Denominator: 6 pairs.

### K4 — case A stays 0.00 (honest negative)

- Procedure: analyze fixture A.
- Pass: accord prints `0.00`; value-mismatch `0/6`; diagnostic `TierTooCoarse`. Not tuned away.
- Denominator: 1 case; 6/6 pairs.

### K5 — Tier 0 never claims contradiction

- Procedure: format the public report for A, B, C, E, E′.
- Pass: 0/5 reports contain the substring `contradiction` (ASCII case-insensitive). C and E′ reports contain `value-mismatch` or `opposition candidate`.
- Denominator: 5 reports.

### K6 — tier self-report

- Procedure: every fixture spectrum.
- Pass: `tier == 0` on 5/5 cases.
- Denominator: 5 cases.

### K7 — two-number law

- Procedure: every printed rate in the golden test output and RESULTS.md.
- Pass: each rate carries its denominator (`n/d` or `accord` with `pairs=d`).
- Denominator: the printed rates in that run.

### K8 — flipped bit is named

- Procedure: build a chain record for fixture E, flip one bit in one row, verify against the honest anchor.
- Pass: verify fails and names a record index. Unflipped verify passes.
- Denominator: 1 honest verify + 1 flipped verify.

### K9 — tokenizer keeps numbers

- Procedure: tokens of `It takes 6 days.`
- Pass: the token list contains `6`. Denominator: 1 string.

## Thresholds that are not kills

Charter §5.8 Tier-0: E/E′ 1.00 vs 0.67 and case B at 0.00. Those are K1 and K2. Case A 0.00 is K4, an honest negative, not a threshold to beat.

## After the freeze

No threshold, mapping, or golden is edited to make a run pass. A miss is recorded in RESULTS.md with its denominator.
