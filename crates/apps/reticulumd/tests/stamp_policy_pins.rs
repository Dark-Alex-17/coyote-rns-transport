//! Every transport a `reticulumd` or `rns-tools` binary builds, and every transport the
//! rns-transport integration tests build, sets its stamp policy explicitly instead of
//! inheriting `StampPolicy::default()`, which the `test-harness-legacy-stamps` feature
//! flips whenever a dependent's dev build unifies it in.
//!
//! The scan is textual and reads code only, so mentions in comments and string literals
//! are not sites. A site is a line holding `TransportConfig::new(` or
//! `TransportConfig::default(`, whatever path qualifies it; it is pinned when
//! `set_stamp_policy(` appears on that line or within the `PIN_WINDOW` lines after it.
//! When the site binds the config, on its own line (`let mut config = TransportConfig::new(`)
//! or on the line before (`let mut config =` then `TransportConfig::new(`), the pin must
//! be `config.set_stamp_policy(` with no identifier byte before `config`, so a
//! neighbouring site's pin (`other_config.set_stamp_policy(`) does not count.
//! Transports built outside the scanned roots are not checked: tests of the crates
//! whose `[dev-dependencies]` enable `test-harness-legacy-stamps` get `disabled()`
//! from the default, and the rngit periodic cleanup test, the lxmf-runtime unit tests
//! and the lxmf-runtime SDK benchmark also pin it by hand.
//! In the app crates only production code is scanned, and code is test code when:
//! - a path segment has `test` or `tests` as an underscore-separated word (`tests/`,
//!   `foo_tests.rs`, `bar_tests_parts/`, `test_links.rs`);
//! - it is the item after a `#[cfg(test)]` line, to the brace that closes that item;
//! - its file has `#[test]` or `#[tokio::test]` functions and no `#[cfg(test)]`, the
//!   shape of a fragment `include!`d into a test module (all three read from code, not
//!   from comments or strings).
//!
//! Item ends are found with string and char literals and comments removed; a
//! `#[cfg(test)]` item whose braces still never balance fails the scan instead of
//! marking the rest of its file as test code.

use std::fs;
use std::path::{Path, PathBuf};

const PIN_WINDOW: usize = 8;
const APP_SOURCES: [&str; 2] = ["crates/apps/reticulumd/src", "crates/apps/rns-tools/src"];
const TRANSPORT_TESTS: &str = "crates/libs/rns-transport/tests";
const CONFIG_CALLS: [&str; 2] = ["TransportConfig::new(", "TransportConfig::default("];
/// Tests whose subject is the unpinned default itself.
const DEFAULT_POLICY_TESTS: [&str; 1] =
    ["crates/libs/rns-transport/tests/rns_1_6_2_stamps_parts/policy_default.rs"];
/// Every production `TransportConfig::new` or `TransportConfig::default` the scan finds,
/// one entry per site, so a scan that silently stops seeing a site fails as surely as an
/// unpinned one.
const PRODUCTION_CONFIG_SITES: [&str; 6] = [
    "crates/apps/reticulumd/src/bin/reticulumd/bootstrap_transport.rs",
    "crates/apps/rns-tools/src/bin/independent_interop_node/node.rs",
    "crates/apps/rns-tools/src/bin/rncp_parts/network.rs",
    "crates/apps/rns-tools/src/bin/rngit_parts/native_client.rs",
    "crates/apps/rns-tools/src/bin/rngit_parts/network.rs",
    "crates/apps/rns-tools/src/bin/rnsh_parts/network.rs",
];

