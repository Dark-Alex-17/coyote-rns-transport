// The verify.yml hil-pr step runs the pinned Python Reticulum 1.6.2 tests by
// `--exact` name, and `cargo test` exits 0 when a filter matches nothing, so a
// renamed or moved test, or a name dropped from the step, would stop running
// with CI still green. Every test whose ignore reason names the step must be
// run by it: its target runs `--ignored` with no `--exact` list, or its full
// path is in the target's list. Every listed name must be such a test.
//
// Module paths follow `mod` declarations (with or without `#[path]`) and
// `include!` from the target root; tests inside an inline `mod name { .. }`
// block get the enclosing file's path and so are reported, not missed.

const HIL_PR_STEP: &str = "- name: Run pinned Python Reticulum 1.6.2 live interop and stamp parity";
const HIL_PR_IGNORE_REASON: &str = "CI runs it in the verify.yml hil-pr step";

/// One `cargo test` line of the step. `target` is `None` for `--lib`, and
/// `exact` is `None` when the line runs every ignored test of the target.
#[derive(Debug)]
struct HilPrInvocation {
    package: String,
    target: Option<String>,
    ignored: bool,
    exact: Option<Vec<String>>,
}

/// A test carrying the hil-pr ignore reason: its file, the line of the
/// attribute and the function name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct HilPrMarker {
    file: String,
    line: usize,
    name: String,
}

fn hil_pr_invocations(workflow: &str) -> Result<Vec<HilPrInvocation>, String> {
    let mut lines = workflow.lines().skip_while(|line| line.trim() != HIL_PR_STEP);
    if lines.next().is_none() {
        return Err(format!("verify.yml has no step {HIL_PR_STEP:?}"));
    }
    let step: Vec<&str> =
        lines.take_while(|line| !line.trim_start().starts_with("- name:")).collect();
    let joined = step.join("\n").replace("\\\n", " ");
    let invocations = joined
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("cargo test"))
        .map(hil_pr_invocation)
        .collect::<Result<Vec<_>, _>>()?;
    if invocations.is_empty() {
        return Err("the hil-pr step runs no `cargo test` line".to_string());
    }
    Ok(invocations)
}

fn hil_pr_invocation(line: &str) -> Result<HilPrInvocation, String> {
    let (cargo_args, test_args) = line.split_once(" -- ").unwrap_or((line, ""));
    let mut package = None;
    let mut target = None;
    let mut lib = false;
    let mut args = cargo_args.split_whitespace().skip(2);
    while let Some(arg) = args.next() {
        match arg {
            "-p" => package = args.next().map(str::to_string),
            "--test" => target = args.next().map(str::to_string),
            "--lib" => lib = true,
            other => return Err(format!("unsupported cargo argument {other:?} in `{line}`")),
        }
    }
    if lib == target.is_some() {
        return Err(format!("expected exactly one of --lib or --test in `{line}`"));
    }
    let package = package.ok_or_else(|| format!("no -p package in `{line}`"))?;
    let mut ignored = false;
    let mut exact = false;
    let mut names = Vec::new();
    for arg in test_args.split_whitespace() {
        match arg {
            "--ignored" => ignored = true,
            "--exact" => exact = true,
            flag if flag.starts_with("--") => {}
            name => names.push(name.to_string()),
        }
    }
    if !exact && !names.is_empty() {
        return Err(format!("test filters without --exact in `{line}`"));
    }
    let exact = exact.then_some(names);
    Ok(HilPrInvocation { package, target, ignored, exact })
}

/// Every test in `files` whose ignore attribute names the hil-pr step.
fn hil_pr_markers<'a>(files: impl IntoIterator<Item = (&'a str, &'a str)>) -> Vec<HilPrMarker> {
    let mut markers = Vec::new();
    for (file, text) in files {
        let lines: Vec<&str> = text.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            let trimmed = line.trim_start();
            if !(trimmed.starts_with("#[ignore") && trimmed.contains(HIL_PR_IGNORE_REASON)) {
                continue;
            }
            let name = lines[index + 1..]
                .iter()
                .map(|line| line.trim_start())
                .find(|line| !line.starts_with("#[") && !line.starts_with("//"))
                .and_then(hil_pr_fn_name)
                .unwrap_or_default();
            markers.push(HilPrMarker { file: file.to_string(), line: index + 1, name });
        }
    }
    markers
}

