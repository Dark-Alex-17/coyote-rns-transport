// Pins over the 0.19.0 release artefacts beyond what the release contracts
// check. Those pin the heading date by shape, the `### Breaking` subsection
// a minor bump opens with and the version by its sites; these pins hold the
// heading to the day the release was cut and to the top of the ledger, the
// subsection set the release carries, a `Migration:` clause on every
// `### Breaking` bullet and the three breaks a consumer most likely meets
// named there, the minor digit and semver verdict the version bullet
// records, the fifteen release-docs parts the restated include-set bullet
// lists, the README patch list opening on the 0.19.0 block above the 0.18.5
// and 0.18.4 blocks, and the usage pins a consumer reads cold: the README
// block's consumer note with the stamp policy escape hatch and the
// receiver-first upgrade order, the patch-set ledger opening on this release
// with the id-less release patch in its legend and this file rowed under it,
// the cut commit cited in that legend and in the release paragraph header,
// the publish contract's two hand pins reading the release version, the
// release artefacts ASCII with no plan or task id, and the divergence
// register naming the RNS 1.6.2 reference commit. One more reads the ledger
// against the history it ships with: the 0.19.0 section cites exactly the
// commits of the release's own range, with the id-less release patch citing
// no ledger-only commit. The pins over the current tree, which the next
// release cut demotes, are the first-release-heading test, the
// ledger-opening assertion of the patch-set test, the README opening and
// `[dependencies]` snippet pins of the patch-list test, the crate-manifest
// version and exact publish-contract pin lines of the hand-pins test, and
// the range test, whose range runs from the previous tag to the release tag
// once that is reachable and to HEAD before; the rest hold facts about the
// 0.19.0 section itself. `first_release_heading` and
// `patchset_opening_section` are shared with the 0.18.3 probe, and the git
// and hash helpers with the 0.18.5 probe.

/// The 0.19.0 heading carries the day the release was cut and is the first
/// release heading of the CHANGELOG.
#[test]
fn release_0_19_0_heading_carries_the_release_date() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let heading = "\n## 0.19.0 - 2026-12-11\n";
    assert!(
        changelog.contains(heading),
        "the CHANGELOG should head the 0.19.0 section with its release date"
    );
    let first_release =
        first_release_heading(&changelog).expect("the CHANGELOG should carry a release heading");
    assert_eq!(
        first_release,
        heading.trim(),
        "the 0.19.0 heading should be the first release heading of the CHANGELOG"
    );
}

/// A minor release that breaks the API opens with `### Breaking`; the 0.19.0
/// section is `### Breaking`, `### Added`, `### Changed` and nothing else.
#[test]
fn release_0_19_0_subsections_run_breaking_added_changed() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.0");
    let names: Vec<&str> = subsections(&section).into_iter().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        ["Breaking", "Added", "Changed"],
        "the 0.19.0 release carries `### Breaking`, `### Added` and `### Changed` only"
    );
}

/// Every `### Breaking` bullet of 0.19.0 carries a `Migration:` clause, and
/// the subsection names the three breaks a consumer most likely meets:
/// `AnnounceEvent::app_data` arriving with the stamp stripped, the removed
/// `initial_autoconnect` and the removed `RequestedAtNotF64`. Removing that
/// variant left the other `FrameDecodeError` discriminants where 0.18.5 had
/// them, so no bullet claims a discriminant shift.
#[test]
fn release_0_19_0_breaking_bullets_carry_a_migration_each() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.0");
    let breaking: Vec<String> = subsection_bullets(&section, "Breaking")
        .iter()
        .map(|bullet| joined_prose(bullet))
        .collect();
    assert!(breaking.len() >= 15, "the 0.19.0 `### Breaking` lists every break: {breaking:#?}");
    for bullet in &breaking {
        assert!(
            bullet.contains("Migration:"),
            "every breaking bullet needs `Migration:`: {bullet}"
        );
        assert!(
            !bullet.contains("discriminant"),
            "no 0.19.0 breaking bullet claims a discriminant shift: {bullet}"
        );
    }
    let body = breaking.join("\n");
    for needle in [
        "`transport::AnnounceEvent::app_data`",
        "`initial_autoconnect`",
        "`destination::request::FrameDecodeError::RequestedAtNotF64` is removed",
        "Migration: upgrade receivers first.",
    ] {
        assert!(body.contains(needle), "the 0.19.0 `### Breaking` should say {needle:?}");
    }
}

