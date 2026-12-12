// Pins over the 0.19.1 release artefacts beyond what the release contracts
// check. Those pin the heading date by shape, the absence of a `### Breaking`
// subsection on a patch bump and the version by its sites; these pins hold
// the heading to the day the release was cut and to the top of the ledger,
// the subsection set an additive patch release carries, the one item
// `### Added` names, the patch digit and semver verdict the version bullet
// records, the sixteen release-docs parts the restated include-set bullet
// lists, the README patch list opening on the 0.19.1 block above the 0.19.0
// and 0.18.5 blocks with its Python-in-the-loop bullet, and the usage pins a
// consumer reads cold: the README block's consumer note, the patch-set
// ledger opening on this release with the id-less release patch in its
// legend and this file rowed under it, the cut commit cited in that legend
// and in the release paragraph header, the publish contract's two hand pins
// reading the release version, and the release artefacts ASCII with no plan
// or task id. One more reads the ledger against the history it ships with:
// the 0.19.1 section cites exactly the commits of the release's own range,
// with the id-less release patch citing no ledger-only commit. The pins over
// the current tree, which the next release cut demotes, are the
// first-release-heading test, the ledger-opening assertion of the patch-set
// test, the README opening and
// `[dependencies]` snippet pins of the patch-list test, the crate-manifest
// version and exact publish-contract pin lines of the hand-pins test, and
// the range test, whose range runs from the previous tag to the release tag
// once that is reachable and to HEAD before; the rest hold facts about the
// 0.19.1 section itself. `first_release_heading` and
// `patchset_opening_section` are shared with the 0.18.3 probe, and the git
// and hash helpers with the 0.18.5 probe.

/// The 0.19.1 heading carries the day the release was cut and is the first
/// release heading of the CHANGELOG.
#[test]
fn release_0_19_1_heading_carries_the_release_date() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let heading = "\n## 0.19.1 - 2026-12-12\n";
    assert!(
        changelog.contains(heading),
        "the CHANGELOG should head the 0.19.1 section with its release date"
    );
    let first_release =
        first_release_heading(&changelog).expect("the CHANGELOG should carry a release heading");
    assert_eq!(
        first_release,
        heading.trim(),
        "the 0.19.1 heading should be the first release heading of the CHANGELOG"
    );
}

/// An additive patch release carries no `### Breaking`; the 0.19.1 section
/// is `### Added`, `### Changed` and nothing else.
#[test]
fn release_0_19_1_subsections_run_added_changed() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.1");
    let names: Vec<&str> = subsections(&section).into_iter().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        ["Added", "Changed"],
        "an additive patch release carries `### Added` and `### Changed` only"
    );
}

/// `### Added` of 0.19.1 is one bullet opening on `InboundRequest::data_bytes`,
/// naming the owned `into_parts_with_bytes` and citing the Python line that
/// reads the request body.
#[test]
fn release_0_19_1_added_names_the_request_body_bytes() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.1");
    let added: Vec<String> =
        subsection_bullets(&section, "Added").iter().map(|bullet| joined_prose(bullet)).collect();
    assert_eq!(added.len(), 1, "the 0.19.1 `### Added` subsection carries one bullet: {added:#?}");
    let bullet = &added[0];
    assert!(
        bullet.starts_with("- `InboundRequest::data_bytes(&self) -> &[u8]`"),
        "the `### Added` bullet opens on `data_bytes`, got {bullet:?}"
    );
    for needle in [
        "`InboundRequest::into_parts_with_bytes(self) -> (rmpv::Value, Vec<u8>, \
         ResponseOutcomeTracker)`",
        "`RNS/Link.py:808`",
        "never re-encoded",
        "`bin32`",
        "`data()`, `into_data()`, `into_parts()` and the public API of `RequestFrame` are \
         unchanged",
    ] {
        assert!(bullet.contains(needle), "the 0.19.1 `### Added` bullet should say {needle:?}");
    }
}

