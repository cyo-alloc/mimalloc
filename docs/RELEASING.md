# Releasing

`cyo-mimalloc-sys` and `cyo-mimalloc` are released together, at one version, with [touchgate](https://github.com/borink-org/touchgate). Its README describes the process and what it guarantees. This file records how this repository is set up for it.

## A release

1. Prepare the release on `master` and push it. touchgate dates the `## Unreleased` section of `CHANGELOG.md`. It sets the version on both crates and on the workspace requirement on `cyo-mimalloc-sys`.

   ```nu
   touchgate prepare 0.0.3 --land
   ```

2. Approve the tip of `master` with the release key, on the same day or the next. The key asks for its PIN and a touch. touchgate then starts `release.yml` on `publish` with the signed approval.

   ```nu
   touchgate approve
   ```

3. `release.yml` checks the approval, waits for the checks on the release commit, and publishes `cyo-mimalloc-sys` and then `cyo-mimalloc` to crates.io. Only then does it tag `v<version>` and make the GitHub release, with the approval attached as `touchgate-approval.txt`.

Install touchgate with `cargo install --locked --git https://github.com/borink-org/touchgate`.

Every pull request that changes either crate adds a line under `## Unreleased`, or carries the `no-changelog` label. The `touchgate` workflow checks both, and that the newest released section of the changelog is the crates' version.

## Settings

The release depends on these settings. The owner account of the `cyo-alloc` organization makes them, and no tool or agent holds its credentials.

- `tiptenbrink` has the Maintain or Write role on this repository, not Admin.
- The `publish` branch holds the copy of `release.yml` that runs. A ruleset restricts its creation, updates and deletion, and blocks force pushes, and only organization administrators can bypass it. `master` needs a `release.yml` too, because GitHub starts a workflow by hand only if the default branch has a file at that path. The `release` environment refuses the publish job of a run from `master`, so only the copy on `publish` can publish. Keep the `master` copy the same as the `publish` copy, so that `master` shows what runs.
- The `release` environment admits the `publish` branch alone, by its exact name.
- Immutable releases are on.
- On crates.io, both crates trust only the workflow `release.yml` of `cyo-alloc/mimalloc` in the environment `release`, with Trusted Publishing only turned on and no API tokens.

`release.yml` and `touchgate.yml` install touchgate from a release, pinned to its commit. The install action checks that touchgate's own release workflow built and attested the binary from that commit. To move to a new touchgate release, read what it changes. Then change the commit in every install step of both files, on `master` and on `publish`.
