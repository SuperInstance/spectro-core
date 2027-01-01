//! Reproduce the Python Tier-0 prototype goldens exactly.

use spectro_core::fixtures::{CASE_A, CASE_B, CASE_C, CASE_E, CASE_E_PRIME, GOLDEN_CASES};
use spectro_core::{analyze, Diagnostic, SpectrumLabel};

fn pair_line(s: &spectro_core::Spectrum) -> String {
    s.pairs
        .iter()
        .map(|p| format!("M{}~M{}={:.2}", p.i + 1, p.j + 1, p.jaccard))
        .collect::<Vec<_>>()
        .join("  ")
}

#[test]
fn golden_a_false_divergence_stays_zero() {
    let s = analyze(CASE_A.prompt, &CASE_A.voices);
    println!(
        "A accord={} pairs={} value-mismatch pairs={}/{}",
        s.accord_2dp(),
        s.pair_count,
        s.mismatch_count,
        s.pair_count
    );
    assert_eq!(s.tier, 0);
    assert_eq!(s.accord_2dp(), "0.00");
    assert_eq!(s.mismatch_count, 0);
    assert_eq!(s.pair_count, 6);
    assert_eq!(s.diagnostic, Diagnostic::TierTooCoarse);
    assert_eq!(
        pair_line(&s),
        "M1~M2=0.00  M1~M3=0.00  M1~M4=0.00  M2~M3=0.00  M2~M4=0.00  M3~M4=0.00"
    );
}

#[test]
fn golden_b_echo_opposition_accord_zero() {
    let s = analyze(CASE_B.prompt, &CASE_B.voices);
    println!(
        "B accord={} pairs={} value-mismatch pairs={}/{}",
        s.accord_2dp(),
        s.pair_count,
        s.mismatch_count,
        s.pair_count
    );
    assert_eq!(s.accord_2dp(), "0.00");
    assert_eq!(s.mismatch_count, 0);
    assert_eq!(s.pair_count, 6);
    assert_eq!(s.diagnostic, Diagnostic::TierTooCoarse);
    assert_eq!(
        pair_line(&s),
        "M1~M2=0.00  M1~M3=0.00  M1~M4=0.00  M2~M3=0.00  M2~M4=0.00  M3~M4=0.00"
    );
}

#[test]
fn golden_c_four_of_six_canberra_sydney_pairs() {
    let s = analyze(CASE_C.prompt, &CASE_C.voices);
    println!(
        "C accord={} pairs={} value-mismatch pairs={}/{}",
        s.accord_2dp(),
        s.pair_count,
        s.mismatch_count,
        s.pair_count
    );
    assert_eq!(s.accord_2dp(), "0.17");
    assert_eq!(s.mismatch_count, 4);
    assert_eq!(s.pair_count, 6);
    let flagged: Vec<(usize, usize)> = s
        .pairs
        .iter()
        .filter(|p| p.value_mismatch)
        .map(|p| (p.i, p.j))
        .collect();
    assert_eq!(flagged, vec![(0, 1), (0, 3), (1, 2), (2, 3)]);
    assert_eq!(
        pair_line(&s),
        "M1~M2=0.00  M1~M3=0.50  M1~M4=0.00  M2~M3=0.00  M2~M4=0.50  M3~M4=0.00"
    );
    assert_eq!(s.values[0], vec!["Canberra".to_string()]);
    assert_eq!(s.values[1], vec!["Sydney".to_string()]);
    assert_eq!(s.values[2], vec!["Canberra".to_string()]);
    assert_eq!(s.values[3], vec!["Sydney".to_string()]);
}

#[test]
fn golden_e_and_e_prime_separate() {
    let e = analyze(CASE_E.prompt, &CASE_E.voices);
    let ep = analyze(CASE_E_PRIME.prompt, &CASE_E_PRIME.voices);
    println!(
        "E accord={} pairs={} value-mismatch pairs={}/{}",
        e.accord_2dp(),
        e.pair_count,
        e.mismatch_count,
        e.pair_count
    );
    println!(
        "E' accord={} pairs={} value-mismatch pairs={}/{}",
        ep.accord_2dp(),
        ep.pair_count,
        ep.mismatch_count,
        ep.pair_count
    );
    assert_eq!(e.accord_2dp(), "1.00");
    assert_eq!(e.mismatch_count, 0);
    assert_eq!(e.pair_count, 6);
    assert_eq!(e.label, SpectrumLabel::Converged);
    assert_eq!(ep.accord_2dp(), "0.67");
    assert_eq!(ep.mismatch_count, 3);
    assert_eq!(ep.pair_count, 6);
    assert_eq!(
        pair_line(&e),
        "M1~M2=1.00  M1~M3=1.00  M1~M4=1.00  M2~M3=1.00  M2~M4=1.00  M3~M4=1.00"
    );
    assert_eq!(
        pair_line(&ep),
        "M1~M2=1.00  M1~M3=1.00  M1~M4=0.33  M2~M3=1.00  M2~M4=0.33  M3~M4=0.33"
    );
}

#[test]
fn golden_cases_self_report_tier_zero() {
    let mut n = 0;
    for case in GOLDEN_CASES {
        let s = analyze(case.prompt, &case.voices);
        assert_eq!(s.tier, 0, "{}", case.name);
        n += 1;
    }
    println!("tier_self_report {n}/5");
    assert_eq!(n, 5);
}
