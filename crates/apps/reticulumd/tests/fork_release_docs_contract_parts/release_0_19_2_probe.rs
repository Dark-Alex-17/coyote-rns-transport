// Pins over the 0.19.2 release artefacts beyond what the release contracts
// check. Those pin the heading date by shape, the absence of a `### Breaking`
// subsection on a patch bump and the version by its sites; these pins hold
// the heading to the day the release was cut and to the top of the ledger,
// the subsection set the patch release carries, the one item `### Fixed`
// names, the patch digit and semver verdict the version bullet records, the
// seventeen release-docs parts the restated include-set bullet lists, the
// interop tooling bullet reading the ledger pin in the past tense, the
// README patch list opening on the 0.19.2 block above the 0.19.1 and 0.19.0
// blocks with its Python-in-the-loop bullet, and the usage pins a consumer
// reads cold: the README block's consumer note, the patch-set ledger
// opening on this release with the id-less release patch in its legend and
// this file rowed under it, the cut commit cited in that legend and in the
// release paragraph header, the publish contract's two hand pins reading the
// release version, and the release artefacts ASCII with no plan or task id.
// One more reads the ledger against the history it ships with: the 0.19.2
// section cites exactly the commits of the release's own range, with the
// id-less release patch citing no ledger-only commit. The pins over the
// current tree, which the next release cut demotes, are the
// first-release-heading test, the ledger-opening assertion of the patch-set
// test, the README opening and `[dependencies]` snippet pins of the
// patch-list test, the crate-manifest
// version and exact publish-contract pin lines of the hand-pins test, and
// the range test, whose range runs from the previous tag to the release tag
// once that is reachable and to HEAD before; the rest hold facts about the
// 0.19.2 section itself. `first_release_heading` and
// `patchset_opening_section` are shared with the 0.18.3 probe, and the git
// and hash helpers with the 0.18.5 probe.

/// The 0.19.2 heading carries the day the release was cut and is the first
/// release heading of the CHANGELOG.
#[test]
fn release_0_19_2_heading_carries_the_release_date() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let heading = "\n## 0.19.2 - 2026-12-15\n";
    assert!(
        changelog.contains(heading),
        "the CHANGELOG should head the 0.19.2 section with its release date"
    );
    let first_release =
        first_release_heading(&changelog).expect("the CHANGELOG should carry a release heading");
    assert_eq!(
        first_release,
        heading.trim(),
        "the 0.19.2 heading should be the first release heading of the CHANGELOG"
    );
}

/// A patch release carries no `### Breaking`; the 0.19.2 section is
/// `### Changed`, `### Fixed` and nothing else.
#[test]
fn release_0_19_2_subsections_run_changed_fixed() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.2");
    let names: Vec<&str> = subsections(&section).into_iter().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        ["Changed", "Fixed"],
        "the 0.19.2 patch release carries `### Changed` and `### Fixed` only"
    );
}

/// `### Fixed` of 0.19.2 is one bullet: the Resource receiver resets its
/// retry count on a new part, citing the Python lines that restore the
/// budget, the receiver file, the test file that pins it and the
/// Python-in-the-loop proof.
#[test]
fn release_0_19_2_fixed_names_the_receiver_retry_budget() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.2");
    let fixed: Vec<String> =
        subsection_bullets(&section, "Fixed").iter().map(|bullet| joined_prose(bullet)).collect();
    assert_eq!(fixed.len(), 1, "the 0.19.2 `### Fixed` subsection carries one bullet: {fixed:#?}");
    let bullet = &fixed[0];
    assert!(
        bullet.starts_with("- The Resource receiver resets its retry count when a new part arrives"),
        "the `### Fixed` bullet opens on the retry count reset, got {bullet:?}"
    );
    for needle in [
        "`resource/receiver.rs`",
        "`RNS/Resource.py:847-852`",
        "Duplicate and out-of-window parts leave the count alone",
        "`resource/tests_timeouts_cleanup.rs`",
        "`python_rns_1_6_interop_parts/resource_retry_budget.rs`",
    ] {
        assert!(bullet.contains(needle), "the 0.19.2 `### Fixed` bullet should say {needle:?}");
    }
}