fn hil_pr_fn_name(line: &str) -> Option<String> {
    let rest = &line[line.find("fn ")? + 3..];
    let name: String =
        rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    (!name.is_empty()).then_some(name)
}

/// `relative` joined onto the directory `dir`, with `.` and `..` resolved.
fn hil_pr_join(dir: &str, relative: &str) -> String {
    let mut parts: Vec<&str> = dir.split('/').filter(|part| !part.is_empty()).collect();
    for part in relative.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

fn hil_pr_dir(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// The module name a `[pub[(..)]] mod name;` line declares.
fn hil_pr_mod_declaration(line: &str) -> Option<&str> {
    let mut rest = line;
    if let Some(after) = rest.strip_prefix("pub(") {
        rest = &after[after.find(')')? + 1..];
    } else if let Some(after) = rest.strip_prefix("pub ") {
        rest = after;
    }
    let name = rest.trim_start().strip_prefix("mod ")?.strip_suffix(';')?.trim();
    name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_').then_some(name)
}

/// Every `(module path, file)` of the target rooted at `root`.
fn hil_pr_module_files(root: &str, read: &dyn Fn(&str) -> Option<String>) -> Vec<(String, String)> {
    let mut found = Vec::new();
    hil_pr_visit(root, String::new(), hil_pr_dir(root).to_string(), read, &mut found);
    found
}

fn hil_pr_visit(
    file: &str,
    module: String,
    child_dir: String,
    read: &dyn Fn(&str) -> Option<String>,
    found: &mut Vec<(String, String)>,
) {
    let Some(text) = read(file) else { return };
    found.push((module.clone(), file.to_string()));
    let mut path_attribute = None;
    for line in text.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("#[path = \"") {
            path_attribute = rest.split('"').next().map(str::to_string);
            continue;
        }
        if line.starts_with("#[") || line.starts_with("//") {
            continue;
        }
        if let Some(rest) = line.strip_prefix("include!(\"") {
            if let Some(included) = rest.split('"').next() {
                let included = hil_pr_join(hil_pr_dir(file), included);
                hil_pr_visit(&included, module.clone(), child_dir.clone(), read, found);
            }
        } else if let Some(name) = hil_pr_mod_declaration(line) {
            let child_module =
                if module.is_empty() { name.to_string() } else { format!("{module}::{name}") };
            match path_attribute.take() {
                Some(path) => {
                    let child = hil_pr_join(hil_pr_dir(file), &path);
                    let dir = hil_pr_dir(&child).to_string();
                    hil_pr_visit(&child, child_module, dir, read, found);
                }
                None => {
                    let dir = hil_pr_join(&child_dir, name);
                    let flat = hil_pr_join(&child_dir, &format!("{name}.rs"));
                    let nested = hil_pr_join(&dir, "mod.rs");
                    let child = if read(&flat).is_some() { flat } else { nested };
                    hil_pr_visit(&child, child_module, dir, read, found);
                }
            }
        }
        path_attribute = None;
    }
}

/// What is wrong between the step's invocations and the marked tests.
/// `packages` maps a package name to its crate directory.
fn hil_pr_step_problems(
    invocations: &[HilPrInvocation],
    marked: &[HilPrMarker],
    packages: &[(String, String)],
    read: &dyn Fn(&str) -> Option<String>,
) -> Vec<String> {
    let mut problems = Vec::new();
    let mut covered = std::collections::BTreeSet::new();
    for invocation in invocations {
        let label = format!(
            "-p {} {}",
            invocation.package,
            invocation.target.as_deref().map_or("--lib".to_string(), |t| format!("--test {t}"))
        );
        if !invocation.ignored {
            problems.push(format!("{label} runs without --ignored, so none of its tests run"));
            continue;
        }
        let Some((_, dir)) = packages.iter().find(|(name, _)| *name == invocation.package) else {
            problems.push(format!("{label}: no workspace package {}", invocation.package));
            continue;
        };
        let root = match &invocation.target {
            Some(target) => format!("{dir}/tests/{target}.rs"),
            None => format!("{dir}/src/lib.rs"),
        };
        let mut tests = Vec::new();
        for (module, file) in hil_pr_module_files(&root, read) {
            let text = read(&file).unwrap_or_default();
            for marker in hil_pr_markers([(file.as_str(), text.as_str())]) {
                let path = if module.is_empty() {
                    marker.name.clone()
                } else {
                    format!("{module}::{}", marker.name)
                };
                tests.push((path, marker));
            }
        }
        if tests.is_empty() && read(&root).is_none() {
            problems.push(format!("{label}: no target root {root}"));
        }
        match &invocation.exact {
            None => covered.extend(tests.into_iter().map(|(_, marker)| marker)),
            Some(names) => {
                for name in names {
                    match tests.iter().find(|(path, _)| path == name) {
                        Some((_, marker)) => {
                            covered.insert(marker.clone());
                        }
                        None => problems.push(format!(
                            "{label}: --exact {name} matches no test carrying the hil-pr ignore reason"
                        )),
                    }
                }
            }
        }
    }
    for marker in marked.iter().filter(|marker| !covered.contains(*marker)) {
        problems.push(format!(
            "{}:{}: `{}` names the hil-pr step in its ignore reason but the step does not run it",
            marker.file, marker.line, marker.name
        ));
    }
    problems
}

/// `(package name, crate directory)` for every tracked crate manifest.
fn hil_pr_workspace_packages() -> Vec<(String, String)> {
    git_tracked_files()
        .into_iter()
        .filter(|path| path.starts_with("crates/") && path.ends_with("/Cargo.toml"))
        .filter_map(|path| {
            let manifest: toml::Value = toml::from_str(&read_repo_file(&path)).ok()?;
            let name = manifest.get("package")?.get("name")?.as_str()?.to_string();
            Some((name, hil_pr_dir(&path).to_string()))
        })
        .collect()
}

fn hil_pr_repo_problems(workflow: &str) -> Vec<String> {
    let invocations = match hil_pr_invocations(workflow) {
        Ok(invocations) => invocations,
        Err(problem) => return vec![problem],
    };
    let sources: Vec<(String, String)> = git_tracked_files()
        .into_iter()
        .filter(|path| path.ends_with(".rs"))
        .map(|path| {
            let text = read_repo_file(&path);
            (path, text)
        })
        .collect();
    let marked = hil_pr_markers(sources.iter().map(|(path, text)| (path.as_str(), text.as_str())));
    let read = |relative: &str| fs::read_to_string(repo_root().join(relative)).ok();
    hil_pr_step_problems(&invocations, &marked, &hil_pr_workspace_packages(), &read)
}

#[test]
fn hil_pr_step_runs_every_marked_test_and_every_exact_name_is_one() {
    let problems = hil_pr_repo_problems(&read_repo_file(".github/workflows/verify.yml"));
    assert!(
        problems.is_empty(),
        "the hil-pr step and its tests disagree:\n{}",
        problems.join("\n")
    );
}

#[test]
fn hil_pr_step_with_a_dropped_exact_name_is_reported() {
    let workflow = read_repo_file(".github/workflows/verify.yml");
    let dropped = "grinder::grinder_output_validates_in_pinned_python";
    let line = workflow
        .lines()
        .find(|line| line.trim().trim_end_matches('\\').trim() == dropped)
        .expect("the hil-pr step lists the grinder test on a line of its own");
    let shrunk = workflow.replacen(&format!("{line}\n"), "", 1);

    let problems = hil_pr_repo_problems(&shrunk);

    assert!(
        problems.iter().any(|problem| problem.contains("rns_1_6_2_stamps_parts/grinder.rs")),
        "dropping {dropped} from the step must be reported: {problems:?}"
    );
}

fn hil_pr_fixture_files() -> std::collections::BTreeMap<String, String> {
    let marked = |name: &str| {
        format!("#[test]\n#[ignore = \"needs Python; {HIL_PR_IGNORE_REASON}\"]\nfn {name}() {{}}\n")
    };
    [
        ("crates/demo/src/lib.rs", "pub mod net;\n#[cfg(test)]\nmod tests;\n".to_string()),
        ("crates/demo/src/net.rs", marked("live_net")),
        ("crates/demo/src/tests.rs", "include!(\"tests_parts/a.rs\");\n".to_string()),
        ("crates/demo/src/tests_parts/a.rs", marked("live_a")),
        (
            "crates/demo/tests/probe.rs",
            format!("#[path = \"probe_parts/b.rs\"]\nmod b;\n{}", marked("whole")),
        ),
        ("crates/demo/tests/probe_parts/b.rs", marked("live_b")),
        ("crates/demo/tests/other.rs", "#[test]\nfn plain() {}\n".to_string()),
    ]
    .into_iter()
    .map(|(path, text)| (path.to_string(), text))
    .collect()
}

const HIL_PR_FIXTURE_STEP: &str = "\
      - name: Run pinned Python Reticulum 1.6.2 live interop and stamp parity
        run: |
          cargo test -p demo --lib -- --ignored --exact \\
            net::live_net \\
            tests::live_a
          cargo test -p demo --test probe -- --ignored --test-threads=1
      - name: Next step
        run: |
          cargo test -p demo --test other -- --exact not::checked
";

fn hil_pr_fixture_problems(
    workflow: &str,
    edit: impl FnOnce(&mut std::collections::BTreeMap<String, String>),
) -> Vec<String> {
    let mut files = hil_pr_fixture_files();
    edit(&mut files);
    let invocations = match hil_pr_invocations(workflow) {
        Ok(invocations) => invocations,
        Err(problem) => return vec![problem],
    };
    let marked = hil_pr_markers(files.iter().map(|(path, text)| (path.as_str(), text.as_str())));
    let packages = [("demo".to_string(), "crates/demo".to_string())];
    hil_pr_step_problems(&invocations, &marked, &packages, &|path| files.get(path).cloned())
}

#[test]
fn hil_pr_fixture_step_covering_every_marked_test_passes() {
    assert_eq!(hil_pr_fixture_problems(HIL_PR_FIXTURE_STEP, |_| {}), Vec::<String>::new());
}

#[test]
fn hil_pr_fixture_step_missing_a_name_reports_the_unrun_test() {
    let step = HIL_PR_FIXTURE_STEP.replace(" \\\n            tests::live_a", "");
    let problems = hil_pr_fixture_problems(&step, |_| {});
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].starts_with("crates/demo/src/tests_parts/a.rs:2: `live_a`"),
        "{problems:?}"
    );
}