/// The 0.19.0 version bullet, the first under `### Changed`, records why the
/// bump is a minor one and the semver verdict: the baseline tag, the ten
/// major lints by name, the gate the release check runs and the probe that
/// pins the release.
#[test]
fn release_0_19_0_version_bullet_records_the_minor_digit_and_the_semver_verdict() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.0");
    let bullets = subsection_bullets(&section, "Changed");
    let first = bullets.first().expect("the 0.19.0 `### Changed` subsection should carry bullets");
    assert!(
        first.starts_with("- The crate version is `0.19.0`"),
        "the version bullet heads `### Changed`, got {first:?}"
    );
    let bullet = joined_prose(first);
    for needle in [
        "`TRANSPORT_VERS`",
        "The bump is a minor one under the README policy",
        "breaks the public API in the ways `### Breaking` lists",
        "`cargo semver-checks` against `v0.18.5` reports 10 major findings and 0 minor",
        "`auto_trait_impl_removed`",
        "`constructible_struct_adds_field`",
        "`derive_trait_impl_removed`",
        "`enum_marked_non_exhaustive`",
        "`enum_variant_missing`",
        "`function_missing`",
        "`function_parameter_count_changed`",
        "`inherent_method_missing`",
        "`struct_marked_non_exhaustive`",
        "`struct_pub_field_missing`",
        "`tools/scripts/semver-major-findings-check.sh coyote-rns-transport-v0.18.5 10`",
        "`fork_release_docs_contract_parts/release_0_19_0_probe.rs`",
        "two hand pins reading `0.19.0`",
    ] {
        assert!(bullet.contains(needle), "the 0.19.0 version bullet should say {needle:?}");
    }
    assert!(
        !bullet.contains("enum_no_repr_variant_discriminant_changed"),
        "the 0.19.0 run reports no discriminant lint"
    );
}

/// The restated include-set bullet of 0.19.0 names all fifteen parts of
/// `fork_release_docs_contract_parts/`, this file among them, and says the
/// ledger label pins read `0.19.0` first with no `Unreleased` label.
#[test]
fn release_0_19_0_include_set_bullet_names_the_fifteen_parts() {
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.0");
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
        "`release_notes_breaking.rs`",
        "`request_layer_api_docs.rs`",
        "read `0.19.0` first, with no `Unreleased` label",
    ] {
        assert!(bullet.contains(needle), "the 0.19.0 include-set bullet should say {needle:?}");
    }
}

/// The README 0.19.0 block, from its marker sentence to the 0.18.5 block.
fn readme_0_19_0_block(readme: &str) -> &str {
    let marker = "What `0.19.0` carries on top";
    let at = readme.find(marker).expect("the README patch list has the 0.19.0 block");
    let block = &readme[at..];
    &block[..block.find("\nWhat `0.18.5` carries on top").expect("the 0.18.5 block follows")]
}

/// The README patch list opens with the 0.19.0 block and runs 0.19.0, then
/// 0.18.5, then 0.18.4; the block's last bullet is the consumer note, which
/// pins the release, sends the reader to `### Breaking`, says stamps are
/// enforced by default with the `StampPolicy` escape hatch, and orders the
/// upgrade receivers first; the dependency snippet pins the release and no
/// 0.18.5 snippet survives.
#[test]
fn release_0_19_0_readme_patch_list_opens_on_the_block_and_its_consumer_note() {
    let readme = read_repo_file("crates/libs/rns-transport/README.md");
    let patch_list = joined_prose(crate_readme_section(&readme, "Patch list"));
    let positions: Vec<usize> = [
        "What `0.19.0` carries on top of `0.18.5`:",
        "What `0.18.5` carries on top of `0.18.4`:",
        "What `0.18.4` carries on top of `0.18.3`:",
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
        "the README patch list should open with the 0.19.0 block, not another release's"
    );
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the README patch list should run 0.19.0, 0.18.5, 0.18.4, got offsets {positions:?}"
    );

    let bullets: Vec<String> = top_level_bullets(readme_0_19_0_block(&readme))
        .iter()
        .map(|bullet| joined_prose(bullet))
        .collect();
    let consumer = bullets.last().expect("the 0.19.0 block carries bullets");
    assert!(
        consumer.starts_with("- For a consumer: pin `coyote-rns-transport = \"0.19.0\"`"),
        "the 0.19.0 block ends with the consumer note, got {consumer:?}"
    );
    for needle in [
        "`### Breaking` in `CHANGELOG.md`",
        "Stamps are emitted and enforced by default",
        "`StampPolicy::python_1_6_2().enforce(false)`",
        "`StampPolicy::disabled()`",
        "Upgrade resource receivers before senders",
        "below a 500-byte MTU",
    ] {
        assert!(consumer.contains(needle), "the consumer note should say {needle:?}: {consumer}");
    }

    let snippet = "coyote-rns-transport = \"0.19.0\"";
    assert!(
        readme.contains(&format!("[dependencies]\n{snippet}\n")),
        "the README dependency snippet should pin {snippet:?}"
    );
    assert!(
        !readme.contains("[dependencies]\ncoyote-rns-transport = \"0.18.5\""),
        "the README dependency snippet should no longer pin 0.18.5"
    );
}

