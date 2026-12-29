//! `FireCraft` verification gates (`cargo run -p xtask -- <gate>`).
//!
//! Gates: `ci [--full]` (everything; `--full` adds the libfuzzer
//! compile check), `aegis [--bless|--report]` (secret/PII scan against the
//! content-keyed baseline; `--bless` rewrites it, `--report` lists the
//! uncovered findings read-only), `layers` (workspace
//! dependency tiers), `wasm`
//! (wasm32 check for pure crates), `corpus` (pinned corpus digests),
//! `golden` (render pins + semantic anchors + CS6 report), `fuzz`
//! (libfuzzer compile check alone), `fuzz-quick` (the stable driver
//! pair from `ci`; the CI pipeline's fuzz job), `panic-hunt` (catalog
//! fuzz
//! campaign), `parity` (rising-only parity floors), `scorecard`
//! (milestone status), `changelog` (release chore: generated
//! CHANGELOG + license/version stamps; `--check` is the release
//! freshness gate and `--cut <version>` freezes the unreleased block
//! into a released section), `stamps` (the git-free
//! license/version stamp checks, for a CI image that ships no git),
//! `stamp <version>` (move every release version stamp together —
//! the workspace, the member manifests, the path dependencies' version
//! requirements, the DEB control file and `Cargo.lock` — its package
//! entries and its dependency references),
//! `reachability` (the shell's
//! share of the command registry, against a rising floor), `climb`
//! (the scoreboard ratchet: measure S2–S8/S12 from the tree and fail
//! when a metric moves the wrong way against the last recorded row),
//! `panel-snapshot` (the CS6 panel inventory, against a committed
//! golden), `dist --manifest` / `dist --verify-manifest` (the
//! machine-readable release manifest and its verification),
//! `dist --provenance` / `dist --verify-provenance` (the in-toto
//! provenance statement that binds every published artifact's digest to
//! the source revision, and its verification).
//! Diagnostics go to stderr; stdout stays clean so output can
//! be piped.

mod aegis;
mod changelog;
mod climb;
mod corpus;
mod coverage;
mod dist;
mod floor;
mod fuzz;
mod golden;
mod hero;
mod iconsurvey;
mod jsonschema;
mod layers;
mod library;
mod panelsnapshot;
mod perf;
mod provenance;
mod reachability;
mod scripts;
mod shortcuts;
mod stamp;
mod status;
mod styles;
#[allow(clippy::module_inception)]
mod svggolden;
mod util;
mod wasm;
mod webgolden;

use std::process::ExitCode;