/// The 0.19.2 version bullet, the first under `### Changed`, records why the
/// bump is a patch one and the semver verdict: the baseline tag, that nothing
/// was found, the 0.19.1 precedent, the absent `### Breaking`, the gate the
/// release check runs, the probe that pins the release and the usage pins it
/// carries down to the publish contract's hand pins.
#[test]
fn release_0_19_2_version_bullet_records_the_patch_digit_and_the_semver_verdict() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.2");
    let bullets = subsection_bullets(&section, "Changed");
    let first = bullets.first().expect("the 0.19.2 `### Changed` subsection should carry bullets");
    assert!(
        first.starts_with("- The crate version is `0.19.2`"),
        "the version bullet heads `### Changed`, got {first:?}"
    );
    let bullet = joined_prose(first);
    for needle in [
        "`TRANSPORT_VERS`",
        "`cargo semver-checks` against `v0.19.1` reports 0 findings",
        "The bump is a patch one under the README policy",
        "as `0.19.1` was",
        "corrects default behaviour toward Python RNS",
        "no public item added, removed or changed",
        "no `### Breaking` subsection",
        "`tools/scripts/semver-major-findings-check.sh coyote-rns-transport-v0.19.1 0`",
        "`fork_release_docs_contract_parts/release_0_19_2_probe.rs`",
        "the usage pins a consumer reads cold",
        "two hand pins reading `0.19.2`",
    ] {
        assert!(bullet.contains(needle), "the 0.19.2 version bullet should say {needle:?}");
    }
}

/// The restated include-set bullet of 0.19.2 names all seventeen parts of
/// `fork_release_docs_contract_parts/`, this file among them, says the 0.19.1
/// range pin closes on its tag, and says the ledger label pins read `0.19.2`
/// first with no `Unreleased` label.
#[test]
fn release_0_19_2_include_set_bullet_names_the_seventeen_parts() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.2");
    let bullets = subsection_bullets(&section, "Changed");
    let bullet = joined_prose(&single_bullet_starting_with(
        &bullets,
        "- Release docs contract, test-only: `fork_release_docs_contract.rs`",
    ));
    for needle in [
        "`crate_readme_sections.rs`",
        "`readme_patch_list.rs`",
        "`release_0_17_0_probe.rs`",
        "`release_0_17_0_probe2.rs`",
        "`release_0_17_0_probe3.rs`",
        "`release_0_17_0_probe4.rs`",
        "`release_0_18_0_probe.rs`",
        "`release_0_18_1_probe.rs`",
        "`release_0_18_2_probe.rs`",
        "`release_0_18_3_probe.rs`",
        "`release_0_18_4_probe.rs`",
        "`release_0_18_5_probe.rs`",
        "`release_0_19_0_probe.rs`",
        "`release_0_19_1_probe.rs`",
        "`release_0_19_2_probe.rs`",
        "`release_notes_breaking.rs`",
        "`request_layer_api_docs.rs`",
        "closes on the `coyote-rns-transport-v0.19.1` tag and skips without it",
        "read `0.19.2` first, with no `Unreleased` label",
    ] {
        assert!(bullet.contains(needle), "the 0.19.2 include-set bullet should say {needle:?}");
    }
}

/// The interop tooling bullet of 0.19.2 describes the full-hash ledger pin's
/// cover of the reopened `## Unreleased` section in the past tense, since
/// the release tree carries no such section.
#[test]
fn release_0_19_2_interop_bullet_reads_the_ledger_pin_in_the_past_tense() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.2");
    let bullets = subsection_bullets(&section, "Changed");
    let bullet = joined_prose(&single_bullet_starting_with(
        &bullets,
        "- Interop test tooling only, no library change",
    ));
    assert!(
        bullet.contains("covered the reopened `## Unreleased` section"),
        "the interop bullet should read the ledger pin in the past tense: {bullet}"
    );
    assert!(
        !bullet.contains("admits the reopened"),
        "the interop bullet should not read the ledger pin in the present tense: {bullet}"
    );
}

