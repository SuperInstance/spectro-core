# spectro-core

You have several models answering the same question. You want to know
whether they actually agree, or whether they only repeated the question.

This crate is the cheap first pass. It reads the answers as words and
numbers, throws away the words that came from the question, and scores
how much of the remaining wording the answers share. That score is called
**accord**. It is not a confidence that anyone is right.

It also checks exact values: the numbers, and the capitalized names that
were not already in the question. If one answer says Canberra and another
says Sydney, that pair is marked as a value mismatch. The crate will not
call that a contradiction. A lexical pass cannot honestly make that claim.

The crate always says which tier produced the numbers. This release is
tier 0.

## What it will not do

Four paraphrases of one claim can share almost no words. Tier 0 then
reports accord 0.00, the same number it reports for four opposite answers
that echo the question. The report says the tier is too coarse to tell
those two cases apart. That false divergence is left in the open.

## Use

```rust
use spectro_core::{analyze, fixtures::{CASE_B, CASE_E, CASE_E_PRIME}};

let opposite = analyze(CASE_B.prompt, &CASE_B.voices);
assert_eq!(opposite.tier, 0);
assert_eq!(opposite.accord_2dp(), "0.00");
assert_eq!(opposite.mismatch_count, 0);
assert_eq!(opposite.pair_count, 6);

let same_number = analyze(CASE_E.prompt, &CASE_E.voices);
assert_eq!(same_number.accord_2dp(), "1.00");
assert_eq!(same_number.mismatch_count, 0);

let one_dissenter = analyze(CASE_E_PRIME.prompt, &CASE_E_PRIME.voices);
assert_eq!(one_dissenter.accord_2dp(), "0.67");
assert_eq!(one_dissenter.mismatch_count, 3);
assert_eq!(one_dissenter.pair_count, 6);
```

`analyze` returns the pairwise table, the value set of each voice, a
cluster list, and an honest-core admission. A mixed value split is a
partial admission: some pairs corroborate, some pairs name different
values.

## Record

`record_spectrum` writes the prompt, the voices, and the summary onto an
honest-core hash chain. `verify_record` recomputes the chain. A flipped
bit fails verification. This release does not wrap that chain in
receipt-ledger or determinism-cert.

## Limits of this release

- Input is tokenized without NFKC composition. The published goldens are
  ASCII, where NFKC would not change the text.
- Independence weighting, embeddings, and entailment are later tiers.
- `no_std` + `alloc`. Unsafe code is forbidden.

License: MIT OR Apache-2.0.
