//! Thin honest-core chain record for a Tier-0 spectrum.
//!
//! Lexical math does not depend on this module. receipt-ledger and
//! determinism-cert are not composed in 0.1.0.

use crate::tier0::Spectrum;
use alloc::string::String;
use alloc::vec::Vec;
use honest_core::{Anchor, Chain, Digest, Fault, Outcome, Verifier};

/// Domain separation for spectro-core 0.1.0 records.
pub const DOMAIN: &[u8] = b"spectro-core/v0";

/// One stored row plus the head after appending it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredRow {
    /// Canonical row bytes.
    pub bytes: Vec<u8>,
    /// Chain head after this row.
    pub head: Digest,
}

/// A spectrum written as a hash chain.
#[derive(Clone, Debug)]
pub struct Record {
    /// Genesis bytes (the prompt).
    pub genesis: Vec<u8>,
    /// Rows: each voice, then the spectrum summary.
    pub rows: Vec<StoredRow>,
    /// Anchor a third party reads out of band.
    pub anchor: Anchor,
}

fn summary_bytes(spectrum: &Spectrum) -> Vec<u8> {
    let mut s = String::new();
    s.push_str("tier=");
    s.push_str(&alloc::format!("{}", spectrum.tier));
    s.push_str(";accord=");
    s.push_str(&spectrum.accord_2dp());
    s.push_str(";pairs=");
    s.push_str(&alloc::format!("{}", spectrum.pair_count));
    s.push_str(";mismatch=");
    s.push_str(&alloc::format!(
        "{}/{}",
        spectrum.mismatch_count,
        spectrum.pair_count
    ));
    s.push_str(";label=");
    s.push_str(spectrum.label.label());
    s.push_str(";admission=");
    s.push_str(spectrum.admission.code());
    s.into_bytes()
}

/// Write prompt, voices, and the Tier-0 summary onto an honest-core chain.
pub fn record_spectrum(prompt: &str, voices: &[&str], spectrum: &Spectrum) -> Record {
    let genesis = prompt.as_bytes().to_vec();
    let mut chain = Chain::new(DOMAIN, &genesis);
    let mut rows = Vec::new();
    for v in voices {
        let bytes = v.as_bytes().to_vec();
        let head = chain.append(bytes.as_slice());
        rows.push(StoredRow { bytes, head });
    }
    let summary = summary_bytes(spectrum);
    let head = chain.append(summary.as_slice());
    rows.push(StoredRow {
        bytes: summary,
        head,
    });
    Record {
        genesis,
        rows,
        anchor: chain.anchor(),
    }
}

/// Recompute the chain. With the honest anchor, a flipped bit fails.
pub fn verify_record(record: &Record, anchor: Option<&Anchor>) -> Result<Outcome, Fault> {
    let mut v = Verifier::new(DOMAIN, &record.genesis, anchor)?;
    for row in &record.rows {
        v.push(row.bytes.as_slice(), Some(&row.head), true)?;
    }
    v.finish()
}
