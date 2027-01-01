//! Tier-0 spectrum: echo mask, Jaccard accord, exact-value mismatch.

use crate::tokens::{ascii_numbers, capitalized_entities, is_stop, prompt_letter_words, tokens};
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use honest_core::{Admission, Cert, Refusal, Value, Verdict};

/// This crate's only shipped tier.
pub const TIER: u8 = 0;

/// Why the ensemble admission is not a full lexical accord.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diagnostic {
    /// No extra diagnostic.
    None,
    /// Tier 0 cannot tell paraphrase from opposition (cases A and B).
    TierTooCoarse,
    /// At least one pair named different exact values.
    ValueMismatch,
    /// Fewer than two voices.
    TooFewVoices,
}

impl Diagnostic {
    /// Stable label for reports.
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::TierTooCoarse => "tier-too-coarse",
            Self::ValueMismatch => "value-mismatch",
            Self::TooFewVoices => "too-few-voices",
        }
    }
}

/// Spectro's own ensemble label. Never `contradiction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpectrumLabel {
    /// Every pair corroborates at Tier 0.
    Converged,
    /// Some pairs corroborate and some name different values.
    SplitOnValues,
    /// Looked; Tier 0 cannot decide, or the split has no corroborating pair.
    Inconclusive,
    /// Could not look: fewer than two voices.
    CouldNotLook,
}

impl SpectrumLabel {
    /// Stable label for reports.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Converged => "CONVERGED",
            Self::SplitOnValues => "SPLIT-ON-VALUES",
            Self::Inconclusive => "INCONCLUSIVE",
            Self::CouldNotLook => "COULD-NOT-LOOK",
        }
    }
}

/// One unordered voice pair.
#[derive(Clone, Debug, PartialEq)]
pub struct Pair {
    /// Left voice index.
    pub i: usize,
    /// Right voice index.
    pub j: usize,
    /// Content-token Jaccard after echo masking.
    pub jaccard: f64,
    /// True when the two value sets differ.
    pub value_mismatch: bool,
}

/// Lexical cluster of voices joined by corroborating pairs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cluster {
    /// Voice indices in this cluster.
    pub voices: Vec<usize>,
}

/// Full Tier-0 reading of one prompt and N voices.
#[derive(Clone, Debug)]
pub struct Spectrum {
    /// Always 0 in this crate.
    pub tier: u8,
    /// Mean pairwise content Jaccard. Headline number. Never "confidence".
    pub accord: f64,
    /// Number of unordered pairs. Denominator for every pair rate.
    pub pair_count: usize,
    /// Pairs whose value sets differ.
    pub mismatch_count: usize,
    /// Pairs with equal values and Jaccard > 0.
    pub corroborating_count: usize,
    /// Pairs with equal values and Jaccard == 0.
    pub silent_count: usize,
    /// Pairwise rows, combinations order.
    pub pairs: Vec<Pair>,
    /// Value set per voice, sorted.
    pub values: Vec<Vec<String>>,
    /// Echo-masked content tokens per voice.
    pub content: Vec<BTreeSet<String>>,
    /// Clusters of corroborating voices.
    pub clusters: Vec<Cluster>,
    /// Ensemble label.
    pub label: SpectrumLabel,
    /// honest-core admission wrapping the four-outcome verdict.
    pub admission: Admission,
    /// Why the admission is not a full accord, if it is not.
    pub diagnostic: Diagnostic,
}

impl Spectrum {
    /// Accord printed to two decimals, matching the prototype.
    pub fn accord_2dp(&self) -> String {
        alloc::format!("{:.2}", self.accord)
    }

    /// Public text report. Must never contain the word contradiction.
    pub fn report(&self) -> String {
        let mut out = String::new();
        out.push_str(&alloc::format!(
            "tier={}  accord={}  pairs={}  value-mismatch pairs={}/{}  corroborating pairs={}/{}  silent pairs={}/{}  label={}  admission={}  diagnostic={}\n",
            self.tier,
            self.accord_2dp(),
            self.pair_count,
            self.mismatch_count,
            self.pair_count,
            self.corroborating_count,
            self.pair_count,
            self.silent_count,
            self.pair_count,
            self.label.label(),
            self.admission.code(),
            self.diagnostic.label(),
        ));
        if self.diagnostic == Diagnostic::ValueMismatch {
            out.push_str("opposition candidate: voices name different exact values\n");
        }
        if self.diagnostic == Diagnostic::TierTooCoarse {
            out.push_str("tier too coarse to tell paraphrase from opposition\n");
        }
        out.push_str("pairwise Jaccard:");
        for p in &self.pairs {
            out.push_str(&alloc::format!(
                "  M{}~M{}={:.2}",
                p.i + 1,
                p.j + 1,
                p.jaccard
            ));
        }
        out.push('\n');
        out
    }
}

/// Value set: numbers plus capitalized entities not in the prompt.
pub fn values(text: &str, prompt: &str) -> BTreeSet<String> {
    let prompt_words: BTreeSet<String> = prompt_letter_words(prompt).into_iter().collect();
    let mut out = BTreeSet::new();
    for n in ascii_numbers(text) {
        out.insert(n);
    }
    for ent in capitalized_entities(text) {
        let low = crate::tokens::lowercase_no_nfkc(&ent);
        if !is_stop(&low) && !prompt_words.contains(&low) {
            out.insert(ent);
        }
    }
    out
}

