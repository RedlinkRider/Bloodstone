# Changelog policy

The changelog is a permanent record for users of the library. It is not a transcript of every commit.

## The Unreleased section

* Whoever completes something meaningful records it in the same task: a feature, a fixed bug, a change to the public interface or to what scripts do. Routine details need no entry.
* Treat the section as a living summary. Combine, rewrite or remove entries as the work grows, and keep the wording factual. Remove an entry only when another covers it.
* If it is unclear whether something belongs there, ask the owner.
* Do not rewrite entries of finished versions, except to correct a factual error.

## Version entries

Every finished version opens like this:

```markdown
## v[major].[minor].[patch]

Released on [date].

[Short summary.]
```

Use only the categories that carry information, normally `Breaking changes`, `Features`, `Fixed bugs` and `Architecture`. Add `Known limitations` when it matters for judging the version.

* A breaking change says what callers have to do.
* An important limitation belongs in the same entry as the feature it limits.
* A version has at most 600 words, not counting headings, `Fixed bugs` and `Breaking changes`. An entry has at most 40.
* Merge entries of one area first, then cut detail that the documentation has. Never drop a bug fix, a breaking change or an important limitation to meet the limit.

## What a version covers

* A patch version describes the changes since the patch before it.
* A minor version describes the changes since the minor version before it, without repeating every patch.
* A major version covers only the significant changes since the major version before it.

Work from the complete Git diff and history, not from memory or the latest commit subjects. Never overstate compatibility, performance or completeness.
