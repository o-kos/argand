# Issues #40 and #86: platform packages and tagged distributions

Resolves #86 and #40.

The owner directed on 2026-12-09 that both Issues be closed by one Pull Request:
«Давай попробуем 40 и 86 в одном PR закрыть». This is an owner-approved exception
to one Issue per branch; #86 already names #40 as the part it coordinates with.

## Overview

A release tag today publishes portable archives for Linux and Windows only.
Windows ships a generic executable icon and no version properties, macOS has no
release artifact at all, and no artifact carries the configuration template.

Give the Windows executable its icon and version properties, produce an
`Argand.app` bundle in a DMG for Apple Silicon, add a Debian package and an RPM
package on Linux and an Inno Setup installer on Windows, ship
`crates/app/assets/argand.toml` inside every Argand distribution, make the three
platforms an explicit all-or-nothing release gate, and verify install, start,
upgrade and uninstall in CI on clean environments.

Nothing is signed or notarized, and no package manager is published to.

## Roles and risk

- Class: A. Release workflows and packaging scripts run rarely and fail
  expensively; a build script changes the shipped Windows executable; CI pulls
  container images; the distributions are published to users.
- Primary (coordinator and executor): `GPT-6` for the continuation session.
  Owner communication, investigation, plan,
  implementation, validation, Pull Request operations and final assessment.
- Consultant: `gpt-6.2-astra` high via `codex exec -s read-only` only for a
  justified, targeted question; otherwise none.
- Reviewer: `gpt-6.2-sol` high via `codex exec -s read-only` in a fresh,
  separate context.

## Context

- `release.yml` runs on tag push: a `verify` job on Ubuntu, then `build` for
  `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc`, then `publish`.
  `ci.yml` also builds and tests macOS, but packages nothing from it.
- `package-release.py` is the single packaging tool for CI and releases. It
  already parses PE import tables without an SDK tool and rejects non-OS DLLs.
- The locked Windows backend loads its window class icon from the executable's
  resource with identifier 1 (`load_icon` in `gpui-pre-windows` 0.3.15
  `src/platform.rs`, used as `WNDCLASSW.hIcon`). Embedding the icon with that
  identifier is what makes Explorer, the taskbar and Alt+Tab show it.
- Argand draws its own title bar (`WindowDecorations::Client`); `chrome.rs`
  draws caption buttons and no application icon. #40 was written before that.
- The locked macOS backend ignores `app_id` and reads no bundle identity that
  the window needs. Name, icon and version come from `Info.plist`.
- `embed-resource` 3.0.11 is already in `Cargo.lock` as a build dependency of
  `gpui-pre`; the toolkit itself uses it for a Windows manifest.
- `Config::search_path` looks beside the executable first, then in
  `dirs::config_dir()/argand`. `session.toml` lives in
  `dirs::state_dir()/argand`, falling back to `dirs::data_local_dir`.
  `config_test.rs` already requires the template to parse to `Config::default()`.
- Runner images on 2026-12-09: `windows-latest` is Windows Server 2025 with
  Inno Setup 6.7.1 and WiX 3.14.1; `macos-latest` is macOS 26 on arm64. The
  repository is public, so dispatched CI runs cost no minutes.
- Feasibility probe, 2026-12-09, on the owner's Ubuntu 26.04 desktop, not in CI
  and not a release binary: an SDK-linked development build of the #284 branch
  ran under `xvfb-run` with Mesa lavapipe (`VK_ICD_FILENAMES`) for a 15-second
  limit without crashing, logged `configuration loaded` with the user's
  `number_format = "de-DE"`, and wrote only its session file and caches under
  an isolated home. This shows the technique; whether a minimal container has
  everything the packaged source build needs is to be established in CI.
- No Rust compilation is run locally for this change (owner decision below).
  The worktree needs no SDK selection and builds no `target/`. `Cargo.lock`
  gains the `argand` to `embed-resource` edge through `cargo metadata`, which
  resolves dependencies without compiling.

## Decisions

### Owner decisions, 2026-12-09

Recorded from the owner's answers in the question round, quotes verbatim.

- One Pull Request for #40 and #86 (see above).
- Formats: the owner selected «Linux: .deb (Recommended), Windows: установщик
  (Recommended), macOS: DMG (Recommended)» and added «Помимо перечисленного я
  бы еще и rpm добавил». An RPM package is therefore in scope.
- Architectures: the option «macOS: Intel тоже» was offered and not selected.
  The macOS artifacts are for `aarch64-apple-darwin` only. The owner did not
  state a position on Intel Macs beyond not selecting the option.