/// The `## 0.19.0 (upstream 0.14.0)` section of the patch-set ledger,
/// heading line included, up to the next `## ` heading, wherever the
/// section sits below a reopened `## Unreleased` stub.
fn patchset_0_19_0_section(ledger: &str) -> &str {
    let heading = "\n## 0.19.0 (upstream 0.14.0)\n";
    let start = ledger.find(heading).expect("the patch-set ledger has the 0.19.0 section") + 1;
    let section = &ledger[start..];
    match section[3..].find("\n## ") {
        Some(end) => &section[..end + 3],
        None => section,
    }
}

/// The first release section of the patch-set ledger is
/// `## 0.19.0 (upstream 0.14.0)`; it opens on the files changed since
/// `0.18.5`, its legend names the id-less `release 0.19.0` patch and cites
/// the cut commit `f0f2df5b` both there and in the release paragraph header,
/// and the table rows this file under `release 0.19.0`. The citations are
/// `contains` checks so the ledger may cite later commits too; the only
/// commits this pin cannot name are the ones that touch this file.
#[test]
fn release_0_19_0_patchset_opens_on_the_release_patch() {
    let ledger = read_repo_file("docs/fork/PATCHSET.md");
    let section = patchset_opening_section(&ledger);
    assert_eq!(
        section.lines().next(),
        Some("## 0.19.0 (upstream 0.14.0)"),
        "the first release section of the patch-set ledger should be 0.19.0"
    );
    let prose = joined_prose(section);
    assert!(
        prose.contains("Every file changed since the `0.18.5` release"),
        "the 0.19.0 section opens on the files changed since 0.18.5"
    );
    let release_marker = "The `release 0.19.0` patch carries no other id and is fork";
    let release_legend_start =
        prose.find(release_marker).expect("the 0.19.0 legend names the id-less release patch");
    let release_legend = &prose[release_legend_start + release_marker.len()..];
    let release_legend = &release_legend[..release_legend.find('.').expect("sentence end")];
    assert!(
        release_legend.contains("`f0f2df5b`"),
        "the `release 0.19.0` legend should cite the cut commit: {release_legend}"
    );
    let release_label = ": release 0.19.0.";
    let release_header_end =
        prose.find(release_label).expect("the release paragraph header carries its label");
    let release_header_start = prose[..release_header_end]
        .rfind("Fork commit")
        .expect("the release paragraph header opens on `Fork commit`");
    let release_header = &prose[release_header_start..release_header_end];
    assert!(
        release_header.contains("`f0f2df5b`"),
        "the release paragraph header should cite the cut commit: {release_header}"
    );
    assert!(
        section.lines().any(|line| {
            line == "| `crates/apps/reticulumd/tests/fork_release_docs_contract_parts/release_0_19_0_probe.rs` | release 0.19.0 |"
        }),
        "the 0.19.0 table should row this probe under `release 0.19.0`"
    );
}

/// The publish contract's two hand pins (the bare version and the manifest
/// line) read the release version with no stale 0.18.5 pin beside them, the
/// crate manifest declares it, and the root `VERSION` file stays.
#[test]
fn release_0_19_0_publish_contract_hand_pins_read_the_release_version() {
    let contract = read_repo_file("crates/apps/reticulumd/tests/fork_publish_contract.rs");
    assert!(
        contract.lines().count() <= 1200,
        "fork_publish_contract.rs stays within the 1200-line test policy"
    );
    for pin in [r#""0.19.0","#, r#""version = \"0.19.0\"","#] {
        let count = contract.lines().map(str::trim).filter(|line| *line == pin).count();
        assert_eq!(
            count, 1,
            "the publish contract carries the hand pin line {pin} exactly once, got {count}"
        );
    }
    assert!(
        !contract.contains("0.18.5\""),
        "no stale 0.18.5 hand pin survives in the publish contract"
    );
    let manifest = read_repo_file("crates/libs/rns-transport/Cargo.toml");
    assert!(manifest.contains("\nversion = \"0.19.0\"\n"), "the crate manifest declares 0.19.0");
    assert_eq!(read_repo_file("VERSION").trim(), "0.14.0", "the root VERSION file stays");
}