const USAGE: &str = "usage: cargo run -p xtask -- <ci [--full]|ci-no-fmt [--skip-wasm]|fmt [--check]|aegis [--bless|--report]|coverage [--bless|--measure]|layers|wasm|corpus [--report]|corpus-gen|library-gen|hero-gen|styles-gen|scripts|floor|golden [--bless]|svg-golden [--bless]|svg-roundtrip [--measure]|web-golden [--bless|--measure]|perf [--bless|--measure]|dist --web|--native|--source|--sbom|--manifest|--verify-manifest|--provenance|--verify-provenance|fuzz|fuzz-quick|panic-hunt|reachability [--bless|--list]|climb [--append [rung]|--check]|panel-snapshot [--bless]|parity|scorecard|changelog [--check|--cut <version>]|stamps|stamp <version>>";

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("ci") => run_ci(std::env::args().nth(2).as_deref(), false, false),
        Some("ci-no-fmt") => {
            let args: Vec<String> = std::env::args().skip(2).collect();
            run_ci(
                args.iter()
                    .find(|arg| arg.as_str() == "--full" || arg.as_str() == "full")
                    .map(String::as_str),
                true,
                args.iter().any(|arg| arg == "--skip-wasm"),
            )
        }
        Some("fmt") => finish(
            "fmt",
            format_rust(std::env::args().nth(2).as_deref() == Some("--check")),
        ),
        Some("aegis") => match std::env::args().nth(2).as_deref() {
            Some("--bless") => finish("aegis --bless", aegis::bless()),
            Some("--report") => finish("aegis --report", aegis::report()),
            _ => finish("aegis", aegis::run()),
        },
        Some("toolchain") => finish("toolchain", stamp::toolchain()),
        Some("coverage") => match std::env::args().nth(2).as_deref() {
            Some("--bless") => finish("coverage --bless", coverage::bless()),
            Some("--measure") => finish("coverage --measure", coverage::measure()),
            _ => finish("coverage", coverage::run()),
        },
        Some("layers") => finish("layers", layers::run()),
        Some("wasm") => finish("wasm", wasm::run()),
        Some("corpus") => match std::env::args().nth(2).as_deref() {
            Some("--report") => finish("corpus --report", corpus::report()),
            _ => finish("corpus", corpus::run()),
        },
        Some("corpus-gen") => finish("corpus-gen", corpus::gen_fixtures()),
        Some("floor") => finish("floor", floor::run()),
        Some("reachability") => match std::env::args().nth(2).as_deref() {
            Some("--bless") => finish("reachability --bless", reachability::bless()),
            Some("--list") => finish("reachability --list", reachability::list()),
            _ => finish("reachability", reachability::run()),
        },
        Some("climb") => match std::env::args().nth(2).as_deref() {
            Some("--append") => {
                let rung = std::env::args().nth(3);
                finish("climb --append", climb::append(rung.as_deref()))
            }
            Some("--check") => finish("climb --check", climb::check()),
            Some(rung) => finish("climb", climb::emit(Some(rung))),
            None => finish("climb", climb::emit(None)),
        },
        Some("panel-snapshot") => match std::env::args().nth(2).as_deref() {
            Some("--bless") => finish("panel-snapshot --bless", panelsnapshot::bless()),
            _ => finish("panel-snapshot", panelsnapshot::run()),
        },
        Some("icon-survey") => match std::env::args().nth(2).as_deref() {
            Some("--check") => finish("icon-survey --check", iconsurvey::check()),
            _ => finish("icon-survey", iconsurvey::run()),
        },
        Some("shortcuts") => match std::env::args().nth(2).as_deref() {
            Some("--bless") => finish("shortcuts --bless", shortcuts::bless()),
            _ => finish("shortcuts", shortcuts::run()),
        },
        Some("library-gen") => finish("library-gen", library::run()),
        Some("hero-gen") => finish("hero-gen", hero::run()),
        Some("styles-gen") => finish("styles-gen", styles::run()),
        Some("scripts") => finish("scripts", scripts::run()),
        Some("golden") => match std::env::args().nth(2).as_deref() {
            Some("--bless") => finish("golden --bless", golden::bless()),
            _ => finish("golden", golden::run()),
        },
        Some("svg-golden") => match std::env::args().nth(2).as_deref() {
            Some("--bless") => finish("svg-golden --bless", svggolden::bless()),
            Some("--measure") => finish("svg-golden --measure", svggolden::measure()),
            _ => finish("svg-golden", svggolden::run()),
        },
        Some("svg-roundtrip") => match std::env::args().nth(2).as_deref() {
            Some("--measure") => finish("svg-roundtrip --measure", svggolden::roundtrip_measure()),
            _ => finish("svg-roundtrip", svggolden::roundtrip()),
        },
        Some("web-golden") => match std::env::args().nth(2).as_deref() {
            Some("--bless") => finish("web-golden --bless", webgolden::bless()),
            Some("--measure") => finish("web-golden --measure", webgolden::measure()),
            _ => finish("web-golden", webgolden::run()),
        },
        Some("perf") => match std::env::args().nth(2).as_deref() {
            Some("--bless") => finish("perf --bless", perf::bless()),
            Some("--measure") => finish("perf --measure", perf::measure()),
            _ => finish("perf", perf::run()),
        },
        // Hidden probe verb: `perf` re-execs this binary in a fresh
        // process so the VmHWM it reports is the open path's peak, not
        // the gate's lifetime high-water mark.
        Some("perf-child") => match std::env::args().nth(2) {
            Some(path) => finish("perf-child", perf::child(&path)),
            None => {
                eprintln!("{USAGE}");
                ExitCode::FAILURE
            }
        },
        // Hidden probe verb: `perf-selfexec` reproduces the CI shape
        // where the gate's own binary is replaced underneath the
        // running gate, then runs the memory probe through the same
        // re-exec resolution. See `perf::selfexec`.
        Some("perf-selfexec") => match std::env::args().nth(2) {
            Some(path) => finish("perf-selfexec", perf::selfexec(&path)),
            None => {
                eprintln!("{USAGE}");
                ExitCode::FAILURE
            }
        },
        Some("dist") => match std::env::args().nth(2).as_deref() {
            Some("--web") => finish("dist --web", dist::web()),
            Some("--native") => finish("dist --native", dist::native()),
            Some("--source") => finish("dist --source", dist::source()),
            Some("--sbom") => finish("dist --sbom", dist::sbom()),
            Some("--manifest") => finish("dist --manifest", dist::manifest()),
            Some("--verify-manifest") => finish("dist --verify-manifest", dist::verify_manifest()),
            Some("--provenance") => finish("dist --provenance", provenance::generate()),
            Some("--verify-provenance") => finish("dist --verify-provenance", provenance::verify()),
            _ => {
                eprintln!("{USAGE}");
                ExitCode::FAILURE
            }
        },
        Some("fuzz") => finish("fuzz", fuzz::full()),
        Some("fuzz-quick") => finish("fuzz-quick", fuzz::quick()),
        Some("panic-hunt") => finish("panic-hunt", fuzz::panic_hunt()),
        Some("parity") => finish("parity", status::parity()),
        Some("scorecard") => finish("scorecard", status::scorecard()),
        // `changelog` regenerates the committed changelog from the log
        // and verifies the release stamps. `--check` is the release
        // freshness gate: it fails when the committed file is not what
        // the generator produces. `--cut <version>` freezes the
        // unreleased block into a released version section, and
        // refuses a version the workspace does not carry.
        Some("changelog") => match std::env::args().nth(2).as_deref() {
            Some("--check") => finish("changelog --check", changelog::check()),
            Some("--cut") => match std::env::args().nth(3) {
                Some(version) => finish("changelog --cut", changelog::cut(&version)),
                None => {
                    eprintln!("{USAGE}");
                    ExitCode::FAILURE
                }
            },
            _ => finish("changelog", changelog::run()),
        },
        Some("stamps") => finish("stamps", changelog::stamps()),
        // `stamp <version>` moves every release version stamp together:
        // the workspace version, the member manifests that carry their
        // own copy, the path dependencies that pin a local crate to a
        // version requirement, the DEB control file and `Cargo.lock`
        // — its package entries and the dependency references that
        // carry a local package's version. The stamp used to be a
        // two-file manual edit, and the lock was never in it — which
        // is how the published source archive ended up unbuildable
        // with `--locked`.
        Some("stamp") => match std::env::args().nth(2) {
            Some(version) => finish("stamp", stamp::set(&version)),
            None => {
                eprintln!("{USAGE}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

/// One gate: a name plus the check it runs.
type Gate = (&'static str, fn() -> Result<(), String>);

/// The verdict of one `cargo-audit` report: how many vulnerabilities it
/// found, their advisory IDs, and how many informational advisory groups
/// it carried.
#[derive(Debug)]
struct AuditVerdict {
    count: u64,
    ids: Vec<String>,
    warnings: usize,
}

/// Parses a `cargo-audit` JSON report (the tool may prefix it with
/// non-JSON banner lines, so the object is located by its braces) into an
/// [`AuditVerdict`]. Pure: no subprocess, no I/O, fully unit-testable.
fn parse_audit_report(out: &str) -> Result<AuditVerdict, String> {
    let start = out
        .find('{')
        .ok_or("cargo audit: no JSON report on stdout")?;
    let end = out.rfind('}').ok_or("cargo audit: truncated JSON report")?;
    let report: serde_json::Value = serde_json::from_str(&out[start..=end])
        .map_err(|error| format!("cargo audit: unreadable report: {error}"))?;
    let count = report["vulnerabilities"]["count"].as_u64().unwrap_or(0);
    let ids = report["vulnerabilities"]["list"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|v| v["advisory"]["id"].as_str())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let warnings = report["warnings"].as_object().map_or(0, |w| w.len());
    Ok(AuditVerdict {
        count,
        ids,
        warnings,
    })
}

/// Runs `cargo-audit` against one dependency graph and fails on any
/// vulnerability. Informational advisories (unmaintained, unsound-but-
/// not-a-vuln) are reported so they do not rot unseen.
fn audit_graph(label: &str, args: &[&str]) -> Result<(), String> {
    let out = util::run_and_capture("cargo-audit", args)?;
    let verdict = parse_audit_report(&out)?;
    if verdict.count > 0 {
        return Err(format!(
            "cargo audit ({label}): {} vulnerability(ies): {}",
            verdict.count,
            verdict.ids.join(", ")
        ));
    }
    if verdict.warnings > 0 {
        eprintln!(
            "[xtask] audit ({label}): {} informational advisory group(s); no vulnerabilities",
            verdict.warnings
        );
    }
    Ok(())
}

fn format_rust(check: bool) -> Result<(), String> {
    let suffix = if check { Some("--check") } else { None };
    let mut root = vec!["fmt", "--all"];
    if let Some(suffix) = suffix {
        root.extend(["--", suffix]);
    }
    util::cargo(&root)
        .and_then(|()| {
            let mut web = vec!["fmt", "--manifest-path", "web/Cargo.toml"];
            if let Some(suffix) = suffix {
                web.extend(["--", suffix]);
            }
            util::cargo(&web)
        })
        .and_then(|()| {
            let mut app = vec!["fmt", "--manifest-path", "app/Cargo.toml"];
            if let Some(suffix) = suffix {
                app.extend(["--", suffix]);
            }
            util::cargo(&app)
        })
}

fn run_ci(full: Option<&str>, skip_fmt: bool, skip_wasm: bool) -> ExitCode {
    // The standalone fmt job checks these trees, so `ci-no-fmt` can omit this step.
    let mut steps: Vec<Gate> = vec![
        ("aegis", || {
            // Fast (~10 s): catches PII / credential regressions before fmt.
            // The committed baseline (`.aegis-baseline.tsv`) is keyed on
            // content, not on line — see `xtask/src/aegis.rs`.
            aegis::run()
        }),
        // The compiler pin, before the expensive steps: a box or a
        // workflow that moved off the pinned rustc would otherwise
        // burn a full gate before anyone saw why (issue #146).
        ("toolchain", stamp::toolchain),
        ("coverage", coverage::run),
        ("fmt", || format_rust(true)),
        ("clippy", || {
            util::cargo(&[
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ])
            .and_then(|()| {
                // `web` is workspace-excluded (trunk) — clippy needs the
                // explicit manifest, same as the fmt check above.
                util::run_in(
                    Some(std::path::Path::new("web")),
                    "cargo",
                    &["clippy", "--all-targets", "--", "-D", "warnings"],
                )
            })
            .and_then(|()| {
                // `app` is workspace-excluded (own lockfile) — same story.
                util::run_in(
                    Some(std::path::Path::new("app")),
                    "cargo",
                    &["clippy", "--all-targets", "--", "-D", "warnings"],
                )
            })
        }),
        ("test", || {
            // `--workspace` builds the default feature sets; `crates/app`'s
            // native surface (the CLI) sits behind `feature = "native"`, so
            // its unit tests ride this second run.
            util::cargo(&["test", "--workspace"])
                .and_then(|()| util::cargo(&["test", "-p", "app", "--features", "native"]))
                .and_then(|()| {
                    // The standalone `app/` shell (package `firecraft`) is
                    // workspace-excluded with its own lockfile; its lib,
                    // cli, hygiene and MCP tests ride this third run.
                    util::cargo(&["test", "--manifest-path", "app/Cargo.toml"])
                })
        }),
        ("layers", layers::run),
        ("wasm", wasm::run),
        ("corpus", corpus::run),
        ("floor", floor::run),
        ("scripts", scripts::run),
        ("golden", golden::run),
        ("svg-golden", svggolden::run),
        ("svg-roundtrip", svggolden::roundtrip),
        ("web-golden", webgolden::run),
        ("perf", perf::run),
        ("fuzz", fuzz::quick),
        ("reachability", reachability::run),
        ("audit", || {
            // Fast (~2-5 s): catches dependency regressions before the test
            // run. The report is parsed, not grepped: `cargo audit` also
            // lists *informational* advisories (unmaintained crates, say),
            // and a substring match would fail the gate on a crate that has
            // no vulnerability at all. Only `vulnerabilities.count` fails.
            if !util::has_binary("cargo-audit") {
                return Err(
                    "cargo-audit is not on PATH; install it with `cargo install cargo-audit \
                     --locked` — without it the gate cannot vouch for the dependency tree"
                        .to_owned(),
                );
            }
            // Both shipped graphs are audited: the root workspace and the
            // standalone `app/` tree. `app/` is workspace-excluded, so a
            // root `cargo audit` never sees its lockfile (CT-44).
            // Temporary upstream-only ignore (review by 2027-01-31):
            // RUSTSEC-2026-0724 affects zbus 5.19.0 (Linux-only transitive via
            // eframe -> accesskit_unix -> atspi). No patched zbus 5.x exists yet
            // (cargo update -p zbus locks 0 packages; zbus 6.x is semver-major).
            audit_graph(
                "workspace",
                &["audit", "--json", "--ignore", "RUSTSEC-2026-0724"],
            )?;
            if util::workspace_root().join("app/Cargo.lock").is_file() {
                audit_graph(
                    "app",
                    &[
                        "audit",
                        "--json",
                        "--file",
                        "app/Cargo.lock",
                        "--ignore",
                        "RUSTSEC-2026-0724",
                    ],
                )?;
            }
            Ok(())
        }),
        ("panel-snapshot", panelsnapshot::run),
        ("icon-survey", iconsurvey::check),
        ("shortcuts", shortcuts::run),
        ("parity", status::parity),
        ("scorecard", status::scorecard),
        ("changelog", changelog::run),
    ];
    if skip_fmt {
        // By name, not by index: steps are inserted above this point
        // (the toolchain pin), and a hardcoded slot silently removes
        // whatever has moved into it.
        if let Some(position) = steps.iter().position(|(name, _)| *name == "fmt") {
            steps.remove(position);
        }
    }
    if skip_wasm {
        if let Some(position) = steps.iter().position(|(name, _)| *name == "wasm") {
            steps.remove(position);
        }
    }
    if full == Some("--full") || full == Some("full") {
        steps.insert(steps.len() - 2, ("fuzz-full", fuzz::full));
    }
    for (name, step) in steps {
        let started = std::time::Instant::now();
        eprintln!("[xtask] {name} ...");
        if let Err(err) = step() {
            eprintln!(
                "[xtask] {name} FAILED after {:.1}s",
                started.elapsed().as_secs_f64()
            );
            eprintln!("{err}");
            return ExitCode::FAILURE;
        }
        eprintln!(
            "[xtask] {name} ok ({:.1}s)",
            started.elapsed().as_secs_f64()
        );
    }
    eprintln!("[xtask] ci: all gates green");
    ExitCode::SUCCESS
}

fn finish(name: &str, result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => {
            eprintln!("[xtask] {name} ok");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("[xtask] {name} FAILED");
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::parse_audit_report;

    #[test]
    fn audit_report_with_no_vulnerabilities_is_clean() {
        let out = r#"{"database":{"archived":0},"vulnerabilities":{"count":0,"list":[]},"warnings":{"unsound":true}}"#;
        let verdict = parse_audit_report(out).expect("clean report parses");
        assert_eq!(verdict.count, 0);
        assert!(verdict.ids.is_empty());
        assert_eq!(verdict.warnings, 1);
    }

    #[test]
    fn audit_report_lists_vulnerability_ids() {
        let out = r#"{"vulnerabilities":{"count":2,"list":[{"advisory":{"id":"RUSTSEC-2024-0001"}},{"advisory":{"id":"RUSTSEC-2021-0193"}}]}}"#;
        let verdict = parse_audit_report(out).expect("vuln report parses");
        assert_eq!(verdict.count, 2);
        assert_eq!(verdict.ids, vec!["RUSTSEC-2024-0001", "RUSTSEC-2021-0193"]);
        assert_eq!(verdict.warnings, 0);
    }

    #[test]
    fn audit_report_tolerates_banner_lines_before_json() {
        let out = "warning: fetching advisory database\n{\"vulnerabilities\":{\"count\":0,\"list\":[]}}\n";
        let verdict = parse_audit_report(out).expect("banner-prefixed report parses");
        assert_eq!(verdict.count, 0);
    }

    #[test]
    fn audit_report_without_json_is_rejected() {
        let err = parse_audit_report("cargo-audit: command not found").expect_err("no JSON");
        assert!(err.contains("no JSON report"), "unexpected error: {err}");
    }

    #[test]
    fn audit_report_with_malformed_json_is_rejected() {
        let err = parse_audit_report("{not json}").expect_err("malformed JSON");
        assert!(err.contains("unreadable report"), "unexpected error: {err}");
    }
}