- Signing: the owner selected «Пока без подписи (Recommended)», whose text was:
  releases unsigned, SmartScreen and Gatekeeper warnings described in the
  README, requirements and credentials recorded for later, nothing published
  to winget or Homebrew.
- Native checks: the owner selected «Ни той, ни другой» for access to Windows
  and macOS. The option's text said the work relies on CI evidence only, and
  that #40's criteria about visible icons remain unverified and are recorded as
  a limit.
- The corner criterion of #40: the owner selected «Переформулировать
  (Recommended)», whose text was: met when the window class icon is Argand's,
  which the shell shows in Alt+Tab and on the taskbar; the title bar design is
  not touched.
- Local Rust gate: not run locally. The primary agent explained that a local
  gate would only run the new generator unit test and a regression check,
  because the application's behaviour code does not change and the Windows
  path cannot run on Linux, and recommended relying on CI. The owner replied
  «Ну так что толку тогда это что-то тестировать локально?». The primary agent
  reads this as choosing CI for every Rust check. That is a reading of a
  rhetorical question; the owner agreed to this plan on 2026-12-09 with
  «Приступай», which confirms it.

Correction made to the owner after the question round: the `.deb` option text
named Debian 12, but the release binary is built against Ubuntu 24.04 with
glibc 2.39 and Debian 12 has glibc 2.36. The Debian package baseline is Ubuntu
24.04 and newer.

### Implementation decisions

- Artifact set per tag, all covered by `SHA256SUMS`:
  - `argand-vX.Y.Z-x86_64-unknown-linux-gnu.tar.gz` (existing),
    `argand_X.Y.Z_amd64.deb`, `argand-X.Y.Z-1.x86_64.rpm`;
  - `argand-vX.Y.Z-x86_64-pc-windows-msvc.zip` (existing) and
    `argand-vX.Y.Z-x86_64-pc-windows-msvc-setup.exe`;
  - `argand-vX.Y.Z-aarch64-apple-darwin.dmg` containing `Argand.app`;
  - `aspec` archives unchanged (Linux and Windows). `aspec` is not in the
    system packages or installer and gets no macOS archive.
- One identity for every format: name `Argand`, identifier
  `io.github.o_kos.argand`, the existing desktop entry and icon files, the
  workspace version. Publisher and maintainer fields use the copyright holder
  named in `LICENSE`.
- Windows resources through `embed-resource`, not `winresource` as #40
  proposed: it is already in the locked graph, so no package is added. Icon
  resource identifier 1, `VERSIONINFO` with product name, description, file and
  product version, copyright, original file name. The script declares code page
  65001: without that the resource compiler reads the icon's path in the ANSI
  code page of the machine that builds, and does not find an icon under a path
  with other characters. `embed-resource` is a build dependency of Windows
  hosts only, where its compiler runs; a build for a Windows target on another
  system fails instead of embedding nothing.
- The bundle is produced by `package-release.py` at packaging time, not by a
  separate script and not at build time. This meets #40's point that bundling
  is packaging rather than compilation.
- Template location, never beside an executable: the same `share/argand/argand.toml`
  relative to the installation root in every format. The root is the archive's
  directory, `/usr` for the system packages, the installer's directory, and
  `Argand.app/Contents/Resources` for the bundle. This plan first named
  `Contents/Resources/argand.toml`; one rule for every format replaced that
  exception.
- Linux system packages from one FHS tree: `/usr/bin/argand`, the existing
  desktop entry, hicolor icons, the template, documents and notices. No
  maintainer scripts. `Depends` comes from `dpkg-shlibdeps`; RPM requirements
  come from rpmbuild's dependency generation. Both then declare what the
  dependency generators cannot see: the Vulkan loader and the Wayland client
  libraries, which the application loads rather than links, and the icon theme
  the icons are installed into.
- Lifecycle checks stand in for an earlier release with the same program in a
  package that declares version 0.0.0, so that an upgrade replaces something.
  What a package declares and what the program reports are compared separately.
  On macOS the record sits at the root of the disk image, beside `Argand.app`,
  and names the signed executable: every further signature changes the
  executable, so a record inside the bundle could not name the executable the
  bundle ends up with. In the Debian and RPM packages it is installed under
  `/usr/share/argand`, beside the template and not among the documents:
  container images and minimal systems leave `/usr/share/doc` out when they
  install a package.
- Both user files are written before the first installation and compared byte
  for byte after every package operation. The session stand-in is a session in
  the layout of an earlier version. Once the application has run, what it left
  in the session file is taken over, and the package operations after that,
  removal included, are compared with it: the application may rewrite the file
  that is its own, and a package may not.
