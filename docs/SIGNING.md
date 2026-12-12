# Setting up SignPath signing (maintainer notes)

1. Repository is public, with an OSI-approved license (MIT).
2. The real application source is in the repository and at least one release exists on the Releases page (built by the Release workflow).
3. Every page users download from mentions the [Code signing policy](../CODE_SIGNING_POLICY.md).
4. Product name in the built files is "Morph" (the window title and exe name), not the old working name.
5. Multi-factor authentication is on for the GitHub account.
6. Apply at https://signpath.org/apply.
7. After approval: create the project in SignPath, add the artifact configurations `binaries` and `installer` from `.signpath/`, link the GitHub repository as a trusted build system, create a CI user and add the secret and variables listed at the top of `.github/workflows/release.yml`.
8. Tag a release. Approve the signing request in SignPath when it arrives.
