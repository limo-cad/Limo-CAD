# Dependency review record

## Current release inputs

All four Rust lockfiles select `serde_json` 1.0.157, the patched version for
[RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html) and
[RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html).
[PR #568](https://github.com/limo-cad/Limo-CAD/pull/568) updated the engine,
desktop, MCP server and simulation workspaces.

The [Windows overlay](../../native/occt-overlay/zlib/README.md) selects
[zlib 1.4](https://github.com/madler/zlib/releases/tag/v1.4), which fixes
CVE-2026-85091 upstream. The two 1.3.2 backport exceptions expired on
2026-12-17 and have been removed. Both Grype lists are empty. The source
regression, Windows DLL checks, inventory verification and advisory scans
remain required. Rebuild both Windows architectures to pick up `libz.dll`
and its recompiled consumers. The historical hashes below identify only the
earlier 1.3.2 packages.

## 22 December 2026 maintenance review

Four of the seven unmaintained registry packages in the 21 December audit
have been replaced. The following changes apply to the draft source. Existing
archives retain their original dependencies.

| Previous dependency | Replacement and scope |
| --- | --- |
| [`unsafe-libyaml`](https://rustsec.org/advisories/RUSTSEC-2024-0449.html) | `xtask` reads material cards, advisory exceptions and workflows with `yaml_serde` and `libyaml-rs`. |
| [`ttf-parser`](https://rustsec.org/advisories/RUSTSEC-2026-0192.html) | Drawing export uses the same `skrifa` version as usvg for glyph coverage and unscaled outlines. [Wayland titles](../../desktop/vendor/bevy_winit/LIMO-PATCH.md) use crossfont with system FreeType and Fontconfig. |
| [`fxhash`](https://rustsec.org/advisories/RUSTSEC-2025-0057.html) and [`paste`](https://rustsec.org/advisories/RUSTSEC-2024-0436.html) | The isolated [simulation workspace](../../experiments/rust-simulation/README.md#solver-dependency-adapters) uses `rustc-hash` and `pastey`. The old names remain only on local forwarding crates. |

### Linux accessibility follow-up

RustSec still reports [`zbus_names` 4.3.4](https://rustsec.org/advisories/RUSTSEC-2026-0371.html),
[`zvariant` 5.15.0](https://rustsec.org/advisories/RUSTSEC-2026-0370.html)
and [`zvariant_derive` 5.15.0](https://rustsec.org/advisories/RUSTSEC-2026-0372.html)
in the desktop lockfile. These maintenance advisories track functionality
that moved into [zbus 6](https://z-galaxy.github.io/zbus/upgrading-to-6.html).
The print portal already uses zbus 6. The Linux screen-reader bridge still
uses zbus 5 through AccessKit and AT-SPI. Even
[`accesskit_unix` 0.24.2](https://docs.rs/crate/accesskit_unix/0.24.2/source/Cargo.toml)
and [`atspi-common` 0.14.0](https://docs.rs/crate/atspi-common/0.14.0/source/Cargo.toml)
require that generation. Keep the bridge enabled and the warnings visible.

Desktop maintainers can trace the remaining callers with
`cargo tree --locked --manifest-path desktop/Cargo.toml --target x86_64-unknown-linux-gnu -i zvariant`.
When Bevy-compatible adapters support zbus 6, check that all three crates
leave the lockfile and both Linux package inventories. Verify focus events,
control names, values and actions with a screen reader on Wayland and X11.

## 21 December 2026 follow-up

The desktop and [simulation](../../experiments/rust-simulation/README.md)
lockfiles now select `heapless` 0.9.4. The source audit fails on RustSec
unsoundness advisories as well as vulnerabilities. Against advisory database
[`068bac9`](https://github.com/RustSec/advisory-db/commit/068bac9e95e91bee1954a626d600301380d8cbe2),
the old simulation lock triggered nine distinct advisories across two versions.
After the change, all four lockfiles passed with no vulnerability, unsoundness
or yanked-version findings. That audit reported maintenance warnings for `fxhash`, `paste`,
`ttf-parser`, `unsafe-libyaml`, `zbus_names`, `zvariant` and `zvariant_derive`.

The [AppImage](../LINUX_PACKAGING.md) now requires the host's `libudev.so.1`
and the archive audit rejects bundled copies. The [Ubuntu advisory](https://ubuntu.com/security/CVE-2026-40228)
addresses journald. A change to the packaged client library cannot correct
a host daemon. Keep the scanner rules intact and verify the new package
inventory and startup on Ubuntu 22.04 and 26.04 before release.

## 20 December 2026 candidate review

The [v0.3.1 package run](https://github.com/limo-cad/Limo-CAD/actions/runs/50582040809)
and [four source audits](https://github.com/limo-cad/Limo-CAD/actions/runs/50582040681)
cover merge `02000e0b52f20b535dc6096ea0b6847c11c6cad1`, before the desktop
lock update below. Rebuild and review the final tag independently.

- **AppImage.** The five package reports contained one Low match, [CVE-2026-40228](https://github.com/advisories/GHSA-grjh-583f-v73h).
  Grype identified Ubuntu `libudev1` 249.11-0ubuntu3.23 under systemd.
  The advisory concerns journald. The candidate inventory lists no separate
  journald component. Retain the finding without an exception or a claim that
  all installations are unaffected. Release maintainers should check the
  final AppImage contents again before tagging and when the base image changes.
- **Rust.** The four reports had zero vulnerability entries. The desktop and
  simulation reports separately flagged nine unsoundness advisories for
  `heapless` ([RUSTSEC-2026-0574](https://rustsec.org/advisories/RUSTSEC-2026-0574.html)
  through [0582](https://rustsec.org/advisories/RUSTSEC-2026-0582.html)).
  None of the five compiled package inventories listed this crate. The desktop
  lock now selects the compatible 0.9.4 for the conditional Bevy task dependency.
  At the time of this review, the simulation workspace still resolved 0.7.17
  and 0.8.0 via `rstar` 0.10 and 0.13. See the follow-up above.
- **Maintenance.** All five inventories include unmaintained `ttf-parser`
  0.25.1 and yanked `async-executor` 1.14.0 and `pin-project-lite` 0.2.17.
  The Windows builds include yanked `clipboard-win` 5.4.1. Both Linux builds
  include yanked `owned_ttf_parser` 0.25.1 and maintenance warnings for
  `zbus_names`, `zvariant` and `zvariant_derive`. Recheck the locked versions
  and the compiled inventory together on the next dependency refresh.

## November 2026 package review (historical)

The 0.3.0 package review was refreshed on **2026-11-17 (UTC)** against PR #535
head `f501220f1451adb86717c905ac058228a69e5cb8`. GitHub built merge commit
`98eef195f656c95386c9810f9da6be983ef72a48`, whose tree is identical to that head.
[Run 43676043101](https://github.com/limo-cad/Limo-CAD/actions/runs/43676043101)
produced the five reviewed archives. The
[retained review summary](reviews/v0.3.0-2026-11-17.json) binds their hashes,
inventories, advisory results and Windows DLL inspection. Later commits must
rebuild and scan their own packages; this record does not approve publication.

| Dependency | Evidence and status | Follow-up / owner |
| --- | --- | --- |
| zlib 1.3.2#3 (`z.dll`, 0.3.0 Windows x64 and ARM64) | Grype matched **CVE-2026-85091** because the binary still identified itself as 1.3.2. Both archives contained the checksum-matched backport. Inspection of all 58 PE images per architecture found only `freetype.dll` and `libpng16.dll` importing it, by name and without `gz*` imports. | The exceptions expired on 2026-12-17. The 1.4 overlay supersedes this decision. |
| AppImage `libudev1` 249.11-0ubuntu3.23, identified as systemd | The only AppImage match is **CVE-2026-40228**, Low. [Ubuntu's advisory](https://ubuntu.com/security/CVE-2026-40228) concerns `systemd-journald` forwarding terminal escapes with `ForwardToWall=yes`. The verified archive inventory contains `libudev.so.1`, not journald. This component match does not establish the affected daemon is shipped. No ignore rule is added; the finding remains visible. | Owner: @jackControls. Review by **2026-12-17** and if the AppImage library set changes. Host operating-system services remain outside the archive inventory. |
| `rustix` 1.1.5 | [RUSTSEC-2026-0486](https://rustsec.org/advisories/RUSTSEC-2026-0486.html) reports unsound extended-attribute buffer handling, fixed in 1.1.6. The five reviewed packages contain 1.1.5; source inspection of their 16 direct consumers found no calls to the affected functions. The release follow-up nevertheless updates **all three affected lockfiles to 1.1.6**; the MCP lock has no rustix entry. Rebuilt-package CI must qualify that change. | Maintainers: retain the patched lock entries and current RustSec checks. No advisory exception is introduced. |
| `ttf-parser` 0.25.1 | RUSTSEC-2026-0192 remains an unmaintained dependency warning in the compiled text stack, not a demonstrated vulnerability. | Maintainers: evaluate a compatible text-stack replacement and qualify font behavior. |
| Other Rust maintenance warnings | The fresh four-workspace audit also reports `unsafe-libyaml` (engine tooling); `zbus_names`, `zvariant`, `zvariant_derive` (desktop lock); and `atomic-polyfill`, `fxhash`, `paste` (simulation lock). These warnings are retained in audit reports; no ignore list is used. The old `rustybuzz` warning is absent from this scan. | Maintainers: track compatible upstream replacements. Locked/source-only components are not automatically shipped runtime components. |

### Windows zlib backport evidence

The reviewed overlay selected **zlib 1.3.2#3** from
[vcpkg commit `520c3b78`](https://github.com/microsoft/vcpkg/commit/520c3b781ac2abf391887d286d569f74ae6bf752).
Its upstream-named `CVE-2026-76844.patch` backports
[zlib commit `df84af25`](https://github.com/madler/zlib/commit/df84af25dc1942490e1d1c899a07619152a46148),
which repairs CVE-2026-85091. The name of the patch is not an advisory identity.
The [source regression at the reviewed revision](https://github.com/limo-cad/Limo-CAD/blob/f501220f1451adb86717c905ac058228a69e5cb8/native/occt-overlay/zlib/README.md)
passed with the backport. Removing it caused AddressSanitizer to flag both
write modes.

The reviewed final-package DLL SHA256 values are:

| Architecture | z.dll SHA256 | Build evidence |
| --- | --- | --- |
| x64 | `c93da951e897efee9f7f9181492b62be240596ef80ebfd84c724177b02d2722d` | [Windows x64 job](https://github.com/limo-cad/Limo-CAD/actions/runs/43676043101/job/132697100789) |
| ARM64 | `bfae145dd6f25f2f3843d4fe654c44d901fb2f562102e31197f6ae8def5345a9` | [Windows ARM64 job](https://github.com/limo-cad/Limo-CAD/actions/runs/43676043101/job/132697100791) |

The native metadata binds these hashes to `pkg:vcpkg/zlib@1.3.2` with
`port_version=3`. Grype's binary identity omits that revision, which explains
its retained version match. The retired rules covered only these paths:

- `**/Limo-CAD-0.3.0-windows-x64/z.dll`
- `**/Limo-CAD-0.3.0-windows-arm64/z.dll`

Both required advisory CVE-2026-85091, package `zlib`, version `1.3.2`, type
`binary`. The rules matched the literal product version. The four rc.2/rc.3 rules
expired on 2026-11-06 and are removed, not renewed; the historical scan remains
[run 39917475155](https://github.com/limo-cad/Limo-CAD/actions/runs/39917475155).
No claim is made about unrelated zlib installations or future product versions.

### Scan coverage and remaining investigation

The unfiltered scan used Grype **0.120.1**, with no ignore rules, and a validated
v6.1.10 database built **2026-11-16T06:30:54Z**. macOS and the DEB had no matches;
the AppImage had the single Low finding above; each Windows archive had the
single High backport match above. All five archive checksums and their
CycloneDX/SPDX/source-input/native-coverage checks passed at the built revision.
These PR archives have no release attestation bundles, and the macOS archive is
ad-hoc signed. Tag builds still require their own signed evidence, Developer ID
signing and notarization.

Cargo-audit **0.22.2** used RustSec commit
`02e2517f457a359fc6d3440ea4560c8ea188fee8` (2026-11-15), including yanked-crate
checks. All four locks reported zero advisory entries classified as
vulnerabilities; the unsoundness and maintenance warnings are reviewed above.
After updating rustix to 1.1.6, all four audits pass without the unsoundness
warning. Maintenance warnings remain visible. That classification must not be
mistaken for proof that all code is safe.

The current OCCT **8.0.1** inventories had no Grype matches. The older OCCT
7.9.3 investigation below remains unresolved: a changed scanner range is not
proof of parser remediation. This gate repair neither suppresses OCCT findings
nor issues a `not_affected` VEX claim. The application still imports STEP data;
the old parser assessment and regressions need a separate completed review
before claiming that untrusted designs are safe.

| Historical dependency | Evidence and status | Follow-up / owner |
| --- | --- | --- |
| OCCT 7.9.3: high parser findings | Grype 0.120.1 matches [CVE-2026-42476](https://nvd.nist.gov/vuln/detail/CVE-2026-42476) (STL), [CVE-2026-42477](https://nvd.nist.gov/vuln/detail/CVE-2026-42477) (OBJ), and [CVE-2026-42478](https://nvd.nist.gov/vuln/detail/CVE-2026-42478) (VRML) at **High**. NVD's affected ranges include 7.9.3; its primary scores are 7.1, 7.1 and 7.5, with lower secondary scores also recorded. **Under investigation; release-blocking matches**, not confirmed exploitability in every platform package. | Maintainers: inspect which affected modules are shipped/reachable on each target, reproduce against the exact SDK, verify an upstream fix or evidence-based VEX status and add regressions before releasing. The checked matrix patches do not establish parser remediation. |
| OCCT 7.9.3: medium VRML findings | [CVE-2026-42479](https://nvd.nist.gov/vuln/detail/CVE-2026-42479) and [CVE-2026-42480](https://nvd.nist.gov/vuln/detail/CVE-2026-42480) describe VRML parser bounds errors and match the 7.9.3 CPE at **Medium**. **Under investigation**; shipped modules and reachability vary by platform. | Maintainers: assess with the high parser findings, retain the evidence and reassess before tagging. |
| OCCT 7.9.3 with checked `math_DoubleTab` source/header patches | [NVD CVE-2026-42481](https://nvd.nist.gov/vuln/detail/CVE-2026-42481) includes affected versions through 7.9.3 and reports STEP/IGES parser bounds/recursion problems. The application uses OCCT STEP import. **Under investigation**; the existing matrix-storage patches are not verified remediation for this advisory. No `not_affected` VEX claim is issued. | Maintainers: reproduce against the shipped patched SDK, obtain/verify an upstream fix or mitigation, add a parser regression and reassess before tagging. Until assessed, importing untrusted designs remains a known risk. |

## Enforcement

Grype matches on release SBOMs are triage inputs, including any inferred CPE
matches. Keep false-positive or risk decisions with the affected version,
platform, investigation evidence, owner and next review date. The release gate
blocks high/critical native findings and known RustSec vulnerabilities. The only
suppressions are the rules in `.github/grype/exceptions.yaml`. Immediately
before PR/tag scans and the scheduled rescan apply them, `cargo xtask
advisory-exceptions` fails closed unless:

- each rule names a CVE or GHSA identifier and a literal package name, version
  and type, plus a location ending in a literal file under a named directory;
- each rule sets no other field, and the file sets no other grype option;
- each rule equals exactly one entry in `.github/grype/reviews.yaml`;
- that entry's owner and `review-by` date appear in a row above;
- that date, checked in UTC, has not passed and is at most 90 days away.

The Version guard validates the ledger on pull requests before package jobs.
The five-package advisory job runs on qualifying pull requests as well as tags;
only PR inventories may omit tag attestations. All publication signature checks
remain mandatory. The scheduled job also validates the ledger after Rust setup,
even when the latest stable release has no SBOMs. Each scan loop checks again
immediately before each Grype invocation so crossing midnight UTC cannot extend
a review. The scheduled query still selects the latest stable release; it does
not establish prerelease scan coverage.

No advisory is suppressed without a reviewed, unexpired decision.
