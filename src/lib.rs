//! # spectro-core
//!
//! Tier-0 lexical analyzer for N free-text answers to one prompt.
//!
//! The headline number is **accord**: mean pairwise content-token Jaccard
//! after the prompt's own tokens and numbers are masked. Exact-value
//! mismatch is a separate flag. The crate reports its tier (`0`) and never
//! claims a contradiction.
//!
//! `no_std` + `alloc`. `#![forbid(unsafe_code)]`. The only dependency is
//! honest-core 0.1.4, used for [`Admission`] and the record chain.
//!
//! ```
//! use spectro_core::{analyze, fixtures::CASE_E};
//!
//! let spectrum = analyze(CASE_E.prompt, &CASE_E.voices);
//! assert_eq!(spectrum.tier, 0);
//! assert_eq!(spectrum.accord_2dp(), "1.00");
//! assert_eq!(spectrum.mismatch_count, 0);
//! assert_eq!(spectrum.pair_count, 6);
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

#[cfg(doctest)]
extern crate std;

pub mod fixtures;
pub mod record;
pub mod tier0;
pub mod tokens;

pub use honest_core::{Admission, Outcome, Verdict};
pub use record::{record_spectrum, verify_record, Record, DOMAIN};
pub use tier0::{analyze, Diagnostic, Pair, Spectrum, SpectrumLabel, TIER};
pub use tokens::tokens;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