/// The 0.19.1 version bullet, the first under `### Changed`, records why the
/// bump is a patch one and the semver verdict: the baseline tag, that nothing
/// was found, the 0.18.5 precedent, the absent `### Breaking`, the gate the
/// release check runs, the probe that pins the release and the usage pins it
/// carries down to the publish contract's hand pins.
#[test]
fn release_0_19_1_version_bullet_records_the_patch_digit_and_the_semver_verdict() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.1");
    let bullets = subsection_bullets(&section, "Changed");
    let first = bullets.first().expect("the 0.19.1 `### Changed` subsection should carry bullets");
    assert!(
        first.starts_with("- The crate version is `0.19.1`"),
        "the version bullet heads `### Changed`, got {first:?}"
    );
    let bullet = joined_prose(first);
    for needle in [
        "`TRANSPORT_VERS`",
        "`cargo semver-checks` against `v0.19.0` reports 0 findings",
        "The bump is a patch one under the README policy",
        "as `0.18.5` was",
        "additive API a consumer need not opt into",
        "no public item removed or changed",
        "no `### Breaking` subsection",
        "`tools/scripts/semver-major-findings-check.sh coyote-rns-transport-v0.19.0 0`",
        "`fork_release_docs_contract_parts/release_0_19_1_probe.rs`",
        "the usage pins a consumer reads cold",
        "two hand pins reading `0.19.1`",
    ] {
        assert!(bullet.contains(needle), "the 0.19.1 version bullet should say {needle:?}");
    }
}

/// The restated include-set bullet of 0.19.1 names all sixteen parts of
/// `fork_release_docs_contract_parts/`, this file among them, and says the
/// ledger label pins read `0.19.1` first with no `Unreleased` label.
#[test]
fn release_0_19_1_include_set_bullet_names_the_sixteen_parts() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.1");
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
        "`release_notes_breaking.rs`",
        "`request_layer_api_docs.rs`",
        "read `0.19.1` first, with no `Unreleased` label",
    ] {
        assert!(bullet.contains(needle), "the 0.19.1 include-set bullet should say {needle:?}");
    }
}

/// The README 0.19.1 block, from its marker sentence to the 0.19.0 block.
fn readme_0_19_1_block(readme: &str) -> &str {
    let marker = "What `0.19.1` carries on top";
    let at = readme.find(marker).expect("the README patch list has the 0.19.1 block");
    let block = &readme[at..];
    &block[..block.find("\nWhat `0.19.0` carries on top").expect("the 0.19.0 block follows")]
}

/// The README patch list opens with the 0.19.1 block and runs 0.19.1, then
/// 0.19.0, then 0.18.5; the block names `data_bytes` and
/// `into_parts_with_bytes` with their loopback and Python-in-the-loop
/// proofs, and its last bullet is the consumer note, which
/// pins the release and says there is nothing to opt into; the dependency
/// snippet pins the release and no 0.19.0 snippet survives.
#[test]
fn release_0_19_1_readme_patch_list_opens_on_the_block_and_its_consumer_note() {
    let readme = read_repo_file("crates/libs/rns-transport/README.md");
    let patch_list = joined_prose(crate_readme_section(&readme, "Patch list"));
    let positions: Vec<usize> = [
        "What `0.19.1` carries on top of `0.19.0`:",
        "What `0.19.0` carries on top of `0.18.5`:",
        "What `0.18.5` carries on top of `0.18.4`:",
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
        "the README patch list should open with the 0.19.1 block, not another release's"
    );
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the README patch list should run 0.19.1, 0.19.0, 0.18.5, got offsets {positions:?}"
    );

    let bullets: Vec<String> = top_level_bullets(readme_0_19_1_block(&readme))
        .iter()
        .map(|bullet| joined_prose(bullet))
        .collect();
    let body = bullets.join("\n");
    for needle in [
        "`InboundRequest::data_bytes()`",
        "`InboundRequest::into_parts_with_bytes()`",
        "`RNS/Link.py:808`",
        "`transport/tests_parts/two_transport_loopback_requests_data_bytes.rs`",
        "`python_rns_1_6_interop_parts/requests.rs`",
    ] {
        assert!(body.contains(needle), "the README 0.19.1 block should say {needle:?}");
    }
    let consumer = bullets.last().expect("the 0.19.1 block carries bullets");
    assert!(
        consumer.starts_with("- For a consumer: pin `coyote-rns-transport = \"0.19.1\"`"),
        "the 0.19.1 block ends with the consumer note, got {consumer:?}"
    );
    assert!(
        consumer.contains("there is nothing to opt into"),
        "the consumer note should say there is nothing to opt into: {consumer}"
    );

    let snippet = "coyote-rns-transport = \"0.19.1\"";
    assert!(
        readme.contains(&format!("[dependencies]\n{snippet}\n")),
        "the README dependency snippet should pin {snippet:?}"
    );
    assert!(
        !readme.contains("[dependencies]\ncoyote-rns-transport = \"0.19.0\""),
        "the README dependency snippet should no longer pin 0.19.0"
    );
}