/// The 0.19.0 README block, CHANGELOG section and patch-set section are
/// plain ASCII and carry no plan or task id: a consumer reads the release
/// artefacts without the planning vocabulary the commit messages may carry.
#[test]
fn release_0_19_0_artefacts_are_ascii_and_carry_no_plan_ids() {
    let readme = read_repo_file("crates/libs/rns-transport/README.md");
    let block = readme_0_19_0_block(&readme);
    let changelog = read_repo_file("crates/libs/rns-transport/CHANGELOG.md");
    let section = changelog_release_section(&changelog, "0.19.0");
    let ledger = read_repo_file("docs/fork/PATCHSET.md");
    let patchset = patchset_0_19_0_section(&ledger);
    let plan_ids = [concat!("TASK", "-"), concat!("PLAN", "-")];
    for (name, text) in [
        ("README 0.19.0 block", block),
        ("CHANGELOG 0.19.0 section", section.as_str()),
        ("PATCHSET 0.19.0 section", patchset),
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

/// The divergence register's preamble names both reference pins: RNS 1.5.2
/// at `ea98db4f`, the ref the interop workflow checks out, and RNS 1.6.2 at
/// `88bbf939` for the entries that say so.
#[test]
fn release_0_19_0_divergence_register_names_the_1_6_2_reference_commit() {
    let readme = read_repo_file("crates/libs/rns-transport/README.md");
    let register = crate_readme_section(&readme, "Known divergences from Python RNS");
    let preamble = joined_prose(&register[..register.find("\n- ").expect("register entries")]);
    for needle in ["`ea98db4f`, RNS 1.5.2", "\"at RNS 1.6.2, commit `88bbf939`\""] {
        assert!(preamble.contains(needle), "the register preamble should say {needle:?}");
    }
}

/// The 0.19.0 patch-set section cites exactly the commits of its range:
/// every short hash in its legend, patch headers and narratives is a commit
/// reachable from the `coyote-rns-transport-v0.19.0` tag when that is
/// reachable from HEAD, else from HEAD, and not from the
/// `coyote-rns-transport-v0.18.5` tag; every commit in that range that
/// touched a file other than the two ledgers (`CHANGELOG.md`,
/// `PATCHSET.md`) is cited at least once, and the id-less `release 0.19.0`
/// patch cites no ledger-only commit, as the 0.18.5 cut did not. Skips, in
/// so many words, on a checkout without the previous tag.
#[test]
fn release_0_19_0_ledger_cites_exactly_the_commits_of_its_range() {
    let previous = "coyote-rns-transport-v0.18.5";
    let release = "coyote-rns-transport-v0.19.0";
    if is_ancestor_of(previous, "HEAD") != Some(true) {
        eprintln!("skipping: tag {previous} is not reachable from HEAD in this checkout");
        return;
    }
    // Once the release tag is reachable the range closes on it: later
    // commits belong to the next section. Before the tag exists the tree is
    // the release in progress and HEAD closes the range.
    let head = if is_ancestor_of(release, "HEAD") == Some(true) { release } else { "HEAD" };
    let ledger = read_repo_file("docs/fork/PATCHSET.md");
    let section = patchset_0_19_0_section(&ledger);
    let hashes = cited_short_hashes(section);
    assert!(!hashes.is_empty(), "the 0.19.0 section cites the commits of its range");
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
        "the 0.19.0 ledger should cite only {previous}..{head} commits:\n{}",
        wrong.join("\n")
    );

    let ledgers = ["crates/libs/rns-transport/CHANGELOG.md", "docs/fork/PATCHSET.md"];
    let ledger_only = |hash: &str| {
        git_lines(&["show", "--name-only", "--format=", hash])
            .iter()
            .all(|file| ledgers.contains(&file.as_str()))
    };
    let range = format!("{previous}..{head}");
    let uncited: Vec<String> = git_lines(&["rev-list", "--abbrev-commit", "--abbrev=8", &range])
        .into_iter()
        .filter(|hash| !ledger_only(hash) && !hashes.contains(&hash.as_str()))
        .collect();
    assert!(
        uncited.is_empty(),
        "every {range} commit that touched more than the ledgers should be cited by the 0.19.0 \
         section:\n{}",
        uncited.join("\n")
    );

    let release_marker = "The `release 0.19.0` patch carries no other id and is fork";
    let prose = joined_prose(section);
    let legend =
        &prose[prose.find(release_marker).expect("the release legend") + release_marker.len()..];
    let legend = &legend[..legend.find('.').expect("the legend sentence ends")];
    let release_hashes = cited_short_hashes(legend);
    assert!(!release_hashes.is_empty(), "the release legend cites its commits: {legend}");
    for hash in release_hashes {
        assert!(
            !ledger_only(hash),
            "the `release 0.19.0` patch cites `{hash}`, a ledger-only commit the 0.18.5 \
             precedent leaves out of the patch headers"
        );
    }
}
