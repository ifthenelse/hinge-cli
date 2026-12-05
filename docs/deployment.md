# Deployment

hinge-cli has no server and no hosted environment. "Deployment" means publishing versioned, compiled binaries
as GitHub Release assets that members download and run locally. The project is not published as a crate.
There is no staging/production split for a local CLI.

## Environments and promotion path
| Environment | Purpose | Promotion from | Approval |
| --- | --- | --- | --- |
| local (dev) | member's own machine, running against the real Hinge API with their own session | n/a | n/a |
| GitHub Release | compiled binaries for Windows, macOS (Apple silicon, Intel) and Linux, plus `SHA256SUMS` | `main`, tag `v<Cargo.toml version>` | maintainer (self-review; single-maintainer repo, see CONTRIBUTING.md) |
| Homebrew tap | `brew install ifthenelse/tap/hinge`, formula pinned to a release | the GitHub Release | maintainer, PR in the tap repo |
| GitHub Pages | landing page (`docs/`) | `main` | maintainer, on demand |

## Release
1. Bump `version` in `Cargo.toml` (the single version source) in a PR, add a `CHANGELOG.md` entry, and merge it.
2. `scripts/verify` must be green; CI also smoke-tests the release binary on Ubuntu, macOS and Windows.
3. Run `gh workflow run release.yml`. It refuses to re-release an existing version, builds and smoke-tests
   each target, creates the tag, and publishes the binaries, `SHA256SUMS` and notes.
4. Update the Homebrew formula in [ifthenelse/homebrew-tap](https://github.com/ifthenelse/homebrew-tap)
   (`Formula/hinge.rb`): new version, and the SHA256 values from the release's `SHA256SUMS`, in a PR there.
5. Check that every `releases/latest/download/<asset>` link returns 200 and run one downloaded binary.
6. If `docs/` changed, run `gh workflow run pages.yml`.

## Smoke tests
`scripts/smoke [path-to-binary]` runs offline checks (version, help, auth import/logout, secret resolution).
After installing a downloaded binary you can also run:
- `hinge doctor` — checks Appium reachability (only relevant if `inspect` will be used).
- `hinge auth status` — confirms a session, once imported, is accepted by Hinge's API.
- `hinge tier` — confirms a real authenticated call round-trips correctly.

## Rollback
There is nothing running to roll back (no server). If a published version is broken, fix it and release a
patched version. Edit the broken release's notes to point to the fix; do not move its tag or replace its assets.

## Open items
- The Windows binary is unsigned (documented in the README). The macOS binaries are signed with a Developer
  ID Application certificate and notarized in `release.yml`, which reads six repository secrets (the
  certificate, its password, the team ID and an App Store Connect API key; see the signing step). Check a release with `codesign -dv --verbose=2 hinge` (a bare binary cannot be
  stapled, so Gatekeeper checks notarization online; `spctl` rejects bare CLI binaries as "not an app").
- No arm64 builds for Linux or Windows; those users build from source.
