# Versioning

* [Version history](versions.md) is the authoritative source for release dates and changed lines. Do not recalculate them from Git history, tags or the changelog.
* The [changelog](../../CHANGELOG.md) summarizes what users of the library notice, and keeps the `Unreleased` draft.
* [Changelog policy](changelog-policy.md) describes how to maintain it and complete a version step.

## Version numbers

* Versions before `0.1.0` promise nothing. Cargo treats each `0.x` as incompatible with the one before, so a breaking change raises `x` and anything else the last number.
* Raising the required Rust version counts as a breaking change.
* The owner decides when a version is cut and what its number is.

## Publishing

Publishing on crates.io is separate from cutting a version, and most versions are never published. It happens very rarely, only for a version that has proven itself in extensive testing and real use. A published version cannot be replaced or deleted at will, only marked as not to be used.

The owner decides each time. Agents never publish, and never remove `publish = false`, without explicit direction.

## Version step

A version step happens only when the owner asks. It is a commit of its own, after all others of that version.

1. Move the `Unreleased` draft into a dated entry, and start a new `Unreleased` section.
2. Raise the version in `Cargo.toml` and update `Cargo.lock`.
3. Add a row to the [version history](versions.md).
4. Use only the version as the commit message, such as `v0.1.0`.

The owner tags that commit with the same name. Tags are not pushed without explicit direction, and Bloodstone uses tags instead of GitHub Releases.