fn content_set(text: &str, prompt_tokens: &BTreeSet<String>) -> BTreeSet<String> {
    tokens(text)
        .into_iter()
        .filter(|t| !prompt_tokens.contains(t))
        .collect()
}

fn jaccard(a: &BTreeSet<String>, b: &BTreeSet<String>) -> f64 {
    let union = a.union(b).count();
    if union == 0 {
        0.0
    } else {
        a.intersection(b).count() as f64 / union as f64
    }
}

fn clusters_from_pairs(n: usize, pairs: &[Pair]) -> Vec<Cluster> {
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for p in pairs {
        if !p.value_mismatch && p.jaccard > 0.0 {
            let ri = find(&mut parent, p.i);
            let rj = find(&mut parent, p.j);
            if ri != rj {
                parent[rj] = ri;
            }
        }
    }
    let mut groups: alloc::collections::BTreeMap<usize, Vec<usize>> =
        alloc::collections::BTreeMap::new();
    for v in 0..n {
        let r = find(&mut parent, v);
        groups.entry(r).or_default().push(v);
    }
    groups
        .into_values()
        .map(|voices| Cluster { voices })
        .collect()
}

fn decide(
    n: usize,
    pair_count: usize,
    mismatch: usize,
    corroborating: usize,
    silent: usize,
) -> (SpectrumLabel, Admission, Diagnostic) {
    if n < 2 {
        return (
            SpectrumLabel::CouldNotLook,
            Admission::Decided(Verdict::CouldNotLook),
            Diagnostic::TooFewVoices,
        );
    }
    if mismatch > 0 && corroborating > 0 {
        let admitted = Cert::new(
            "spectro-core/corroborating-pairs",
            "pairs",
            Value::int(corroborating as i64),
        );
        let refused = Cert::new(
            "spectro-core/mismatch-pairs",
            "pairs",
            Value::int(mismatch as i64),
        );
        let admission = Admission::partial(admitted, refused, Refusal::Evidence)
            .unwrap_or(Admission::Decided(Verdict::Inconclusive));
        return (
            SpectrumLabel::SplitOnValues,
            admission,
            Diagnostic::ValueMismatch,
        );
    }
    if mismatch > 0 {
        return (
            SpectrumLabel::Inconclusive,
            Admission::Decided(Verdict::Inconclusive),
            Diagnostic::ValueMismatch,
        );
    }
    if corroborating == pair_count && pair_count > 0 {
        return (
            SpectrumLabel::Converged,
            Admission::Decided(Verdict::Accept),
            Diagnostic::None,
        );
    }
    if silent == pair_count {
        return (
            SpectrumLabel::Inconclusive,
            Admission::Decided(Verdict::Inconclusive),
            Diagnostic::TierTooCoarse,
        );
    }
    (
        SpectrumLabel::Inconclusive,
        Admission::Decided(Verdict::Inconclusive),
        Diagnostic::TierTooCoarse,
    )
}

/// Analyze `voices` answering `prompt` at Tier 0.
pub fn analyze(prompt: &str, voices: &[&str]) -> Spectrum {
    let prompt_tokens: BTreeSet<String> = tokens(prompt).into_iter().collect();
    let n = voices.len();
    let content: Vec<BTreeSet<String>> = voices
        .iter()
        .map(|t| content_set(t, &prompt_tokens))
        .collect();
    let value_sets: Vec<BTreeSet<String>> = voices.iter().map(|t| values(t, prompt)).collect();
    let values_sorted: Vec<Vec<String>> = value_sets
        .iter()
        .map(|s| s.iter().cloned().collect())
        .collect();

    let mut pairs = Vec::new();
    if n >= 2 {
        for i in 0..n {
            for j in (i + 1)..n {
                let jac = jaccard(&content[i], &content[j]);
                let mismatch = value_sets[i] != value_sets[j];
                pairs.push(Pair {
                    i,
                    j,
                    jaccard: jac,
                    value_mismatch: mismatch,
                });
            }
        }
    }
    let pair_count = pairs.len();
    let mismatch_count = pairs.iter().filter(|p| p.value_mismatch).count();
    let corroborating_count = pairs
        .iter()
        .filter(|p| !p.value_mismatch && p.jaccard > 0.0)
        .count();
    let silent_count = pairs
        .iter()
        .filter(|p| !p.value_mismatch && p.jaccard == 0.0)
        .count();
    let accord = if pair_count == 0 {
        0.0
    } else {
        pairs.iter().map(|p| p.jaccard).sum::<f64>() / pair_count as f64
    };
    let (label, admission, diagnostic) = decide(
        n,
        pair_count,
        mismatch_count,
        corroborating_count,
        silent_count,
    );
    let clusters = clusters_from_pairs(n, &pairs);
    Spectrum {
        tier: TIER,
        accord,
        pair_count,
        mismatch_count,
        corroborating_count,
        silent_count,
        pairs,
        values: values_sorted,
        content,
        clusters,
        label,
        admission,
        diagnostic,
    }
}