#[test]
fn production_and_transport_test_configs_pin_a_stamp_policy() {
    let root = workspace_root();
    let mut findings = Vec::new();
    let mut production_sites = Vec::new();
    for app in APP_SOURCES {
        visit_rs_files(&root.join(app), &mut |path| {
            let display = relative(path, &root);
            if is_test_path(&display) {
                return;
            }
            let source = fs::read_to_string(path).expect("read Rust source");
            let test_lines = test_code_lines(&source);
            for line in config_sites(&source).into_iter().filter(|line| !test_lines[*line]) {
                production_sites.push(display.clone());
                if !pinned(&source, line) {
                    findings.push(format!("{display}:{}", line + 1));
                }
            }
        });
    }
    visit_rs_files(&root.join(TRANSPORT_TESTS), &mut |path| {
        let display = relative(path, &root);
        if DEFAULT_POLICY_TESTS.contains(&display.as_str()) {
            return;
        }
        let source = fs::read_to_string(path).expect("read Rust source");
        for line in config_sites(&source) {
            if !pinned(&source, line) {
                findings.push(format!("{display}:{}", line + 1));
            }
        }
    });

    production_sites.sort();
    assert_eq!(production_sites, PRODUCTION_CONFIG_SITES, "production TransportConfig sites");
    findings.sort();
    assert!(
        findings.is_empty(),
        "TransportConfig built without set_stamp_policy:\n{}",
        findings.join("\n")
    );
}

#[test]
fn scanner_flags_an_unpinned_production_config_and_skips_test_code() {
    let unpinned = "fn start() {\n    let config = TransportConfig::new(\"a\", &id, true);\n}\n";
    assert_eq!(config_sites(unpinned), [1]);
    assert!(!pinned(unpinned, 1));
    assert!(!test_code_lines(unpinned)[1]);

    let pinned_source =
        "let mut config = TransportConfig::new(\n    \"a\",\n    &id,\n    true,\n);\n\
                         config.set_stamp_policy(StampPolicy::disabled());\n";
    assert!(pinned(pinned_source, 0));

    let neighbour_pin = "let mut first = TransportConfig::new(\"a\", &id, true);\n\
                         let mut second = TransportConfig::new(\"b\", &id, true);\n\
                         second.set_stamp_policy(StampPolicy::disabled());\n";
    assert!(!pinned(neighbour_pin, 0));
    assert!(pinned(neighbour_pin, 1));

    let suffix_neighbour = "let mut config = TransportConfig::new(\"a\", &id, true);\n\
                            other_config.set_stamp_policy(StampPolicy::disabled());\n";
    assert!(!pinned(suffix_neighbour, 0));
    assert!(pinned(&suffix_neighbour.replace("other_config.set", "config.set"), 0));
    assert!(pinned(&suffix_neighbour.replace("other_config.set", "(config.set"), 0));

    let unbound = "let transport = Transport::new(TransportConfig::new(\"a\", &id, true));\n";
    assert_eq!(config_sites(unbound), [0]);
    assert!(!pinned(unbound, 0));
    let unbound_pinned = "let transport = Transport::new({\n    \
                          let mut c = TransportConfig::default();\n    \
                          c.set_stamp_policy(StampPolicy::disabled());\n    c\n});\n";
    assert_eq!(config_sites(unbound_pinned), [1]);
    assert!(pinned(unbound_pinned, 1));
    let inline_fallback = "spawn(Transport::new(TransportConfig::new(\"a\", &id, true)\n    \
                           .with_policy(|c| c.set_stamp_policy(StampPolicy::disabled()))));\n";
    assert!(pinned(inline_fallback, 0));

    let qualified = "let mut config = rns_transport::transport::TransportConfig::new(\"a\");\n\
                     other.set_stamp_policy(StampPolicy::disabled());\n\
                     config.set_stamp_policy(StampPolicy::disabled());\n";
    assert_eq!(config_sites(qualified), [0]);
    assert!(pinned(qualified, 0));
    assert!(!pinned(&qualified.replace("config.set", "x.set"), 0));

    let wrapped = "let mut config =\n    TransportConfig::new(\"a\", &id, true);\n\
                   other.set_stamp_policy(StampPolicy::disabled());\n";
    assert_eq!(config_sites(wrapped), [1]);
    assert!(!pinned(wrapped, 1));
    assert!(pinned(&wrapped.replace("other.set", "config.set"), 1));

    let mentions = "// TransportConfig::new( in a comment\n\
                    let text = \"TransportConfig::new(\";\n";
    assert!(config_sites(mentions).is_empty());

    let cfg_test = "fn start() {}\n#[cfg(test)]\nmod tests {\n    fn t() {\n        \
                    Transport::new(TransportConfig::new(\"a\", &id, true));\n    }\n}\n\
                    fn after() {}\n";
    let marks = test_code_lines(cfg_test);
    assert_eq!(marks, [false, true, true, true, true, true, true, false]);

    let cfg_test_fn = "#[cfg(test)]\nfn helper(a: u8, b: u8) {\n    \
                       TransportConfig::new(\"a\", &id, true);\n}\nfn after() {}\n";
    assert_eq!(test_code_lines(cfg_test_fn), [true, true, true, true, false]);

    let cfg_test_field = "struct S {\n    #[cfg(test)]\n    map: HashMap<u8, u8>,\n    \
                          next: u8,\n}\n";
    assert_eq!(test_code_lines(cfg_test_field), [false, true, true, false, false]);

    let fragment =
        "#[tokio::test]\nasync fn t() {\n    TransportConfig::new(\"a\", &id, true);\n}\n";
    assert!(test_code_lines(fragment).iter().all(|test| *test));

    let mentions_test_attr = "// a #[test] fn would mark this file as test code\n\
                              fn start() {\n    TransportConfig::new(\"a\", &id, true);\n}\n";
    assert!(test_code_lines(mentions_test_attr).iter().all(|test| !*test));

    assert!(is_test_path("crates/apps/x/src/bin/a_tests_parts/module_prelude.rs"));
    assert!(is_test_path("crates/apps/x/src/bin/test_links.rs"));
    assert!(!is_test_path("crates/apps/x/src/bin/latest_attestation.rs"));
}

