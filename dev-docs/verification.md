# Verification

How to find out whether a change is right, and how to say so. The [Engineering standards](engineering-standards.md#testing) hold the rules; this page describes the method behind them.

## The idea

A check is worth something only if it could have failed. Before changing anything, write down the claim the change makes, then pick the check that would catch it being false.

1. **State the claim.** "Nothing a script notices changes", "this conversion now rounds as in UZDoom", "this is faster".
2. **Pick the checks** from the table below. Most changes need two or three.
3. **Record the state before the change.** A baseline taken afterwards proves nothing.
4. **Make one change**, run the narrowest check, read its output, and only then make the next.
5. **See the check fail once**, by breaking the code on purpose or running it on the old code.
6. **Run `cargo xtask check`** on exactly what will be committed.
7. **Report** what passed, what failed and what was not run.

| The claim | What proves it |
|---|---|
| A script does what it should | [A test that runs it](#tests-in-the-repository) |
| It behaves as in UZDoom | [The same script run in UZDoom](#comparing-with-uzdoom) |
| A faulty script is reported well | A test of the message, file and line |
| No input can crash or hang it | [Generated and damaged input](#damaged-input) |
| A refactoring changes nothing | [Recorded baseline](#recorded-baselines), plus the existing tests |
| A commit only moves code | [Diff of the moved lines](#commits-that-only-move-code) |
| It is faster | [Alternating measurements](#performance) |
| The tests would notice a mistake | [Mutation testing](#do-the-tests-notice) |
| The commit is complete | [Check of the staged snapshot](#checking-the-commit-itself) |

## Tests in the repository

* Prefer tests that load a small script and observe what it does. They survive a redesign of the stages, while tests of internal structures do not.
* Write one script per behavior, as short as possible, with a name that states the behavior.
* Test the edges: the largest and smallest integers, division by zero, empty strings and arrays, null, deep nesting.
* An expected value comes from UZDoom, documentation or reasoning, never from Bloodstone's own output. A test built from the present output only protects the present mistakes.
* **Two ways to the same answer.** Where a fast path exists, test it against the slow, obvious one.
* **Property tests** generate input and check what must hold for all of it. Commit the failing case they find.

### Script tests

Most tests should be only a script in `tests/scripts`, which needs no Rust code. The test program in `tests/suite` finds and loads each of them.

A script in `tests/scripts/errors` announces every error it should give, at the end of the faulty line. A missing, additional or different one fails the test:

```c
return 1 $ 2; // ERROR: unexpected character `$`
```

A script in `tests/scripts/run`, in any folder below it, has a class `Checks` whose `Run` checks everything by itself. The first check that fails, or a script without any, fails the test:

```c
class Checks
{
	static void Run() { Test.Equal(2 + 3, 5); }
}
```

`Test.Equal` is declared in [test.zs](../tests/scripts/test.zs), and the test program provides it. The same script runs in UZDoom if it gets a class `Test` that prints the comparison instead, and a `StaticEventHandler` that calls `Checks.Run()`.

Tests in Rust belong in `tests/suite` when a script cannot show the behavior, such as the public interface, limits, damaged input and the command line.

## Comparing with UZDoom

UZDoom decides what is right. Public documentation can be incomplete or out of date.

1. Write a small script that prints its results.
2. Run it in UZDoom and keep the output. Note its commit. With a release, note the version, and check whether the current UZDoom behaves differently.
3. Put the script and the expected results into a test, with the UZDoom commit in a comment.
4. When UZDoom changes, look at what changed in its scripting code. Check affected tests again, and change an expected result only when UZDoom really changed.

For tables, such as operators and conversions, compare every combination by script instead of a sample.

If UZDoom's behavior looks like a mistake, reproduce it when mods could depend on it, and record it as a [quirk](quirks.md). Otherwise ask the owner. Copy no code; see [Sources](engineering-standards.md#sources).

## Trying real scripts

Real scripts show what Bloodstone wrongly refuses. They say little about whether it catches mistakes, because they are mostly correct.

1. Keep them in a folder outside the repository, and never commit them.
2. Start with UZDoom's own scripts, since most mods build on them. Then take published mods.
3. Use a mod's release, not its source. Some authors write in a shorthand that their build tools turn into ZScript. Even a release can contain it, if it is a library meant to be copied into mods.
4. Record how many files pass, the most common first errors, and the exact version of the scripts.
5. Say how far they got: read, checked, compiled or run.

## Recorded baselines

This is the main tool for refactoring, once there is something to record.

1. Take a large set of scripts from a folder outside the repository, and the test scripts inside it.
2. Record what each stage makes of them: declarations, errors, bytecode and results, one line per script, so that a difference points to its script.
3. Run it twice on the old code. If the two records differ, the output is not deterministic. That is a bug of its own.
4. Compare after each commit. **Every difference is a bug, or a named exception** that you can explain and report.

A baseline shows that behavior is unchanged, not that it is right. An old bug passes it.

## Damaged input

* Give every stage malformed scripts: cut off in the middle, with changed characters, nested very deeply, with classes that inherit from themselves, or with huge numbers and names.
* Endless loops and endless recursion must end with an error at the host's limit.
* A host that returns wrong types or errors, or calls back at a bad moment, must not cause a panic either.
* Every input that once crashed Bloodstone becomes a test.

## Commits that only move code

* Compare the removed and added lines. Only imports, visibility and file headers may be new.
* The number of tests is the same before and after.

## Do the tests notice?

* **Break it on purpose.** Change the number or turn the condition around, and watch the new test fail. Then undo it.
* **[Mutation testing](engineering-standards.md#mutation-testing)** does this by machine.

## Performance

* Measure release builds of both versions, in separate target folders, on a quiet machine.
* Alternate the runs: old, new, old, new. Two runs of the same build show how much the machine varies. A gain smaller than that is no gain.
* Find where the time goes with a profiler before optimizing. Do not guess.
* Compare the results too. Faster code must still do the same.
* A small loop shows the cost of instructions, not of a mod. Say which one was measured.

Record the script, the machine, the numbers and their spread with the claim. Drop a change that turns out slower.

## Checking the commit itself

The working tree often holds more than the commit. `cargo xtask check --staged` catches a file that was never added, and a commit that builds only together with the next one. It ends with the ID of the tree it checked.

## Other platforms

The [Native target evaluation](../.github/workflows/native-target-evaluation.yml) workflow builds and tests the workspace on GitHub's Linux, Windows and macOS machines. It runs only when started by hand, under **Actions** on GitHub. It shows that the code builds and its tests pass there, no more.

## Checking documents

Documents make claims too, and they go stale in silence.

* Read each statement about the code next to the code. Look hardest at "yet", "for now" and "currently", at lists of supported things, and at numbers.
* Try what the document says works. Run the command.

## Reporting

* **Passed, failed, not run.** Name all three. "Should work" is none of them.
* **The scope of the evidence:** which scripts, which UZDoom version, which machine.
* **Old or new.** Run the old code to find out whether a fault is yours. Report an old one apart from the change, and put it in the [roadmap](roadmap.md#bugs).
* **What stays unknown.** A skipped test is not a passed one.

Afterwards, delete the temporary folders you made, and stop only the programs you started.

## What this cannot show

* "It parses" does not mean "it runs", and one working mod does not mean that mods work.
* Small tests visit a small part of what mods do. Real mods find what no test looks for.