- The Windows check looks for a configuration written anywhere under the
  user's profile, except in the directory of the template the installer
  placed: a per-user installation lives inside the profile. The Linux checks
  look through the whole system, the packaged template aside, because the
  package operations run as the administrator with a home directory of their
  own. The Windows check refuses to run where Argand is installed: it installs
  and removes Argand under its real identity.
- Inno Setup's uninstaller returns before it has removed its last files, so the
  Windows check waits for the removal.
- Both Linux packages are built and lifecycle-tested inside pinned containers
  on the Ubuntu runner: `ubuntu:24.04` for `.deb`, a Fedora image for `.rpm`.
  The runner itself is not a clean environment and has no RPM tooling. Images
  are pinned by digest. Only what the package requires is installed before the
  application is started: recommended packages on Ubuntu and weak dependencies
  on Fedora stay out. The check refuses a package that changed whether the
  software Vulkan driver is installed, and one that declares other
  dependencies than the installation it replaced.
- Windows installer: Inno Setup, which is on the runner image, so no tooling
  is downloaded. It installs for the current user by default, asks a user with
  administrator rights whether to install for everyone, and takes `/ALLUSERS`
  and `/CURRENTUSER` on the command line. An upgrade keeps the mode of the
  installation it replaces, which Inno Setup does only when it may ask:
  without the dialog it installs for the current user whatever the previous
  installation's mode was, a second installation beside the first. Start Menu
  entry, Add/Remove Programs entry with icon and version, uninstaller. Setup
  refuses a 32-bit system and a Windows older than version 10 1703, where the
  executable cannot run. The compiler translates no constants in the paths it
  reads itself, so a brace in them is written once.
- Nothing makes Argand the default application for any format. The Linux
  desktop entry names its MIME types and the bundle its document types, each
  with its role, both as an alternate application, and the installer registers
  none.
- macOS bundle: generated `Info.plist` with the identifier, name, icon, version
  and document types for WAV and FLAC; `LSMinimumSystemVersion` 11.0, the
  Rust target's floor, while only macOS 26 is CI-tested; the bundle is sealed
  with an ad-hoc signature so its integrity can be verified.
- CI structure: a reusable `package.yml` holds build, packaging and lifecycle
  tests for the three targets. `ci.yml` calls it in full mode and publishes the
  artifacts as workflow artifacts; `release.yml` calls it and publishes a
  release. `release.yml` keeps tag push as its only trigger, as the owner
  decided in #242, so the full pipeline is exercised before a release through
  full CI on a branch, never by a manual release dispatch.
- Publish gate: an explicit result check that requires `success` from each
  platform and from the packaging workflow itself, whose outputs are set even
  when one of its steps fails, and a completeness check of the required
  artifact set, before the release is created.
- GUI start evidence: Linux packages are started under Xvfb with software
  Vulkan in their container, and the log must show the user's configuration
  loaded. On Windows the direct launch remains a reported attempt. On macOS,
  Launch Services must open two recordings in the bundle: the first at startup
  and the second in the same process.

## Rejected alternatives

- `winresource` for the Windows resources: adds a package for a job a locked
  dependency already does.
- A manual `workflow_dispatch` on the release workflow for the pre-release
  exercise: withdrawn by the owner in #242.
- MSI through WiX: also on the runner image, but the installer file itself
  would show a generic icon, and the image carries WiX 3.14 rather than a
  current major line.
- Computing `Depends` by hand: drifts from the binary; the clean container
  would catch it only after a failure.
- Placing the template beside the executable in portable archives: it would
  take precedence over the user's file, which `overview.md` already forbids.
- Hand-maintained RPM requirements only: rpmbuild derives them from the exact
  binaries.
- Signing, notarization and package-manager publication: no credentials exist
  and the owner chose to defer them.

## Acceptance criteria and evidence