#[test]
fn scanner_ignores_braces_in_literals_and_comments() {
    let source = "#[cfg(test)]\nmod tests {\n    const OPEN: &[u8] = b\"{x\";\n    \
                  const BRACE: char = '{';\n    const RAW: &str = r#\"\"{\"#; // {\n    \
                  /* { */\n}\nfn after() {}\n";
    assert_eq!(test_code_lines(source), [true, true, true, true, true, true, true, false]);
}

#[test]
#[should_panic(expected = "never closes")]
fn scanner_fails_on_a_cfg_test_item_whose_braces_never_balance() {
    test_code_lines("#[cfg(test)]\nmod tests {\n    fn t() {\n}\n");
}

/// The rns-transport tests that pin `StampPolicy::default()` as `python_1_6_2()` only
/// hold when `test-harness-legacy-stamps` is off, so their one gate is the package-scoped
/// `--tests` run in the pull-request workflow, which must not unify in every feature.
#[test]
fn pull_request_ci_runs_the_transport_tests_without_all_features() {
    let ci = fs::read_to_string(workspace_root().join(".github/workflows/ci.yml"))
        .expect("read .github/workflows/ci.yml");
    let runs: Vec<&str> = ci
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("run: "))
        .filter(|run| run.starts_with("cargo test -p coyote-rns-transport --tests"))
        .collect();
    assert!(
        runs.iter().any(|run| {
            !run.contains("--all-features") && !run.contains("test-harness-legacy-stamps")
        }),
        "ci.yml should run `cargo test -p coyote-rns-transport --tests` without --all-features, \
         got {runs:?}"
    );
}

fn config_sites(source: &str) -> Vec<usize> {
    code_only_lines(source)
        .iter()
        .enumerate()
        .filter(|(_, text)| CONFIG_CALLS.iter().any(|call| text.contains(call)))
        .map(|(index, _)| index)
        .collect()
}

