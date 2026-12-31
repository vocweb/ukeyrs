//! 標準コーパスを実行して二集合の golden レポートを出力します。
//! Chạy bộ chuẩn và xuất báo cáo golden cho hai tập đối chiếu.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use unikey_testkit::{
    GoldenReport, SetReport, load_fixture, load_fixtures_dir, report_to_json, run_corpus,
    verify_m0_manifest,
};

struct Args {
    fixtures: PathBuf,
    out: Option<PathBuf>,
}

fn parse_args() -> Result<Args, String> {
    let mut fixtures = None;
    let mut out = None;
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--fixtures" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for --fixtures".to_string())?;
                fixtures = Some(PathBuf::from(value));
            }
            "--out" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for --out".to_string())?;
                out = Some(PathBuf::from(value));
            }
            other => return Err(format!("unknown argument `{other}`")),
        }
    }
    let fixtures = fixtures.ok_or_else(|| "missing --fixtures".to_string())?;
    Ok(Args { fixtures, out })
}

fn merge_reports(first: &mut GoldenReport, next: GoldenReport) {
    first.total_cases += next.total_cases;
    first.steps_checked += next.steps_checked;
    first.keys_executed += next.keys_executed;
    merge_set(&mut first.compat, next.compat);
    merge_set(&mut first.intentional, next.intentional);
    for (group, report) in next.by_group {
        let entry = first.by_group.entry(group).or_default();
        entry.total += report.total;
        entry.passed += report.passed;
        entry.compat += report.compat;
        entry.compat_passed += report.compat_passed;
        entry.intentional += report.intentional;
        entry.intentional_passed += report.intentional_passed;
    }
    for (method, count) in next.by_method {
        *first.by_method.entry(method).or_insert(0) += count;
    }
    first.failed_cases.extend(next.failed_cases);
}

fn merge_set(target: &mut SetReport, next: SetReport) {
    target.total += next.total;
    target.passed += next.passed;
    target.failed += next.failed;
    target.ratio = if target.total == 0 {
        None
    } else {
        Some(target.passed as f64 / target.total as f64)
    };
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(args) => args,
        Err(err) => {
            eprintln!("golden: {err}");
            return ExitCode::FAILURE;
        }
    };
    let corpora = if args.fixtures.is_dir() {
        match load_fixtures_dir(&args.fixtures) {
            Ok(corpora) => corpora,
            Err(err) => {
                eprintln!("golden: {err}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        match load_fixture(&args.fixtures) {
            Ok(corpus) => vec![corpus],
            Err(err) => {
                eprintln!("golden: {err}");
                return ExitCode::FAILURE;
            }
        }
    };
    let mut combined: Option<GoldenReport> = None;
    for corpus in &corpora {
        if let Err(err) = verify_m0_manifest(corpus) {
            eprintln!("golden: manifest error: {err}");
            return ExitCode::FAILURE;
        }
        let report = run_corpus(corpus);
        match &mut combined {
            Some(existing) => merge_reports(existing, report),
            None => combined = Some(report),
        }
    }
    let Some(report) = combined else {
        eprintln!("golden: no corpus loaded");
        return ExitCode::FAILURE;
    };
    let json = report_to_json(&report);
    if let Some(out) = &args.out {
        if let Some(parent) = out.parent()
            && let Err(err) = fs::create_dir_all(parent)
        {
            eprintln!("golden: create output dir: {err}");
            return ExitCode::FAILURE;
        }
        let text = match serde_json::to_string_pretty(&json) {
            Ok(text) => text,
            Err(err) => {
                eprintln!("golden: serialize report: {err}");
                return ExitCode::FAILURE;
            }
        };
        if let Err(err) = fs::write(out, format!("{text}\n")) {
            eprintln!("golden: write report: {err}");
            return ExitCode::FAILURE;
        }
    }
    println!(
        "golden total={} compat={}/{} intentional={}/{} failed_cases={} steps={} keys={} input_sha256={} expected_sha256={}",
        report.total_cases,
        report.compat.passed,
        report.compat.total,
        report.intentional.passed,
        report.intentional.total,
        report.failed_cases.len(),
        report.steps_checked,
        report.keys_executed,
        report.corpus_input_sha256,
        report.corpus_expected_sha256
    );
    if report.is_success() {
        ExitCode::SUCCESS
    } else {
        for failed in report.failed_cases.iter().take(10) {
            eprintln!(
                "failed {} expected={:?} actual={:?} step={:?}",
                failed.id, failed.expected, failed.actual, failed.step_index
            );
        }
        ExitCode::FAILURE
    }
}
