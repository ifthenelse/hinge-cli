# Changelog

User-visible and operationally material changes. Generate entries from the agreed release process
rather than editing several version sources by hand. Format: [Keep a Changelog](https://keepachangelog.com), [SemVer](https://semver.org).

## [Unreleased]

## [0.3.0] - 2026-12-05
### Added
- `hinge auth capture` shows a spinner and a progress bar (elapsed, remaining, bar against the 5-minute
  limit) on stderr while it waits. Only in a terminal; never with `--json`. The wait ends as soon as the
  session is captured.
- After a capture the session is checked with the same call as `auth status`; the result is reported and
  a failed check keeps the saved file and says so.
- Coloured `✔` / `✘` / `⚠` result lines for `auth capture`, `auth status` and `auth logout`, hand-written
  ANSI, with plain `OK:` / `ERROR:` / `WARN:` when not a terminal and `NO_COLOR` honoured.
- Ctrl+C during `auth capture` cancels cleanly (mitmproxy stopped, temp files removed, "Cancelled" message). Adds the `ctrlc` dependency.
- `hinge auth import` also accepts a HAR export or a saved `curl` command (newest Hinge request, allow-listed headers only).
### Changed
- `hinge auth import` checks the new session before saving and refuses an expired or rejected one. It refuses while
  a working session is already saved (`auth logout` first) and replaces an expired one with a notice. The expiry
  message now says to run `hinge auth capture` again.
- Capture instructions explain what `mitm.it` is, what trusting the certificate allows, and that the VPN
  is off only while capturing.
- `auth logout` says whether there was a session to delete. Errors print with the `✘` / `ERROR:` prefix
  (text mode only; `--json` is unchanged). Capture removes its temp files on timeout and errors.
- README, Pages and `docs/deployment.md`: `brew install ifthenelse/tap/hinge`, mitmproxy needed for `auth capture`, and the tap update step in the release process.
- `docs/auth.md`: `auth capture` already saves the session; `auth import` is only for manual captures.
## [0.2.13] - 2026-12-05
### Fixed
- `hinge auth import` deleted the saved session when given the saved session file itself (the path
  `hinge auth capture` prints), leaving you signed out. It now leaves that file alone.

## [0.2.12] - 2026-12-04
### Changed
- README, Pages and `docs/deployment.md` state that the macOS binaries (verified in v0.2.11) are signed
  with a Developer ID certificate and notarized, and that only the Windows binary is unsigned. Added the
  signing secrets and a verification command to the deployment doc.

## [0.2.11] - 2026-12-04
### Changed
- `release.yml` signs the macOS binaries with a Developer ID Application certificate (hardened runtime,
  secure timestamp) and notarizes them with `notarytool` before packaging. A signing or notarization
  failure fails the build. The Windows binary stays unsigned. Needs six repository secrets
  (`MACOS_CERT_P12`, `MACOS_CERT_PASSWORD`, `APPLE_TEAM_ID`, `APPLE_API_KEY_P8`, `APPLE_API_KEY_ID`,
  `APPLE_API_ISSUER_ID`).

## [0.2.10] - 2026-12-03
### Changed
- README and Pages explain how to verify a download against `SHA256SUMS`.
- The project is distributed as compiled binaries only: removed the crates.io package metadata, set
  `publish = false`, and rewrote `docs/deployment.md` around the GitHub Release workflow (it still described
  tagging by hand and `cargo publish`).

## [0.2.9] - 2026-12-03
### Changed
- Release workflow publishes a `SHA256SUMS` file with the binaries and adds a downloads table (tag-specific
  links, checksum note, unsigned notice) to the release notes.

## [0.2.8] - 2026-12-01
### Changed
- README and Pages: the Visual C++ Redistributable link returned 404; now points at the current page.
- README links to `CODE_OF_CONDUCT.md`.
- README and Pages: a dedicated "Build from source" section, last in Installation, with prerequisites
  (Rust 1.85+, Git, C linker per OS) before the commands and where the binary ends up.

## [0.2.7] - 2026-11-30
### Added
- Issue templates (bug report, feature request; blank issues off, security reports routed to private
  advisories), `CODE_OF_CONDUCT.md`, and crates.io package metadata (`readme`, `keywords`, `categories`).

## [0.2.6] - 2026-11-29
### Added
- GitHub Pages: Open Graph and Twitter card metadata plus `docs/og.png` (the social preview), so shared
  links to the site show a card.

## [0.2.5] - 2026-11-28
### Added
- CI `smoke` job: builds the release binary and smoke-tests it (`scripts/smoke`: version, help, offline
  auth import/logout, secret env://) on Ubuntu, macOS and Windows. The Release workflow runs the same
  smoke test on each binary it ships (except the cross-compiled Intel macOS one).
- README and GitHub Pages: latest-version download links for the three OSes, alternative install
  routes (`cargo install --git`, from source), and software and hardware requirements.
### Changed
- Release assets now have version-less names (`hinge-<target>.tar.gz|zip`) so
  `releases/latest/download/...` links stay stable. Links work from the next release on; v0.2.2 keeps
  its versioned names.

## [0.2.4] - 2026-11-28
### Fixed
- GitHub Pages landing page still showed the old Node.js install (`npm install`, `hinge auth import`). It
  now shows prebuilt binaries from Releases, the Rust build from source, and `hinge auth capture`.

## [0.2.3] - 2026-11-28
### Added
- `.github/assets/social-preview.svg` (+ rendered `.png`, 1280×640): link-preview card for Show HN/Reddit/social shares. Not wired up automatically — GitHub's repository social-preview image has no API, so it needs uploading once at Settings → General → Social preview.

## [0.2.2] - 2026-11-28
### Added
- `.github/workflows/release.yml`: on-demand (manual-dispatch only) GitHub Release, building `hinge`
  for Linux, macOS (x86_64 + arm64) and Windows and tagging `v<version>`.
- `.github/workflows/pages.yml`: on-demand (manual-dispatch only) GitHub Pages deploy of `docs/`.
- GitHub Pages enabled (Actions build) at https://ifthenelse.github.io/hinge-cli/; linked from the
  README and set as the repository homepage. Repository topics added.
### Changed
- Branch protection on `main` now requires all four CI checks (`verify`, `codeql`, `secret-scan`,
  `dependency-audit`), not just `verify`.

## [0.2.1] - 2026-11-28
### Added
- `hinge auth capture`: runs the session-capture steps for you (starts the local proxy, prints what
  to do on the phone, waits, imports, cleans up) instead of requiring mitmproxy to be run by hand.
  `hinge auth import <file>` is unchanged and still works for anyone who prefers the manual steps or
  needs to script the capture themselves.

## [0.2.0] - 2026-11-28
### Changed
- **Rewritten in Rust** (edition 2024; clap, tokio, reqwest with rustls, serde). All commands and
  output formats are preserved: `doctor`, `tier`, `limits`, `auth import|status|logout`, `inspect`,
  `secret`, the global `--json` flag, `HINGE_*` environment variables and the `op://`, `bw://`,
  `keychain://`, `cmd://`, `env://` secret references. Appium is now spoken over the W3C WebDriver HTTP
  protocol directly. Build with `cargo build --release` (binary `target/release/hinge`); Node.js is no
  longer needed.
- Every HTTP request now sends the user agent of a generic Android phone. The session's own
  `user-agent` is no longer stored (`hinge_token.py` and `auth import` drop it).
- CI, the Security workflow (`cargo audit`, CodeQL for Rust), Dependabot (cargo), `CONTRIBUTING.md`, the
  README, `AGENTS.md` and `docs/` updated for the Rust toolchain; the demo GIF was re-recorded.
- The version source is now `Cargo.toml` (was `package.json`).
### Removed
- The TypeScript sources, `package.json`, `package-lock.json`, `tsconfig*.json` and `.node-version`.

## [0.1.6] - 2026-11-28
### Added
- `docs/index.html`: single-file landing page for GitHub Pages with an animated ASCII background
  (hearts, roses, swipe cards, chat bubbles, hinges) drawn on a canvas behind the content. Honours
  light/dark and `prefers-reduced-motion` (static frame). `docs/.nojekyll` serves it as-is.

## [0.1.5] - 2026-11-28
### Changed
- Logo: the `>_` prompt chevron is now a pink heart rotated 90° counter-clockwise (tip pointing right),
  keeping the underscore; symbol and light/dark banner SVGs updated.
### Added
- README "Trademarks and affiliation" section: Hinge is a trademark of Hinge, Inc.; the project is
  unaffiliated and claims no rights in their marks.

## [0.1.4] - 2026-11-27
### Changed
- `.gitignore` now ignores `.claude/`, `.codex/` and `launches/` (local agent tooling and launch-pipeline
  artifacts), replacing the narrower `.claude/` entries.

## [0.1.3] - 2026-11-25
### Added
- Project logo (`.github/assets/hinge-cli-symbol-{black,white}.svg`) and a light/dark README banner
  (`.github/assets/banner-{light,dark}.svg`), shown via GitHub's `prefers-color-scheme` `<picture>`
  pattern.
- Recorded CLI demo GIF (`.github/assets/demo.gif`, source `.github/assets/demo.tape`) embedded in
  `README.md`, showing `hinge --help`, a clean "not signed in" disclosure from `hinge tier`, and
  `hinge auth import`. Re-recording instructions in `CONTRIBUTING.md`.

## [0.1.2] - 2026-11-25
### Fixed
- `package.json`'s `description` and the CLI's own `--help` text still said the tool was "driven
  through Appium and WebDriverAgent" — stale since the reverse-engineered HTTP API client was built;
  Appium is only used by the one-time `hinge inspect` exploration command. Corrected both.
- README's `HINGE_APPIUM_URL` default (`localhost:4723`) didn't match the actual code/`.env.example`
  default (`127.0.0.1:4723`). Corrected.

## [0.1.1] - 2026-11-24
### Changed
- Filled functional/technical documentation scaffolding: `intent.md`, `README.md`, `CONTRIBUTING.md`,
  `SECURITY.md`, `docs/architecture.md`, `docs/deployment.md`, `docs/testing.md`,
  `docs/security/threat-model.md`, `.env.example`.
- Overhauled `README.md` for launch: badges, verified Quickstart, Features and Configuration
  sections, disclosed-risk/manual-only positioning.
### Added
- `.agents/product-marketing.md` — product marketing context (positioning, messaging, anti-persona).
