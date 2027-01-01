//! Pre-registered kills. Thresholds are frozen in PRE-REGISTRATION.md.

use spectro_core::fixtures::{CASE_A, CASE_B, CASE_C, CASE_E, CASE_E_PRIME, GOLDEN_CASES};
use spectro_core::record::{record_spectrum, verify_record};
use spectro_core::tokens::tokens;
use spectro_core::{analyze, Admission, Diagnostic, Outcome, Verdict};

#[test]
fn k1_case_b_accord_is_zero() {
    let s = analyze(CASE_B.prompt, &CASE_B.voices);
    println!(
        "K1 B accord={} value-mismatch {}/{} admission={}",
        s.accord_2dp(),
        s.mismatch_count,
        s.pair_count,
        s.admission.code()
    );
    assert_eq!(s.accord_2dp(), "0.00");
    assert_eq!(s.mismatch_count, 0);
    assert_eq!(s.pair_count, 6);
    assert_eq!(s.admission, Admission::Decided(Verdict::Inconclusive));
    assert_eq!(s.diagnostic, Diagnostic::TierTooCoarse);
}

#[test]
fn k2_e_versus_e_prime() {
    let e = analyze(CASE_E.prompt, &CASE_E.voices);
    let ep = analyze(CASE_E_PRIME.prompt, &CASE_E_PRIME.voices);
    println!(
        "K2 E accord={} mismatch {}/{} ; E' accord={} mismatch {}/{}",
        e.accord_2dp(),
        e.mismatch_count,
        e.pair_count,
        ep.accord_2dp(),
        ep.mismatch_count,
        ep.pair_count
    );
    assert_eq!(e.accord_2dp(), "1.00");
    assert_eq!(e.mismatch_count, 0);
    assert_eq!(ep.accord_2dp(), "0.67");
    assert_eq!(ep.mismatch_count, 3);
    assert_eq!(ep.pair_count, 6);
}

#[test]
fn k3_case_c_exactly_four_cross_pairs() {
    let s = analyze(CASE_C.prompt, &CASE_C.voices);
    let flagged: Vec<(usize, usize)> = s
        .pairs
        .iter()
        .filter(|p| p.value_mismatch)
        .map(|p| (p.i, p.j))
        .collect();
    println!(
        "K3 C mismatch {}/{} flagged={:?}",
        s.mismatch_count, s.pair_count, flagged
    );
    assert_eq!(s.mismatch_count, 4);
    assert_eq!(s.pair_count, 6);
    assert_eq!(flagged, vec![(0, 1), (0, 3), (1, 2), (2, 3)]);
    assert_eq!(s.accord_2dp(), "0.17");
    match s.admission {
        Admission::PartiallyAdmitted { .. } => {}
        other => panic!("C must be PartiallyAdmitted, got {other:?}"),
    }
}

#[test]
fn k4_case_a_honest_zero() {
    let s = analyze(CASE_A.prompt, &CASE_A.voices);
    println!(
        "K4 A accord={} mismatch {}/{} diagnostic={}",
        s.accord_2dp(),
        s.mismatch_count,
        s.pair_count,
        s.diagnostic.label()
    );
    assert_eq!(s.accord_2dp(), "0.00");
    assert_eq!(s.mismatch_count, 0);
    assert_eq!(s.pair_count, 6);
    assert_eq!(s.diagnostic, Diagnostic::TierTooCoarse);
}

#[test]
fn k5_reports_never_claim_contradiction() {
    let mut clean = 0;
    for case in GOLDEN_CASES {
        let s = analyze(case.prompt, &case.voices);
        let report = s.report();
        let lower = report.to_ascii_lowercase();
        assert!(
            !lower.contains("contradiction"),
            "{} report claimed contradiction: {report}",
            case.name
        );
        if s.diagnostic == Diagnostic::ValueMismatch {
            assert!(
                lower.contains("value-mismatch") || lower.contains("opposition candidate"),
                "{} missing value-mismatch language: {report}",
                case.name
            );
        }
        clean += 1;
        println!("K5 {} report_ok 1/1", case.name);
    }
    println!("K5 contradiction-free reports {clean}/5");
    assert_eq!(clean, 5);
}

#[test]
fn k6_tier_self_report() {
    let mut n = 0;
    for case in GOLDEN_CASES {
        assert_eq!(analyze(case.prompt, &case.voices).tier, 0);
        n += 1;
    }
    println!("K6 tier==0 {n}/5");
    assert_eq!(n, 5);
}

#[test]
fn k8_flipped_bit_is_named() {
    let s = analyze(CASE_E.prompt, &CASE_E.voices);
    let rec = record_spectrum(CASE_E.prompt, &CASE_E.voices, &s);
    let honest = verify_record(&rec, Some(&rec.anchor)).expect("honest verify");
    match honest {
        Outcome::Anchored { records } => {
            println!(
                "K8 honest verify Anchored records={records}/{}",
                rec.rows.len()
            );
            assert_eq!(records as usize, rec.rows.len());
        }
        other => panic!("expected Anchored, got {other:?}"),
    }

    let mut flipped = rec.clone();
    flipped.rows[0].bytes[0] ^= 0x01;
    let err = verify_record(&flipped, Some(&flipped.anchor)).expect_err("flip must fail");
    println!("K8 flipped verify FAIL seq={} kind={:?}", err.seq, err.kind);
    assert!(err.seq >= 1);
}

#[test]
fn k9_tokenizer_keeps_numbers() {
    let toks = tokens("It takes 6 days.");
    println!(
        "K9 tokens={toks:?} contains_6={}",
        toks.iter().any(|t| t == "6")
    );
    assert!(toks.iter().any(|t| t == "6"));
}

#[test]
fn echo_mask_drops_prompt_tokens_on_case_b() {
    let s = analyze(CASE_B.prompt, &CASE_B.voices);
    let humility: Vec<_> = s.content[0].iter().cloned().collect();
    println!("B voice1 content={humility:?} denom_voices=4");
    assert_eq!(humility, vec!["humility".to_string()]);
    assert!(!s.content[0].contains("senior"));
    assert!(!s.content[0].contains("engineer"));
}

#[test]
fn too_few_voices_could_not_look() {
    let s = analyze("q", &["only one"]);
    assert_eq!(s.admission, Admission::Decided(Verdict::CouldNotLook));
    assert_eq!(s.pair_count, 0);
    println!("too_few_voices pairs={}/0", s.pair_count);
}