/// The README 0.19.2 block, from its marker sentence to the 0.19.1 block.
fn readme_0_19_2_block(readme: &str) -> &str {
    let marker = "What `0.19.2` carries on top";
    let at = readme.find(marker).expect("the README patch list has the 0.19.2 block");
    let block = &readme[at..];
    &block[..block.find("\nWhat `0.19.1` carries on top").expect("the 0.19.1 block follows")]
}

/// The README patch list opens with the 0.19.2 block and runs 0.19.2, then
/// 0.19.1, then 0.19.0; the block names the receiver retry budget with its
/// Python cite, pinning test and Python-in-the-loop proof, and its last
/// bullet is the consumer note, which pins the release and says there is
/// nothing to opt into; the dependency snippet pins the release and no
/// 0.19.1 snippet survives.
#[test]
fn release_0_19_2_readme_patch_list_opens_on_the_block_and_its_consumer_note() {
    let readme = read_repo_file("crates/libs/rns-transport/README.md");
    let patch_list = joined_prose(crate_readme_section(&readme, "Patch list"));
    let positions: Vec<usize> = [
        "What `0.19.2` carries on top of `0.19.1`:",
        "What `0.19.1` carries on top of `0.19.0`:",
        "What `0.19.0` carries on top of `0.18.5`:",
    ]
    .iter()
    .map(|marker| {
        patch_list
            .find(marker)
            .unwrap_or_else(|| panic!("the README patch list should carry {marker:?}"))
    })
    .collect();
    assert_eq!(
        patch_list.find("What `"),
        Some(positions[0]),
        "the README patch list should open with the 0.19.2 block, not another release's"
    );
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the README patch list should run 0.19.2, 0.19.1, 0.19.0, got offsets {positions:?}"
    );

    let bullets: Vec<String> = top_level_bullets(readme_0_19_2_block(&readme))
        .iter()
        .map(|bullet| joined_prose(bullet))
        .collect();
    let body = bullets.join("\n");
    for needle in [
        "`Resource.receive_part`",
        "`RNS/Resource.py:847-852`",
        "`resource/receiver.rs`",
        "`resource/tests_timeouts_cleanup.rs`",
        "`python_rns_1_6_interop_parts/resource_retry_budget.rs`",
    ] {
        assert!(body.contains(needle), "the README 0.19.2 block should say {needle:?}");
    }
    let consumer = bullets.last().expect("the 0.19.2 block carries bullets");
    assert!(
        consumer.starts_with("- For a consumer: pin `coyote-rns-transport = \"0.19.2\"`"),
        "the 0.19.2 block ends with the consumer note, got {consumer:?}"
    );
    assert!(
        consumer.contains("there is nothing to opt into"),
        "the consumer note should say there is nothing to opt into: {consumer}"
    );

    let snippet = "coyote-rns-transport = \"0.19.2\"";
    assert!(
        readme.contains(&format!("[dependencies]\n{snippet}\n")),
        "the README dependency snippet should pin {snippet:?}"
    );
    assert!(
        !readme.contains("[dependencies]\ncoyote-rns-transport = \"0.19.1\""),
        "the README dependency snippet should no longer pin 0.19.1"
    );
}

/// The `## 0.19.2 (upstream 0.14.0)` section of the patch-set ledger,
/// heading line included, up to the next `## ` heading, wherever the
/// section sits below a reopened `## Unreleased` stub.
fn patchset_0_19_2_section(ledger: &str) -> &str {
    let heading = "\n## 0.19.2 (upstream 0.14.0)\n";
    let start = ledger.find(heading).expect("the patch-set ledger has the 0.19.2 section") + 1;
    let section = &ledger[start..];
    match section[3..].find("\n## ") {
        Some(end) => &section[..end + 3],
        None => section,
    }
}

