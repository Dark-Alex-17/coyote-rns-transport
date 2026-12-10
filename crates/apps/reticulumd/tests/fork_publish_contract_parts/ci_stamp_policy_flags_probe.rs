// The stamp-policy test targets run only because the contracts step names them
// with `--test`; a target missing from that line is never built or run on CI.

const STAMP_POLICY_TARGETS: [&str; 2] = ["stamp_policy_pins", "stamp_policy_legacy_feature"];

/// Whether a `run: cargo test -p reticulumd` line of `job` names every
/// stamp-policy target as a `--test` argument.
fn runs_stamp_policy_targets(job: &str) -> bool {
    job.lines()
        .filter(|line| line.trim_start().starts_with("run: cargo test -p reticulumd "))
        .any(|line| {
            let args: Vec<&str> = line.split_whitespace().collect();
            STAMP_POLICY_TARGETS
                .iter()
                .all(|target| args.windows(2).any(|pair| pair == ["--test", *target]))
        })
}

#[test]
fn ci_and_ci_full_contracts_jobs_run_the_stamp_policy_targets() {
    for name in ["ci.yml", "ci-full.yml"] {
        let job = contracts_job(&read_repo_file(&format!(".github/workflows/{name}")), name);
        assert!(
            runs_stamp_policy_targets(&job),
            "{name}'s contracts job should run `--test stamp_policy_pins --test \
             stamp_policy_legacy_feature` in its reticulumd cargo test step"
        );
        let stripped = job
            .replace(" --test stamp_policy_pins", "")
            .replace(" --test stamp_policy_legacy_feature", "");
        assert!(
            !runs_stamp_policy_targets(&stripped),
            "a copy of {name}'s contracts job without the stamp-policy flags must be rejected"
        );
    }
}
