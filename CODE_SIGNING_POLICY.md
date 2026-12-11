# Code signing policy

Windows builds of Morph are signed so that users can verify they come from this project and Windows SmartScreen does not block them.

**Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).**

> Status: the application to the SignPath Foundation program is pending. Until it is approved, release builds are unsigned.

## What gets signed

- Only binaries built from the source code in this repository, by the [Release workflow](.github/workflows/release.yml) on GitHub Actions: `Morph.exe`, its helper `sfx-stub.exe` and the `Morph-Setup` installer.
- Third-party programs that Morph downloads or uses (FFmpeg, Pandoc, PDFium, LibreOffice, Calibre) are **not** signed by this project.
- Every release is signed only after a team member manually approves the signing request in SignPath.

## Team roles

| Role | Members |
|---|---|
| Committers and reviewers | [@mert03032014-ops](https://github.com/mert03032014-ops) |
| Approvers | [@mert03032014-ops](https://github.com/mert03032014-ops) |

- **Committers** may change the source code without further review.
- **Reviewers** review every pull request from people who are not committers before it is merged.
- **Approvers** approve each signing request before a release is signed.

All team members use multi-factor authentication for GitHub and SignPath.

## Privacy policy

See [PRIVACY.md](PRIVACY.md). In short: Morph converts files locally and never uploads your files or personal data anywhere.