/// The first release section of the patch-set ledger is
/// `## 0.19.2 (upstream 0.14.0)`; it opens on the files changed since
/// `0.19.1`, its legend names the id-less `release 0.19.2` patch and cites
/// the cut commit `8a8a3942` both there and in the release paragraph header,
/// and the table rows this file under `release 0.19.2`. The citations are
/// `contains` checks so the ledger may cite later commits too; the only
/// commits this pin cannot name are the ones that touch this file.
#[test]
fn release_0_19_2_patchset_opens_on_the_release_patch() {
    let ledger = read_repo_file("docs/fork/PATCHSET.md");
    let section = patchset_opening_section(&ledger);
    assert_eq!(
        section.lines().next(),
        Some("## 0.19.2 (upstream 0.14.0)"),
        "the first release section of the patch-set ledger should be 0.19.2"
    );
    let prose = joined_prose(section);
    assert!(
        prose.contains("Every file changed since the `0.19.1` release"),
        "the 0.19.2 section opens on the files changed since 0.19.1"
    );
    let release_marker = "The `release 0.19.2` patch carries no other id and is fork";
    let release_legend_start =
        prose.find(release_marker).expect("the 0.19.2 legend names the id-less release patch");
    let release_legend = &prose[release_legend_start + release_marker.len()..];
    let release_legend = &release_legend[..release_legend.find('.').expect("sentence end")];
    assert!(
        release_legend.contains("`8a8a3942`"),
        "the `release 0.19.2` legend should cite the cut commit: {release_legend}"
    );
    let release_label = ": release 0.19.2.";
    let release_header_end =
        prose.find(release_label).expect("the release paragraph header carries its label");
    let release_header_start = prose[..release_header_end]
        .rfind("Fork commit")
        .expect("the release paragraph header opens on `Fork commit`");
    let release_header = &prose[release_header_start..release_header_end];
    assert!(
        release_header.contains("`8a8a3942`"),
        "the release paragraph header should cite the cut commit: {release_header}"
    );
    assert!(
        section.lines().any(|line| {
            line == "| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_19_2_probe.rs` | release 0.19.2 |"
        }),
        "the 0.19.2 table should row this probe under `release 0.19.2`"
    );
}

/// The publish contract's two hand pins (the bare version and the manifest
/// line) read the release version with no stale 0.19.1 pin beside them, the
/// crate manifest declares it, and the root `VERSION` file stays.
#[test]
fn release_0_19_2_publish_contract_hand_pins_read_the_release_version() {
    let contract = read_repo_file("crates/apps/reticulumd/tests/fork_publish_contract.rs");
    assert!(
        contract.lines().count() <= 1200,
        "fork_publish_contract.rs stays within the 1200-line test policy"
    );
    for pin in [r#""0.19.2","#, r#""version = \"0.19.2\"","#] {
        let count = contract.lines().map(str::trim).filter(|line| *line == pin).count();
        assert_eq!(
            count, 1,
            "the publish contract carries the hand pin line {pin} exactly once, got {count}"
        );
    }
    assert!(
        !contract.contains("0.19.1\""),
        "no stale 0.19.1 hand pin survives in the publish contract"
    );
    let manifest = read_repo_file("crates/libs/rns-transport/Cargo.toml");
    assert!(manifest.contains("\nversion = \"0.19.2\"\n"), "the crate manifest declares 0.19.2");
    assert_eq!(read_repo_file("VERSION").trim(), "0.14.0", "the root VERSION file stays");
}

/// The 0.19.2 README block, CHANGELOG section and patch-set section are
/// plain ASCII and carry no plan or task id: a consumer reads the release
/// artefacts without the planning vocabulary the commit messages may carry.
#[test]
fn release_0_19_2_artefacts_are_ascii_and_carry_no_plan_ids() {
    let readme = read_repo_file("crates/libs/rns-transport/README.md");
    let block = readme_0_19_2_block(&readme);
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.2");
    let ledger = read_repo_file("docs/fork/PATCHSET.md");
    let patchset = patchset_0_19_2_section(&ledger);
    let plan_ids = [concat!("TASK", "-"), concat!("PLAN", "-")];
    for (name, text) in [
        ("README 0.19.2 block", block),
        ("CHANGELOG 0.19.2 section", section.as_str()),
        ("PATCHSET 0.19.2 section", patchset),
    ] {
        let non_ascii: Vec<(usize, &str)> = text
            .lines()
            .enumerate()
            .filter(|(_, line)| !line.is_ascii())
            .map(|(index, line)| (index + 1, line))
            .collect();
        assert!(non_ascii.is_empty(), "{name} should be ASCII, got {non_ascii:?}");
        for id in plan_ids {
            let hits: Vec<&str> = text.lines().filter(|line| line.contains(id)).collect();
            assert!(hits.is_empty(), "{name} should carry no `{id}` ids, got {hits:?}");
        }
    }
}