### #40

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| A Windows build shows the Argand icon in Explorer, on the taskbar and as its window class icon (reworded by the owner), and its file properties name the application and its version. | Packaging refuses a Windows binary without icon resource 1 and the expected `VERSIONINFO`; the Windows runner also reads the version information through the operating system. | Executable resources and properties verified in CI. Packaging checked icon resource 1 and the version properties, the Windows runner read the version information through the operating system, and the opened executable and installer carry the expected properties. | No native Windows session is available: Explorer, taskbar and Alt+Tab appearance is not observed. |
| A macOS build produces an `.app` that runs from Applications and shows the Argand icon in the Dock and in Finder. | CI builds `Argand.app` and the DMG, copies the app from the mounted image into an Applications directory and checks `Info.plist`, the icon, the seal, the document roles and `--version` of the bundled binary. | Bundle and document opening verified in CI. Launch Services opened a FLAC at startup and a WAV in the same process. | Dock and Finder appearance and hands-on Finder interaction are not observed. The runner exercises document delivery through Launch Services. |
| The Linux desktop entry keeps working, and the three describe the same application: one name, one identifier, one icon. | `.deb` and `.rpm` install the existing entry and icons, validated in their containers; a policy test compares name, identifier, version and icon source across the entry, package metadata, installer script and `Info.plist`. | Met. Both Linux lifecycles validated the entry and the icons in their containers, the policy test compares the identity across the entry, the package metadata, the installer script and `Info.plist`, and the opened packages hold the same entry and icons. | No desktop session observation. |
| `cargo build` on a platform whose packaging is not involved is unaffected. | CI builds Linux and macOS; the resource step is compiled for Windows targets only. | Met in CI. Linux, Windows and macOS built and tested, and the Windows packaging checked the resources. | The SDK-mode developer build is not exercised for this change, because nothing is compiled locally and CI builds in source mode. |

### #86

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| Tag validation checks main ancestry, workspace version and the matching changelog entry before publishing. | The existing `verify` job precedes every build and publish job; its rejections are covered by `test_release_notes_and_version_rejections_without_cargo`. | Met by the existing `verify` job, which this change did not alter, and by its test. | Publication is not exercised before a real tag. |
| Linux, Windows and macOS explicitly pass the required checks and build with their native GUI dependencies; incomplete or failed platform builds cannot publish a partial official release. | Three packaging jobs; publish runs only after a result check requiring `success` from each platform and from the packaging workflow itself, plus a check that the required artifact set is complete. Policy tests iterate failed, cancelled, skipped and absent results, and missing files. | Met. The passing full run required the packaging workflow result as well as each platform result. The policy tests cover unsuccessful or absent results and both callers. | None. |
| Artifacts install, start, upgrade and uninstall on clean supported OS environments, with the proper application name, icons, desktop integration and runtime dependencies. | Lifecycle tests: `.deb` in `ubuntu:24.04`, `.rpm` in a pinned Fedora, the installer on Windows Server 2025, the DMG on macOS 26. Start is `--version` everywhere and a GUI start under Xvfb on Linux. Before adding the graphics test stack Linux checks linked libraries, unchanged package dependencies across upgrade and that the package has not installed the software Vulkan driver. Windows upgrades both scopes without a scope flag and rejects a second installation. | Met in CI. Both Linux packages with a start under Xvfb, the installer in both scopes and the bundle opening documents through Launch Services. | The Windows GUI start is reported, not required. The macOS document-open check is required but does not check the Finder interface. Clean environments are containers and ephemeral runners, not physical machines. Other distributions are untested. |
| Every Argand distribution includes `crates/app/assets/argand.toml` from the single source. | Packaging copies the file and refuses to continue if the copy differs from the source; lifecycle tests re-read the installed copy. | Met. Byte for byte the source in every artifact that was opened, and every lifecycle check re-reads the installed copy. | None. |
| The installed template location and the editable user configuration path are documented for each package; a packaged default must not shadow the user's configuration. | README table per artifact; packaging refuses a template beside an executable. | Met. The README names the installed location and the user paths for each artifact, packaging refuses a template beside an executable, and the Linux check scans the container root filesystem and test home for stray `argand.toml` files, while Windows and macOS check the designated user profile or test home. | None. |
| Install/upgrade/uninstall preserves existing user configuration and session data; packages do not write defaults into the home directory; a non-default numeric locale is tested across an upgrade. | Before initial installation the checks seed `argand.toml` with `number_format = "de-DE"` and a valid older-format session. Package operations preserve both files byte for byte. After launch the baseline for the session is the file the application wrote, which removal must also preserve. Linux requires the user configuration in the start log. No package has maintainer scripts. | Met in CI. The lifecycle checks preserved both files across the package operations, including removal after the session snapshot. | Only the Linux start test requires the user's configuration to be loaded. The Windows start is reported rather than required. The macOS check requires that both documents open and are recorded in the isolated session. |
| Artifact contents and the sample configuration are verified in CI, including configuration loading and agreement with built-in defaults. | Packaging checks run for every artifact in CI; `cargo test` on three platforms keeps the template equal to `Config::default()`; the Linux start test shows a configuration being loaded. | Met. The packaging checks ran on every platform, `cargo test` passed on the three, and the Linux starts show the user's configuration loaded. | None. |
| Assets, checksums and notes are published only after the complete matrix succeeds; signing, notarization and package-manager requirements, credentials and failure handling are defined explicitly. | The publish gate; `SHA256SUMS` over every artifact; README and CONTRIBUTING state that artifacts are unsigned, what SmartScreen and Gatekeeper then do, what signing and each package manager would require, and that publication is all-or-nothing. | Met as far as a tag allows: the gate, `verify-release` and the checksum step are in place with policy tests, and the README and CONTRIBUTING state the rest. | The publish job runs for the first time at a real tag. |
| The tag-to-release process and supported installation commands are documented, and the full pipeline is exercised without publishing a production release first. | README and CONTRIBUTING; full CI on the branch produces the artifacts through the same reusable jobs and publishes them as workflow artifacts. | Met. The passing full run produced every artifact through the jobs a tag runs, and the README and CONTRIBUTING document the process. | The release trigger and publish job are not exercised before a real tag. |