fn pinned(source: &str, site: usize) -> bool {
    let lines = code_only_lines(source);
    let binding = config_binding(&lines, site);
    lines.iter().skip(site).take(PIN_WINDOW + 1).any(|text| match binding {
        Some(binding) => has_bound_pin(text, binding),
        None => text.contains("set_stamp_policy("),
    })
}

/// Whether `text` calls `{binding}.set_stamp_policy(` on `binding` itself, not on an
/// identifier that merely ends with it.
fn has_bound_pin(text: &str, binding: &str) -> bool {
    let pin = format!("{binding}.set_stamp_policy(");
    text.match_indices(&pin).any(|(at, _)| {
        text[..at].bytes().next_back().is_none_or(|b| !(b.is_ascii_alphanumeric() || b == b'_'))
    })
}

/// The variable the site at `lines[site]` binds: `let [mut] <ident> = <path>(` on the
/// site line, or `let [mut] <ident> =` on the line before a site line that opens with
/// the call.
fn config_binding(lines: &[String], site: usize) -> Option<&str> {
    let line = lines.get(site)?;
    if let Some((binding, value)) = let_binding(line) {
        return is_config_call(value).then_some(binding);
    }
    let (binding, value) = let_binding(lines.get(site.checked_sub(1)?)?)?;
    (value.trim().is_empty() && is_config_call(line)).then_some(binding)
}

/// The identifier and the text after `=` of a `let [mut] <ident> =` line.
fn let_binding(line: &str) -> Option<(&str, &str)> {
    let rest = line.trim_start().strip_prefix("let ")?;
    let rest = rest.strip_prefix("mut ").unwrap_or(rest);
    let (binding, value) = rest.split_once('=')?;
    let binding = binding.trim();
    let is_ident = !binding.is_empty() && binding.chars().all(|c| c.is_alphanumeric() || c == '_');
    is_ident.then_some((binding, value))
}

/// Whether `text` opens with a call to one of `CONFIG_CALLS`, bare or path-qualified.
fn is_config_call(text: &str) -> bool {
    let text = text.trim_start();
    CONFIG_CALLS.iter().any(|call| {
        text.find(call).is_some_and(|at| {
            let path = &text[..at];
            (path.is_empty() || path.ends_with("::"))
                && path.chars().all(|c| c.is_alphanumeric() || c == '_' || c == ':')
        })
    })
}

fn test_code_lines(source: &str) -> Vec<bool> {
    let lines = code_only_lines(source);
    let has = |needle: &str| lines.iter().any(|text| text.contains(needle));
    let has_test_fns = has("#[test]") || has("#[tokio::test");
    if has_test_fns && !has("#[cfg(test)]") {
        return vec![true; lines.len()];
    }
    let mut marks = vec![false; lines.len()];
    let mut index = 0;
    while index < lines.len() {
        if lines[index].trim() != "#[cfg(test)]" {
            index += 1;
            continue;
        }
        let mut item = index + 1;
        while item < lines.len()
            && (lines[item].trim().is_empty() || lines[item].trim().starts_with("#["))
        {
            item += 1;
        }
        let end = item_end(&lines, item);
        marks[index..=end].fill(true);
        index = end + 1;
    }
    marks
}

/// The last line of the item starting at `start`: the line whose closing brace balances
/// the item's first opening brace, or the line ending a braceless item (a `use`, an
/// out-of-line `mod`, a struct field) with a `;` or `,` outside any `()`, `[]` or `<>`
/// (so a parameter list or a generic argument list does not end it). Panics when the
/// file ends first.
fn item_end(lines: &[String], start: usize) -> usize {
    let mut depth = 0_i64;
    let mut nesting = 0_i64;
    let mut opened = false;
    for (index, text) in lines.iter().enumerate().skip(start) {
        let bytes = text.as_bytes();
        for (at, byte) in bytes.iter().enumerate() {
            let arrow = at > 0 && matches!(bytes[at - 1], b'-' | b'=');
            match byte {
                b'{' => {
                    depth += 1;
                    opened = true;
                }
                b'}' => depth -= 1,
                b'(' | b'[' | b'<' if !opened => nesting += 1,
                b')' | b']' if !opened => nesting -= 1,
                b'>' if !opened && !arrow => nesting -= 1,
                b';' | b',' if !opened && nesting <= 0 => return index,
                _ => {}
            }
        }
        if opened && depth <= 0 {
            return index;
        }
    }
    panic!("the #[cfg(test)] item at line {} never closes", start + 1);
}

