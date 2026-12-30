# Principles

What Bloodstone values. The concrete rules that follow from it are in the [Engineering standards](engineering-standards.md).

## Core principles

* **Rust first.** Build a Rust library, not C++ practices in Rust syntax. UZDoom decides what scripts do, never how our code is built.
* Prioritize correctness, maintainability, performance and long-term coherence.
* **Compatibility is the point.** Mods exist already and will not be rewritten for us. Where UZDoom and good taste disagree about the behavior of a script, UZDoom wins.
* **The library serves its callers.** Judge it by what a Rust developer can do with it and what a script author learns from its errors.
* **Performance is why Bloodstone exists.** Its long-term goal is to run scripts faster than UZDoom. Games run them for thousands of objects many times a second. Correct behavior still comes first: a fast wrong answer is worth nothing. See [Performance](engineering-standards.md#performance).
* **Weak machines count too.** Bloodstone should load and run scripts well on old and slow computers, not only on new ones with many cores. This is a goal and not a condition: it guides choices and measurements, but does not hold up a step or a release by itself.
* Avoid premature abstraction and unnecessary complexity. An optimization is not speculative when it follows a measurement or a known workload.
* Do not give up a known future need, such as saved games or nested calls, merely to simplify a first version.

## Dependencies

Use established Rust libraries where they bring real technical benefit. There is no need to avoid dependencies at the cost of quality. The design stays our own, however: do not build Bloodstone on another scripting engine.

## Decisions

When making a significant technical decision:

* Consider several workable approaches, with their immediate and long-term consequences.
* Name the assumptions and limits.
* Recommend one, with clear reasons.
* Record it in the [architecture](architecture.md#decided).

Keep established requirements apart from proposals and experiments. An unapproved proposal is not a requirement. Discuss commitments that are hard to undo before making them. Small, reversible decisions need no discussion.

## Compatibility

Compatibility is a claim about a defined script, behavior and version of UZDoom, with evidence. That a script loads does not show that it runs correctly, and one working mod does not show that others work. Describe behavior as implemented, partial, unsupported or untested, and never present a plan as a feature.

## Ownership

Preserve Bloodstone as one coherent design. Respect existing decisions while staying willing to revisit them for good reasons. The aim is not merely to produce code, but to build a library that is sound and can be maintained for years.
