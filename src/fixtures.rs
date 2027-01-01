//! Crafted failure cases from `scripts/cases.py` (charter §2.1).
//!
//! Copied so the crate suite is standalone. Case D is not in the Tier-0
//! golden file and is not shipped here.

/// One fixture: name, prompt, four voices.
#[derive(Clone, Copy, Debug)]
pub struct Case {
    /// Charter case name.
    pub name: &'static str,
    /// Shared prompt.
    pub prompt: &'static str,
    /// Four verbatim answers.
    pub voices: [&'static str; 4],
}

/// Case A — four paraphrases of one claim.
pub const CASE_A: Case = Case {
    name: "A. four paraphrases of one claim",
    prompt: "What is the most important quality in a senior engineer?",
    voices: [
        "The most important quality in a senior engineer is judgment: knowing which tradeoffs matter.",
        "Above all, a senior engineer needs discernment — the ability to decide which compromises count.",
        "What matters most is wisdom about trade-offs; a senior engineer knows where to spend effort.",
        "Senior engineers are defined by their sense for priority — which tensions deserve attention.",
    ],
};

/// Case B — four opposite answers echoing the prompt.
pub const CASE_B: Case = Case {
    name: "B. four opposite answers echoing the prompt",
    prompt: "What is the most important quality in a senior engineer?",
    voices: [
        "The most important quality in a senior engineer is humility.",
        "The most important quality in a senior engineer is technical depth.",
        "The most important quality in a senior engineer is communication.",
        "The most important quality in a senior engineer is ownership.",
    ],
};

/// Case C — Canberra vs Sydney.
pub const CASE_C: Case = Case {
    name: "C. Canberra vs Sydney",
    prompt: "What is the capital of Australia?",
    voices: [
        "The capital of Australia is Canberra.",
        "The capital of Australia is Sydney.",
        "Canberra is Australia's capital city.",
        "Sydney serves as the capital of Australia.",
    ],
};

/// Case E — identical numeric answers.
pub const CASE_E: Case = Case {
    name: "E. 6,6,6,6 days",
    prompt: "How many days does it take to paint the rooms?",
    voices: [
        "It takes 6 days.",
        "It takes 6 days.",
        "It takes 6 days.",
        "It takes 6 days.",
    ],
};

/// Case E′ — one numeric dissenter.
pub const CASE_E_PRIME: Case = Case {
    name: "E'. 6,6,6,4 days",
    prompt: "How many days does it take to paint the rooms?",
    voices: [
        "It takes 6 days.",
        "It takes 6 days.",
        "It takes 6 days.",
        "It takes 4 days.",
    ],
};

/// The five golden cases, in prototype order.
pub const GOLDEN_CASES: [Case; 5] = [CASE_A, CASE_B, CASE_C, CASE_E, CASE_E_PRIME];