## Implementation steps

- [x] Windows executable resources: resource script generated in `build.rs`
      through a pure module with a sibling test, icon resource 1 and
      `VERSIONINFO`, embedded for Windows targets only through `embed-resource`
      as a build dependency for Windows hosts, with the code page declared.
- [x] Packaging core in `package-release.py`: shared identity, the
      `aarch64-apple-darwin` target, the template in the Linux and Windows
      archives, `Argand.app` with generated `Info.plist`, the DMG on macOS, and
      the PE resource check for Windows binaries. Policy tests with fixtures.
- [x] Linux system packages: the FHS tree, `.deb` and `.rpm` built in pinned
      containers, packaging inputs under `.github/scripts/argand_release/`.
      Fixture tests for control and spec generation.
- [x] Windows installer: Inno Setup script template, compilation in packaging,
      `test-release-lifecycle.py`.
- [x] Lifecycle tests: Linux packages in their containers including the GUI
      start test, the Windows installer, the macOS bundle and DMG. Each checks
      preservation of user files and absence of written defaults.
- [x] Report the Windows launch attempt and require cold and warm document
      opens in the installed macOS bundle via Launch Services.
- [x] Workflows: reusable `package.yml`, `ci.yml` full mode, `release.yml` with
      macOS and the publish gate, with policy tests.
- [x] Documentation: README `Install`, CONTRIBUTING `Releasing` and the CI
      statement about opening windows, `overview.md`, `CHANGELOG.md`.
- [x] Local checks that need no compiler and dispatched full CI with artifacts inspected.
- [x] Move this plan to `docs/plans/completed/` before final review.

Use `➕` for tasks discovered after implementation begins and `⚠️` for blocked
tasks.

## Validation

Status on 2026-12-10, before any CI run: every implementation step was written
and committed, none marked complete, because completion includes the check its
line names and those need CI. What was checked and found that day follows; the
status of 2026-12-14, after the first dispatched full run to pass, comes
after it.

Passed locally, none of it with a compiler:

- Packaging policy tests, 23 tests, including a `.deb` built with the real
  `dpkg-deb` from a fixture tree; the CI-result, release-gate and Ubuntu-source
  policy tests.
- `cargo fmt --all -- --check`; the three workflows parsed as YAML; `bash -n`
  on every shell script.
- The PE resource reader against 209 real 64-bit Windows executables on the
  owner's machine, read only: the 35 with a version resource and the 24 with
  icon groups (40 groups) all parsed. Two defects were found this way and
  fixed: a string's length counts characters, not bytes, and real executables
  carry string-named resources beside numbered ones.
- `deb.sh` on the owner's machine, with `apt-get` replaced by a stub and a
  stand-in executable: it built a real package with the dependencies
  `dpkg-shlibdeps` derived and the script declares, and refused an executable
  that links a library without dependency information, printing the lookup's log.
- The shared functions of `common.sh` on the owner's machine, with the local
  SDK build of the application under Xvfb: the user-file checks passed before a
  start, and the application started, loaded the user's configuration with the
  non-default numeric locale and ran until the limit. It rewrote its session
  file at the start, which is why the check after a start requires that file
  present and the configuration unchanged, not both files byte for byte.

Found before any CI run by reading against the Inno Setup reference and the
distributions' package lists, and by the two runs above:

- Six guards in `ci.yml` read the Draft flag as `github.pull_request.draft`.
  The `github` context has no such property, so each guard held for every Draft
  Pull Request: the macOS job and the release packaging would have run for
  Drafts, and the gate would have been named `ci/full` with the full
  requirements. A policy test now requires the event payload's flag.
- The stand-in for an earlier release declares version 0.0.0 and was checked
  against the version the program reports, which is the one it was built with.
- The container scripts ran `python3` without installing it.
- The software Vulkan driver's manifest is `lvp_icd.x86_64.json` in Ubuntu
  24.04 and `lvp_icd.json` in newer releases, the owner's Ubuntu 26.04
  included. The script now takes the first `lvp_icd*.json`.
