# Rust API guidelines

Bloodstone is a library, so its public interface is its product. Its callers are Rust developers who have never seen the code. Review everything they can reach: re-exports, public fields, variants, trait implementations and features. `xtask` is outside this policy.

The [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) give the general advice, and the C- labels name entries of their [checklist](https://rust-lang.github.io/api-guidelines/checklist.html). Start with a caller's task. Can a developer find the operation, supply valid input, understand its cost and recover from failure using only the public documentation?

## Scope of review

Apply every relevant rule to new and changed interfaces, and record the reason for each exception. A guideline never authorizes weakening safety, dependency or compatibility rules.

* Identify the public path and the affected callers before changing an interface. Check construction, exhaustive matches, trait bounds, lifetimes, features and observable behavior as well as signatures.
* Use the narrowest visibility that serves actual callers. Widening an interface later is easy, narrowing it is not.
* Do not expose types of dependencies. An upgrade would then break callers. (C-STABLE)
* Prefer adding to breaking. Until version 0.1.0 anything may change, but the handover says how callers adapt.
* Record significant changes in the [changelog](../CHANGELOG.md). (C-RELNOTES)

## Find and call an operation

* Follow Rust casing and a consistent word order. Name features for the capability. Leave out `get_`, and reserve `get` for lookups. (C-CASE, C-WORD-ORDER, C-FEATURE, C-GETTER)
* Put operations on their natural receiver and constructors on the resulting type. Use `as_` for cheap views, `to_` for conversions that cost and `into_` for those that consume. Prefer `From`, `TryFrom` and `AsRef` where the contract fits. (C-METHOD, C-CTOR, C-CONV, C-CONV-SPECIFIC, C-CONV-TRAITS)
* Give collections the iterators that make sense, with matching names. (C-ITER, C-ITER-TY, C-COLLECT)
* Keep operators conventional, and reserve dereferencing for smart pointers. (C-OVERLOAD, C-DEREF, C-SMART-PTR)
* For exported macros, match the syntax of the expansion, and test them where items, attributes and visibility occur. (C-EVOCATIVE, C-MACRO-TY, C-ANYWHERE, C-MACRO-ATTR, C-MACRO-VIS)

## Supply valid data and control costs

* Use separate types for values that are easy to confuse, such as IDs of classes, functions and objects. Prefer named modes to boolean arguments, and a builder when construction has many options. Validate at entry. (C-NEWTYPE, C-CUSTOM-TYPE, C-BITFLAG, C-BUILDER, C-VALIDATE)
* Keep fields private when they must agree with each other. Hide implementation types behind wrappers, constrain generics only where needed, and seal traits that only Bloodstone may implement. (C-STRUCT-PRIVATE, C-NEWTYPE-HIDE, C-STRUCT-BOUNDS, C-SEALED)
* Mark public enums and structs that are likely to grow as `#[non_exhaustive]`.
* Traits that a host implements stay small. A new method gets a default where possible.
* Borrow what the caller keeps, and return values directly. For reusable buffers, describe allocation, whether contents are appended or replaced, and what they hold after a failure. (C-CALLER-CONTROL, C-NO-OUT, C-INTERMEDIATE)
* Choose the narrowest useful parameter type. Keep traits usable as trait objects when callers need to mix implementations. (C-GENERIC, C-RW-VALUE, C-OBJECT)

## Integrate, diagnose and recover

* Consider clone, copy, equality, ordering, hashing, default and display for each type. Preserve `Send` and `Sync` where possible, and test promised bounds. Deriving Serde can commit a private representation to a file format, so do it only for a concrete need. (C-COMMON-TRAITS, C-SEND-SYNC, C-NUM-FMT, C-SERDE)
* Give public types useful `Debug` output, and summarize large contents. (C-DEBUG, C-DEBUG-NONEMPTY)
* Errors implement `Display` and `std::error::Error`, keep their source, and are `Send + Sync + 'static`. Callers can tell cases apart without reading the text. (C-GOOD-ERR)
* Keep mistakes in a script apart from mistakes by the host. A script author fixes one, a Rust developer the other.
* Keep `Drop` from failing or blocking. Offer an explicit operation instead. (C-DTOR-FAIL, C-DTOR-BLOCK)

## Learn from rustdoc

* Start the crate's page with its role and a minimal workflow. Give each public operation a tested example, or link to a shared one. Show a useful result, and pass errors on with `?`. (C-CRATE-DOC, C-EXAMPLE, C-QUESTION-MARK, C-LINK)
* Explain obligations, units, state changes and what makes an ID or reference invalid. Describe failures under Errors. Hiding an item in rustdoc leaves it callable, so keep internal helpers private. (C-FAILURE, C-HIDDEN)
* Before publication, review the package's description and links. Keep the GPL-3.0-or-later license and decline the checklist's preference for a permissive one. (C-METADATA, C-PERMISSIVE)

## Verify the public interface

Lints demand documentation, `Debug` and working links. They cannot tell whether a contract is accurate.

1. Use the change from a caller's side, in a test or example with only public items. Try failure and recovery too.
2. Build the documentation with `cargo doc --no-deps --open`, and read the changed pages as a newcomer would.
3. Run `cargo xtask check`.
4. Say in the handover which public paths changed, how callers adapt, what input is rejected, and what the compiler cannot check.

Where callers' needs and these rules conflict, list the exception here with its reason. There are none so far.