/// The `## 0.19.1 (upstream 0.14.0)` section of the patch-set ledger,
/// heading line included, up to the next `## ` heading, wherever the
/// section sits below a reopened `## Unreleased` stub.
fn patchset_0_19_1_section(ledger: &str) -> &str {
    let heading = "\n## 0.19.1 (upstream 0.14.0)\n";
    let start = ledger.find(heading).expect("the patch-set ledger has the 0.19.1 section") + 1;
    let section = &ledger[start..];
    match section[3..].find("\n## ") {
        Some(end) => &section[..end + 3],
        None => section,
    }
}

/// The first release section of the patch-set ledger is
/// `## 0.19.1 (upstream 0.14.0)`; it opens on the files changed since
/// `0.19.0`, its legend names the id-less `release 0.19.1` patch and cites
/// the cut commit `e6b01206` both there and in the release paragraph header,
/// and the table rows this file under `release 0.19.1`. The citations are
/// `contains` checks so the ledger may cite later commits too; the only
/// commits this pin cannot name are the ones that touch this file.
#[test]
fn release_0_19_1_patchset_opens_on_the_release_patch() {
    let ledger = read_repo_file("docs/fork/PATCHSET.md");
    let section = patchset_opening_section(&ledger);
    assert_eq!(
        section.lines().next(),
        Some("## 0.19.1 (upstream 0.14.0)"),
        "the first release section of the patch-set ledger should be 0.19.1"
    );
    let prose = joined_prose(section);
    assert!(
        prose.contains("Every file changed since the `0.19.0` release"),
        "the 0.19.1 section opens on the files changed since 0.19.0"
    );
    let release_marker = "The `release 0.19.1` patch carries no other id and is fork";
    let release_legend_start =
        prose.find(release_marker).expect("the 0.19.1 legend names the id-less release patch");
    let release_legend = &prose[release_legend_start + release_marker.len()..];
    let release_legend = &release_legend[..release_legend.find('.').expect("sentence end")];
    assert!(
        release_legend.contains("`e6b01206`"),
        "the `release 0.19.1` legend should cite the cut commit: {release_legend}"
    );
    let release_label = ": release 0.19.1.";
    let release_header_end =
        prose.find(release_label).expect("the release paragraph header carries its label");
    let release_header_start = prose[..release_header_end]
        .rfind("Fork commit")
        .expect("the release paragraph header opens on `Fork commit`");
    let release_header = &prose[release_header_start..release_header_end];
    assert!(
        release_header.contains("`e6b01206`"),
        "the release paragraph header should cite the cut commit: {release_header}"
    );
    assert!(
        section.lines().any(|line| {
            line == "| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_19_1_probe.rs` | release 0.19.1 |"
        }),
        "the 0.19.1 table should row this probe under `release 0.19.1`"
    );
}