#[test]
fn hil_pr_fixture_step_with_an_extra_or_misplaced_name_reports_it() {
    let extra = HIL_PR_FIXTURE_STEP.replace("net::live_net", "net::live_net net::gone");
    let problems = hil_pr_fixture_problems(&extra, |_| {});
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("--exact net::gone matches no test"), "{problems:?}");

    let misplaced = HIL_PR_FIXTURE_STEP.replace("net::live_net", "live_net");
    let problems = hil_pr_fixture_problems(&misplaced, |_| {});
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(problems[0].contains("--exact live_net matches no test"), "{problems:?}");
    assert!(problems[1].starts_with("crates/demo/src/net.rs:2: `live_net`"), "{problems:?}");
}

#[test]
fn hil_pr_fixture_marker_outside_every_step_target_is_reported() {
    let problems = hil_pr_fixture_problems(HIL_PR_FIXTURE_STEP, |files| {
        let other = files.get_mut("crates/demo/tests/other.rs").expect("other target");
        other.push_str(&format!("#[ignore = \"{HIL_PR_IGNORE_REASON}\"]\nasync fn stray() {{}}\n"));
    });
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].starts_with("crates/demo/tests/other.rs:3: `stray`"), "{problems:?}");
}

#[test]
fn hil_pr_fixture_unparsable_steps_are_reported() {
    let no_step = HIL_PR_FIXTURE_STEP.replace("live interop and stamp parity", "something else");
    assert!(hil_pr_fixture_problems(&no_step, |_| {})[0].contains("has no step"));
    let filtered = HIL_PR_FIXTURE_STEP.replace("--test probe --", "--test probe whole --");
    assert!(hil_pr_fixture_problems(&filtered, |_| {})[0].contains("unsupported cargo argument"));
    let not_ignored = HIL_PR_FIXTURE_STEP.replace("probe -- --ignored", "probe --");
    let problems = hil_pr_fixture_problems(&not_ignored, |_| {});
    assert!(problems[0].contains("runs without --ignored"), "{problems:?}");
}