/// The 0.19.2 patch-set section cites exactly the commits of its range:
/// every short hash in its legend, patch headers and narratives is a commit
/// reachable from the `coyote-rns-transport-v0.19.2` tag when that is
/// reachable from HEAD, else from HEAD, and not from the
/// `coyote-rns-transport-v0.19.1` tag; every commit in that range that
/// touched a file other than the two ledgers (`CHANGELOG.md`,
/// `PATCHSET.md`) is cited at least once, and the id-less `release 0.19.2`
/// patch cites no ledger-only commit. Skips, in so many words, on a
/// checkout without the previous tag.
#[test]
fn release_0_19_2_ledger_cites_exactly_the_commits_of_its_range() {
    let previous = "coyote-rns-transport-v0.19.1";
    let release = "coyote-rns-transport-v0.19.2";
    if is_ancestor_of(previous, "HEAD") != Some(true) {
        eprintln!("skipping: tag {previous} is not reachable from HEAD in this checkout");
        return;
    }
    // Once the release tag is reachable the range closes on it: later
    // commits belong to the next section. Before the tag exists the tree is
    // the release in progress and HEAD closes the range.
    let head = if is_ancestor_of(release, "HEAD") == Some(true) { release } else { "HEAD" };
    let ledger = read_repo_file("docs/fork/PATCHSET.md");
    let section = patchset_0_19_2_section(&ledger);
    let hashes = cited_short_hashes(section);
    assert!(!hashes.is_empty(), "the 0.19.2 section cites the commits of its range");
    let mut wrong: Vec<String> = Vec::new();
    for hash in &hashes {
        match (is_ancestor_of(hash, head), is_ancestor_of(hash, previous)) {
            (Some(true), Some(false)) => {}
            (None, _) | (_, None) => wrong.push(format!("`{hash}` does not resolve to a commit")),
            (Some(false), _) => wrong.push(format!("`{hash}` is not reachable from {head}")),
            (_, Some(true)) => wrong.push(format!("`{hash}` was already released in {previous}")),
        }
    }
    assert!(
        wrong.is_empty(),
        "the 0.19.2 ledger should cite only {previous}..{head} commits:\n{}",
        wrong.join("\n")
    );

    let ledgers = ["crates/libs/rns-transport/CHANGELOG.md", "docs/fork/PATCHSET.md"];
    let ledger_only = |hash: &str| {
        git_lines(&["show", "--name-only", "--format=", hash])
            .iter()
            .all(|file| ledgers.contains(&file.as_str()))
    };
    let range = format!("{previous}..{head}");
    let uncited: Vec<String> =
        git_lines(&["rev-list", "--no-merges", "--abbrev-commit", "--abbrev=8", &range])
            .into_iter()
            .filter(|hash| !ledger_only(hash) && !hashes.contains(&hash.as_str()))
            .collect();
    assert!(
        uncited.is_empty(),
        "every {range} commit that touched more than the ledgers should be cited by the 0.19.2 \
         section:\n{}",
        uncited.join("\n")
    );

    let release_marker = "The `release 0.19.2` patch carries no other id and is fork";
    let prose = joined_prose(section);
    let legend =
        &prose[prose.find(release_marker).expect("the release legend") + release_marker.len()..];
    let legend = &legend[..legend.find('.').expect("the legend sentence ends")];
    for hash in cited_short_hashes(legend) {
        assert!(
            !ledger_only(hash),
            "the `release 0.19.2` patch cites `{hash}`, a ledger-only commit the 0.19.0 and \
             0.19.1 precedents leave out of the patch headers"
        );
    }
}