/// The publish contract's two hand pins (the bare version and the manifest
/// line) read the release version with no stale 0.19.0 pin beside them, the
/// crate manifest declares it, and the root `VERSION` file stays.
#[test]
fn release_0_19_1_publish_contract_hand_pins_read_the_release_version() {
    let contract = read_repo_file("crates/apps/reticulumd/tests/fork_publish_contract.rs");
    assert!(
        contract.lines().count() <= 1200,
        "fork_publish_contract.rs stays within the 1200-line test policy"
    );
    for pin in [r#""0.19.1","#, r#""version = \"0.19.1\"","#] {
        let count = contract.lines().map(str::trim).filter(|line| *line == pin).count();
        assert_eq!(
            count, 1,
            "the publish contract carries the hand pin line {pin} exactly once, got {count}"
        );
    }
    assert!(
        !contract.contains("0.19.0\""),
        "no stale 0.19.0 hand pin survives in the publish contract"
    );
    let manifest = read_repo_file("crates/libs/rns-transport/Cargo.toml");
    assert!(manifest.contains("\nversion = \"0.19.1\"\n"), "the crate manifest declares 0.19.1");
    assert_eq!(read_repo_file("VERSION").trim(), "0.14.0", "the root VERSION file stays");
}

/// The 0.19.1 README block, CHANGELOG section and patch-set section are
/// plain ASCII and carry no plan or task id: a consumer reads the release
/// artefacts without the planning vocabulary the commit messages may carry.
#[test]
fn release_0_19_1_artefacts_are_ascii_and_carry_no_plan_ids() {
    let readme = read_repo_file("crates/libs/rns-transport/README.md");
    let block = readme_0_19_1_block(&readme);
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.1");
    let ledger = read_repo_file("docs/fork/PATCHSET.md");
    let patchset = patchset_0_19_1_section(&ledger);
    let plan_ids = [concat!("TASK", "-"), concat!("PLAN", "-")];
    for (name, text) in [
        ("README 0.19.1 block", block),
        ("CHANGELOG 0.19.1 section", section.as_str()),
        ("PATCHSET 0.19.1 section", patchset),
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

/// The 0.19.1 patch-set section cites exactly the commits of its range:
/// every short hash in its legend, patch headers and narratives is a commit
/// reachable from the `coyote-rns-transport-v0.19.1` tag when that is
/// reachable from HEAD, else from HEAD, and not from the
/// `coyote-rns-transport-v0.19.0` tag; every commit in that range that
/// touched a file other than the two ledgers (`CHANGELOG.md`,
/// `PATCHSET.md`) is cited at least once, and the id-less `release 0.19.1`
/// patch cites no ledger-only commit. Skips, in so many words, on a
/// checkout without the previous tag.
#[test]
fn release_0_19_1_ledger_cites_exactly_the_commits_of_its_range() {
    let previous = "coyote-rns-transport-v0.19.0";
    let release = "coyote-rns-transport-v0.19.1";
    if is_ancestor_of(previous, "HEAD") != Some(true) {
        eprintln!("skipping: tag {previous} is not reachable from HEAD in this checkout");
        return;
    }
    // Once the release tag is reachable the range closes on it: later
    // commits belong to the next section. Before the tag exists the tree is
    // the release in progress and HEAD closes the range.
    let head = if is_ancestor_of(release, "HEAD") == Some(true) { release } else { "HEAD" };
    let ledger = read_repo_file("docs/fork/PATCHSET.md");
    let section = patchset_0_19_1_section(&ledger);
    let hashes = cited_short_hashes(section);
    assert!(!hashes.is_empty(), "the 0.19.1 section cites the commits of its range");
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
        "the 0.19.1 ledger should cite only {previous}..{head} commits:\n{}",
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
        "every {range} commit that touched more than the ledgers should be cited by the 0.19.1 \
         section:\n{}",
        uncited.join("\n")
    );

    let release_marker = "The `release 0.19.1` patch carries no other id and is fork";
    let prose = joined_prose(section);
    let legend =
        &prose[prose.find(release_marker).expect("the release legend") + release_marker.len()..];
    let legend = &legend[..legend.find('.').expect("the legend sentence ends")];
    for hash in cited_short_hashes(legend) {
        assert!(
            !ledger_only(hash),
            "the `release 0.19.1` patch cites `{hash}`, a ledger-only commit the 0.18.5 and \
             0.19.0 precedents leave out of the patch headers"
        );
    }
}