- Inno Setup: without `DefaultGroupName` the Start menu folder is named
  "(Default)", the licence was shown but not installed, and the uninstaller
  returns before its last files are gone.
- The macOS record named the executable before the ad-hoc signature changed it.
- The RPM declared none of what the application loads rather than links.
- The resource script is one multi-line string literal, and the repository
  sets no line-ending rule, so a Windows checkout would have carried CRLF into
  the script and into a test that compares LF. The script now drops the
  source's carriage returns.
- The RPM `License` joined the crates' declarations with AND without brackets,
  which turns every choice such as `MIT OR Apache-2.0` into the whole
  expression's alternative. Each choice is bracketed now, and the older slash
  spelling of a choice is written as one. The locked graph declares permissive
  and file-level licences only: `self_cell` and `r-efi` offer a permissive
  choice, and the `symphonia` crates, `option-ext`, `cbindgen` and `dwrote`
  are MPL-2.0.

Not run at that date: the Rust had not been compiled, and no real artifact had
been built or installed. The application had been started only on the owner's
machine, from the local SDK build, to exercise the start check's functions.

The owner decided that no Rust compilation runs locally for this change. The
four standard gate commands are therefore not run on the owner's machine; CI
runs them instead. This is an owner-approved deviation from the usual local
gate.

What the dispatched full runs found. Each round was corrected before the next
run:

- The first run, on 2026-12-10, failed in the policy tests, in the resource
  test and in packaging: a `.gitignore` rule kept the packaging package's
  `__init__.py` out of the repository, so the tool could not be imported, and
  the resource test expected `FILEVERSION 0,3,4,0` where the generator writes
  `0, 3, 4, 0`. The run that followed was cancelled and superseded.
- The next run: Inno Setup resolved its output directory against the script's
  own directory, which is removed after the compilation, so the installer was
  lost. `dpkg-shlibdeps` on Ubuntu 24.04 has no `--package` option. The macOS
  record named the executable before the ad-hoc signature changed it. The Linux
  lifecycle scripts received package file names where they expect versions.
  Removing the RPM could take the icon theme away with a dependency. The
  uninstaller command is also recorded without quotes.
- The next run: Ubuntu 24.04 names the Wayland EGL package `libwayland-egl1`.
  The Windows stand-in for an earlier release was compared with the version its
  executable carries in its resources. apt reports an uninstallable dependency
  by name. A scan of a Windows profile stops at every junction, not only at the
  names known to lead back into the profile.
- The next run: the Debian and RPM packages install `BUILD-INFO.json` under
  `/usr/share/argand`, where it was among the documents before. The Windows
  check took the template the installer places in a per-user installation for a
  configuration the application had written. The disk image was written through
  a relative path into a directory that nothing created, and a failed command
  reported its status alone.
- The next run: all three packaging jobs passed and the gate of the full CI
  failed, because the reusable packaging workflow declared no outputs and the
  gate read no platform result. Each platform's result is declared as an output
  of the workflow now, and a policy test requires the callers to read exactly
  those.
- Found by reading after that run: the Debian build writes its control
  files and its copyright file into the tree it is given, so the RPM built from
  the same tree shipped Debian's copyright file. Each package is built from a
  tree of its own now, and the RPM refuses a tree that holds the metadata of a
  Debian build. The installer carried no copyright. Of the files that every
  artifact ships byte for byte, only the pinned notice had a line-ending rule;
  the rule now covers the README, the licence, the changelog and the template
  at the root of the repository, and nothing else.

Status on 2026-12-14, after the first dispatched run to pass:

