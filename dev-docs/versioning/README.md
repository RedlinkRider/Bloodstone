# Versioning

* [Version history](versions.md) is the authoritative source for release dates and changed lines. Do not recalculate them from Git history, tags or the changelog.
* The [changelog](../../CHANGELOG.md) summarizes what users of the library notice, and keeps the `Unreleased` draft.
* [Changelog policy](changelog-policy.md) describes how to maintain it and complete a version step.

## Version numbers

* Versions before `0.1.0` promise nothing. Cargo treats each `0.x` as incompatible with the one before, so a breaking change raises `x` and anything else the last number.
* Raising the required Rust version counts as a breaking change.
* The [roadmap](../roadmap.md) says what the next version has to meet. Until it is cut, the `Unreleased` section of the changelog shows the progress.
* The owner decides when a version is cut and what its number is.

## Publishing

Every version gets a tag and a GitHub Release. Publishing on crates.io is separate, and not every version is published there. It happens only for a version that has proven itself in extensive testing and real use. A published version cannot be replaced or deleted at will, only marked as not to be used.

`v0.1.0` is released on GitHub only. The first version on crates.io should meet all of these:

- [Redlink](https://github.com/RedlinkRider/Redlink) uses Bloodstone for something real, not only for a trial.
- Text and arrays work, so that scripts of others have a chance to load.
- No script takes gigabytes of memory while loading. See the [bugs](../roadmap.md#bugs).
- [SECURITY.md](../../SECURITY.md) says how to report a problem.

Until then, a program can depend on a tag on GitHub. The one reason to publish earlier is the name: nobody had taken `bloodstone` on crates.io on 2027-01-01, but somebody could.

The owner decides each time. Agents never publish, and never remove `publish = false`, without explicit direction.

## Version step

A version step happens only when the owner asks. It is a commit of its own, after all others of that version.

1. Move the `Unreleased` draft into a dated entry, and start a new `Unreleased` section.
2. Raise the version in `Cargo.toml` and update `Cargo.lock`.
3. Add a row to the [version history](versions.md).
4. Check the text of the Release with `cargo xtask release-notes`.
5. Use only the version as the commit message, such as `v0.1.0`.

The owner tags that commit with the same name. Tags are not pushed without explicit direction.

Each tagged version then gets a [GitHub Release](https://github.com/RedlinkRider/Bloodstone/releases). The [Release](../../.github/workflows/release.yml) workflow creates it when the tag arrives, if all checks pass there. Its text is the changelog entry of that version, with a link to the comparison with the version before. No other text is written for it.

`cargo xtask release-notes v0.1.0` shows that text beforehand. It fails if the changelog has no entry for the version, or if `Cargo.toml` names another one. A link in an entry has to be a whole address, because a Release does not know the files beside the changelog.