enum Lexing {
    Code,
    Str,
    RawStr(usize),
    BlockComment,
}

/// `source` line by line with string, byte string, raw string and char literals and
/// comments removed, so only code braces and separators remain.
fn code_only_lines(source: &str) -> Vec<String> {
    let mut state = Lexing::Code;
    let mut out = Vec::new();
    for line in source.lines() {
        let chars: Vec<char> = line.chars().collect();
        let mut code = String::new();
        let mut i = 0;
        while i < chars.len() {
            let next = chars.get(i + 1).copied();
            match state {
                Lexing::Str => {
                    match chars[i] {
                        '\\' => i += 1,
                        '"' => state = Lexing::Code,
                        _ => {}
                    }
                    i += 1;
                }
                Lexing::RawStr(hashes) => {
                    let closing = chars[i + 1..].iter().take_while(|c| **c == '#').count();
                    if chars[i] == '"' && closing >= hashes {
                        i += hashes;
                        state = Lexing::Code;
                    }
                    i += 1;
                }
                Lexing::BlockComment => {
                    if chars[i] == '*' && next == Some('/') {
                        i += 1;
                        state = Lexing::Code;
                    }
                    i += 1;
                }
                Lexing::Code => {
                    if let Some(hashes) = raw_string_hashes(&chars, i) {
                        state = Lexing::RawStr(hashes);
                        i += hashes + 2;
                        continue;
                    }
                    match (chars[i], next) {
                        ('/', Some('/')) => break,
                        ('/', Some('*')) => {
                            state = Lexing::BlockComment;
                            i += 2;
                        }
                        ('"', _) => {
                            state = Lexing::Str;
                            i += 1;
                        }
                        ('\'', Some('\\')) => {
                            let close = chars.iter().skip(i + 3).position(|c| *c == '\'');
                            i += close.map_or(chars.len(), |offset| offset + 4);
                        }
                        ('\'', _) if chars.get(i + 2) == Some(&'\'') => i += 3,
                        (c, _) => {
                            code.push(c);
                            i += 1;
                        }
                    }
                }
            }
        }
        out.push(code);
    }
    out
}

/// The `#` count of a raw string opening at `chars[start]`, or `None` when that is not
/// an `r` starting a raw string: one inside an identifier (a `b` prefix aside) or not
/// followed by `#`s and `"`.
fn raw_string_hashes(chars: &[char], start: usize) -> Option<usize> {
    if chars[start] != 'r' {
        return None;
    }
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    let prefix_ok = match start.checked_sub(1).map(|prev| chars[prev]) {
        None => true,
        Some('b') => start < 2 || !ident(chars[start - 2]),
        Some(prev) => !ident(prev),
    };
    let hashes = chars[start + 1..].iter().take_while(|c| **c == '#').count();
    (prefix_ok && chars.get(start + 1 + hashes) == Some(&'"')).then_some(hashes)
}

fn is_test_path(path: &str) -> bool {
    path.split('/').any(|segment| {
        let stem = segment.strip_suffix(".rs").unwrap_or(segment);
        stem.split('_').any(|word| word == "test" || word == "tests")
    })
}

fn relative(path: &Path, root: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).to_string_lossy().replace('\\', "/")
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn visit_rs_files(dir: &Path, f: &mut impl FnMut(&Path)) {
    let entries = fs::read_dir(dir).expect("read source directory");
    for entry in entries {
        let path = entry.expect("read directory entry").path();
        if path.is_dir() {
            visit_rs_files(&path, f);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            f(&path);
        }
    }
}