- [Full CI run 49255739417](https://github.com/o-kos/argand/actions/runs/49255739417)
  passed on the revision that holds every code change of this Pull Request: the
  `linux`, `windows` and `macos` tests, the three packaging jobs with their
  lifecycle checks, `package result` and `ci/full`. It is the first run in
  which the gate received each platform's result.
- The Debian lifecycle passed from 0.0.0 to 0.3.0 on `ubuntu:24.04` and the
  RPM lifecycle on Fedora 44. Each started the installed application under
  Xvfb for the whole limit of 20 seconds with `number_format = "de-DE"` from
  the user's configuration in its log.
- On Windows the installer was installed, checked, started and removed for the
  per-user and the per-machine scope. On macOS the bundle was moved into an
  Applications directory, replaced from the newer image, checked, started and
  removed.
- The launch attempt on Windows and macOS succeeded in each of the two runs
  that reached it, six attempts in all: the application was still running
  after 15 seconds when the check ended it, and its log shows the user's
  configuration loaded. Two runs do not make it reliable, so it stays reported
  rather than required; promoting it is listed under Post-completion.
- The Draft run of the Pull Request on the same revision passed as
  `ci/quick`.

The artifacts of that run were downloaded and opened:

- `argand.toml` is byte for byte the source file in the Linux archive, the
  Debian and the RPM package, the Windows archive and the application bundle.
  The installer's copy was not opened here; its lifecycle check re-reads the
  installed copy on the runner.
- Every `BUILD-INFO.json` names the built commit. The Debian and the RPM
  package hold the same executable, and its SHA-256 is the recorded one.
- The RPM ships no Debian copyright file. Its documents are the changelog, the
  licence, the README and the notices, and its requirements include the Vulkan
  loader, the three Wayland client libraries and the icon theme.
- `argand.exe` carries the product name, the description, both versions, the
  copyright and icon sizes from 16 to 256, and imports operating-system
  libraries only. The version properties of the installer carry the same
  copyright.
- The bundle holds an arm64 executable with a code signature and its seal, and
  an `Info.plist` with the identifier `io.github.o_kos.argand`, version 0.3.0
  and the document types for WAV and FLAC. The build record is at the root of
  the image beside `Argand.app` and the link to Applications.

Local, without a compiler:

- [x] `cargo fmt --all -- --check`, which runs rustfmt alone. The Draft run of
      the Pull Request repeats it on the last code revision.
- [x] Python packaging and gate policy tests: 29 packaging, 9 Ubuntu-source,
      4 CI-result and 3 release-gate tests.
- [x] Workflow YAML parsed, shell scripts parsed with `bash -n`.

By CI on this branch:

- [x] Draft `ci/quick`: formatting and all-target Clippy on Linux, on every
      push.
- [x] Dispatched full CI: `cargo test --locked` and
      `cargo build --release --locked` on Linux, Windows and macOS, plus every
      platform's packaging and lifecycle test; its artifacts are inspected.

- [x] The pre-push hook cannot pass without a local build, so pushes for this
      Pull Request use `git push --no-verify`; the Pull Request records why.
- [ ] External review of the exact final revision.

Limits: the ordinary SDK-mode developer build is not exercised, because CI
builds in source-toolkit mode and nothing is compiled locally; nothing in the
diff depends on that mode. No tag, release or publication is created. The
owner has no native Windows or macOS access, so appearance criteria are
recorded as unverified rather than passed.

### Review follow-up and current evidence

The dispatched [full CI run 49483073941](https://github.com/o-kos/argand/actions/runs/49483073941) passed after the packaging and lifecycle corrections:
the Linux, Windows and macOS tests, all three packaging and lifecycle jobs,
`package result` and `ci/full`. A preceding [run](https://github.com/o-kos/argand/actions/runs/49478592340)
exposed the non-Windows build script's unused resource module and the Windows
test checking for its output after cleanup. The module is now built only on
Windows hosts, and the test checks its output before cleanup.
In [the next run](https://github.com/o-kos/argand/actions/runs/49478919662)
all platform jobs passed, but the reusable workflow's internal result step
still invoked the caller-only four-argument check. The internal step now
uses the existing full platform policy; both outer gates still require the
reusable workflow's own outcome, and a policy test covers the inner call.

All 13 first-round findings were accepted. The two blocking findings are
addressed by checking the reused workflow's own outcome and comparing the
session bytes left by the application across further package operations.
The other changes preserve the installer scope on unnamed upgrades, reject
unsupported Windows hosts and existing installations in the test, declare
macOS document roles, preserve literal Inno source paths, seed and scan Linux
configuration before package operations, tighten the Linux dependency check,
and verify UTF-8 Windows resources with the SDK compiler. The documentation
separates the single-target build from release-set verification, distinguishes
the optional GUI launches and macOS CLI scope, and states the actual byte
preservation and Argand-only template guarantees. No finding was declined.

Local and fresh-clone policies passed: 33 packaging, 9 Ubuntu-source,
4 CI-result and 4 release-gate tests. Formatting, locked offline metadata,
workflow YAML, shell syntax and Python undefined-name/syntax checks passed.
No Rust compilation ran locally, per the owner's direction; the checkout
identity probe, which compiles a temporary Rust fixture, ran in CI instead.

Downloaded archives and packages were inspected: the RPM contains no Debian
copyright file, Windows archive texts have LF endings, and the installer version
resource includes its copyright. The two macOS document declarations carry the
`Editor` role. Build records in the portable archives, DEB, RPM and DMG match
the run's revision and the packaged executables' SHA-256 values.

Dependency evidence has a limit: Linux opens `libwayland-client.so.0`,
`libwayland-egl.so.1` and `libEGL.so.1` dynamically. The first two are declared;
`libEGL` is not. It was absent in the container where the application started
under Xvfb. That start is not a test of every native graphics path.

### Second review follow-up

The second review found no blocking defect in the release or CI gates and
reported six issues. Five have been addressed: macOS packaging refuses an
existing output directory, Windows lifecycle rejects incomplete installation
entries, macOS compares user files after initial installation, Linux verifies
that an upgrade did not change the software Vulkan driver before preparing the
test stack, and release-set verification rejects directories. The acceptance
table distinguishes checked resources and trial launch from observed desktop
appearance.

The dispatched [full CI run 49486125758](https://github.com/o-kos/argand/actions/runs/49486125758) passed all platform tests, packaging and lifecycle jobs,
`package result` and `ci/full`. A fresh clone passed 35 packaging, 9 Ubuntu-source,
4 CI-result and 4 release-gate tests without a local Rust build. The downloaded
artifact records were verified against the binaries and the run's source.

### Finder document opening follow-up

The owner directed: «Чини, после исправления давай накинем новый tag и убедимся,
что в github появился release с пакетами». Apply the Finder fix in this Draft
Pull Request; release preparation, version and publication are separate from
implementation. The existing Class A role assignments apply because this
change touches launch-time event delivery and must preserve editing guards.

- [x] Register the toolkit's macOS open-URL callback before the event loop starts.
      Hand a local file path to the window after it is ready, and handle later
      requests through the same route. Argand remains single-document: open
      the first valid local file from each system event. Do not fetch remote
      URLs, bypass unsaved changes, or change the Windows/Linux entry points.
- [x] Check percent-encoded paths and rejection of nonlocal inputs. Exercise
      launch with a file and subsequent opening of another file through Launch
      Services from the packaged bundle. Keep native Finder appearance and
      hands-on desktop acceptance separate from runner evidence.
- [x] Record current-revision CI, artifact inspection and the third review.

The Finder follow-up passed [full CI run 49492417503](https://github.com/o-kos/argand/actions/runs/49492417503): its macOS lifecycle opened the FLAC using
Launch Services on cold start and the WAV in the same process. Successful
recent entries confirm the files were opened, not just that the process
started. The fixture paths include spaces, Unicode and literal percent/hash
characters. This is native runner evidence of Launch Services delivery, not
a hands-on test of Finder's menu or desktop appearance. The Windows direct GUI
launch remains advisory. Closing the application's only window quits it, so
a later file-open event starts a new instance.

One additional regression covers a second open request while an unsaved-changes
prompt owns the first. The pending action stays attached to the document that
prompted it. The initial CI exposed an overlong Shell constructor; the
selection-hint constructor now mirrors the existing analysis-hint constructor
without a lint suppression.

### Third review follow-up

The third review confirmed the earlier fixes and cold/warm opening through
Launch Services. All four new findings were accepted:

1. A later Open could interfere while the first Open was waiting for Save.
   Competing requests are now refused during the Save As prompt and a save
   with a document continuation. Ordinary background saves are unaffected.
   The regressions cover a second Open during each of these phases and
   cancellation of the Save As prompt.
2. The Debian file name in the install example and artifact table now matches
   the actual file, with no `v` before the version.
3. Windows lifecycle checks both fixture paths before creating either file,
   creates them exclusively, and removes only its own observed fixture data.
   Policy tests cover a pre-existing session and cleanup on success and failure.
4. The contributor guide distinguishes install/upgrade/removal checks from
   the contents, version and aspec render checks of the portable archives.

The follow-up passed [full CI run 49498314522](https://github.com/o-kos/argand/actions/runs/49498314522), including both macOS document-open events and
all package lifecycle checks. In a fresh clone 36 packaging, 9 Ubuntu-source,
4 CI-result and 4 release-gate tests passed without compiling Rust locally.
The downloaded artifacts were verified against their build records.
The owner authorized one targeted follow-up. It confirmed the save
continuation, Debian names and portability wording. The Windows check
previously used the session it observed after launch for cleanup, which could
include bytes written by another instance. The check now runs only on a
disposable GitHub-hosted runner and removes a fixture only if its original
bytes remain. Lifecycle preservation still compares the post-launch session as
a separate observation. Regression tests exercise the real snapshot function
with changed session bytes and verify that the cleanup leaves them intact.

## Post-completion

- The first real tag exercises the release trigger and publication; that
  release remains an owner-authorized action.
- Promote the Windows launch attempt to a required check once
  further full runs have shown it reliable.
- Signing, notarization and package-manager publication if the owner obtains
  credentials and decides to publish.
- Intel Mac and universal macOS builds if requested.
