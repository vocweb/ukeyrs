//! 標準コーパス loader と全体一致のテストです。
//! Kiểm tra bộ nạp bộ chuẩn và khớp toàn bộ bộ ca.

use std::path::PathBuf;

use unikey_testkit::{
    Classification, load_fixture, report_to_json, run_corpus, verify_m0_manifest,
};

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../unikey-core/tests/fixtures/m0-corpus.json")
}

#[test]
fn loads_pinned_m0_corpus_and_matches_manifest() {
    let corpus = load_fixture(&fixture_path()).expect("fixture must load");
    verify_m0_manifest(&corpus).expect("manifest must match");
    assert_eq!(corpus.cases.len(), 1779);
    assert_eq!(corpus.by_group.len(), 14);
    assert_eq!(corpus.by_method.get("telex"), Some(&901));
    assert_eq!(corpus.by_method.get("vni"), Some(&878));
    assert_eq!(corpus.intentional_count, 0);
    assert!(
        corpus
            .cases
            .iter()
            .all(|case| case.classification == Classification::Compat)
    );
}

#[test]
fn rust_core_matches_every_m0_case_step_and_final() {
    let corpus = load_fixture(&fixture_path()).expect("fixture must load");
    verify_m0_manifest(&corpus).expect("manifest must match");
    let report = run_corpus(&corpus);
    let json = report_to_json(&report);
    assert!(
        report.is_success(),
        "failed cases: {}; report: {}",
        report.failed_cases.len(),
        serde_json::to_string_pretty(&json).unwrap_or_default()
    );
    assert_eq!(report.compat.total, 1779);
    assert_eq!(report.compat.passed, 1779);
    assert_eq!(report.compat.failed, 0);
    assert_eq!(report.intentional.total, 0);
    assert_eq!(report.intentional.passed, 0);
    assert_eq!(report.intentional.ratio, None);
    assert_eq!(
        report.steps_checked,
        corpus.cases.iter().map(|c| c.steps.len()).sum::<usize>()
    );
}
