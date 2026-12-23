# FLS tests

One test file per language construct, each run as a whole crate through a backend by `test-driver --suite fls`: Lean, F\*, and ProVerif have runners; the per-backend directives below leave room for others. The files under `src/` are also compiled as modules of the `fls-tests` crate in this directory, where `cargo test` runs the Rust half of every `equiv` function: once in hax mode, with the `--cfg hax` of the repository's `.cargo/config.toml`, and once with `RUSTFLAGS=""`, where the `hax_lib` assertions are checked.

## Checklist for a new test

1. **Location.** `src/<chapter>/<section>/<name>.rs`, where `<chapter>` is the slug of the FLS source file (`expressions`) and `<section>` the slug of the innermost section heading above the paragraph (`call-expressions`). Both are columns of `tests/fls-ids.txt` (`tests/hax-ids.txt` for the `hax` chapter): the `chapter` column is the chapter directory and the `section` column the section directory. A paragraph directly under the chapter heading has the chapter slug as its section, so its test lives at `src/<chapter>/<chapter>/<name>.rs`. Every identifier a test claims must belong to its chapter directory, and at least one to its section directory.
2. **Header.** The first lines of the file are `//!` directives; only `//!` lines are read, not `#![doc = "..."]` or `/*! */` comments. The header ends at the first line that is neither empty nor a `//!` line.
   - `@fls: <id>, <id>, ...` lists the paragraph identifiers the test covers. Required.
   - `@title: <text>` is the row label of the report. Required.
   - `@feature: <row>, <row>, ...` names the rows of `docs/manual/input-language/features.toml` whose constructs the test exercises, and stands directly after `@title`. Optional: the input-language index lists a test without it under the row of its section.
   - `@<backend>(tier): supported | unsupported`, one line per backend the test is run on, at least one. A backend without a tier line does not run the test.
   - `@<backend>(stage): <stage>` is the stage the backend's pipeline reaches on the test, from `charon-rejected`, `aeneas-rejected`, `extracted`, `elaborates`, and `checked` for Lean, from `rejected`, `extracted`, `lax-checked`, `typechecked`, and `checked` for F\*, and from `rejected`, `extracted`, `parsed`, and `checked` for ProVerif (see "Running the suite"). It is omitted when the test reaches the top stage, `checked`, and written by `--update-results` (see "Updating the stages"). The stage and the tier give the classification the report shows: `supported` for a supported test at the top stage, `unconfirmed` for a supported ProVerif test at `parsed`, `planned` for any other supported test below the top stage, `unsupported` for an unsupported test below the first stage at which the target language accepts the output (`elaborates` for Lean, `typechecked` for F\*, `checked` for ProVerif), and `unexpectedly accepted` from there.
   - `@<backend>(reason): <text>` explains a stage below the tier, or a tier that is not `supported`. Required for every gap; see "Triaging a chapter". `fls coverage` warns when a reason accompanies a test whose classification is `supported`, since the report never shows it.
   - `@no-equiv: <reason>` declares that the test has no `equiv` function on purpose; see step 5.
   - `@cli`, `@off`, and `@fail` are not accepted.
3. **One construct per test.** A test exercises one construct with the smallest program that gives it an observable value. Use nothing beyond `core`, `alloc`, and `hax-lib`, and limit the supporting constructs to those the FLS chapters before it introduce, so that a stage change can be attributed to the construct under test. One section holds as many tests as it has constructs, typically one to four.
   - **Formatting.** CI checks every test file with rustfmt. Syntax that rustfmt rewrites, such as an empty statement, an implicit `extern` ABI, `pub(in super)`, or nested parentheses, keeps its form under `#[rustfmt::skip]` on the item.
   - **Naming.** Snake case, naming the construct and the aspect exercised: `labeled_break_outer`, `tuple_struct`, `option_map`.
4. **Semantic oracle.** Mark every guard function with `#[hax_test::equiv]`. A guard is a `pub fn <name>() -> bool` free function, at the crate root or in an inline module whose name aeneas keeps in Lean (not `core` or `alloc`, which it renames), without parameters or generics, and with no `#[cfg]` attribute on it or on an enclosing inline module, since the driver checks every guard on the backend side. The macro adds a `#[test]` that asserts the function returns `true`; the driver asserts the same on the backend side, for Lean with a `#guard (<name>).reducesTo true` line, for F\* with an `assert_norm (<name> () == true)` line, and for ProVerif with a process that emits an event when the guard does not return `true` and a query that the event is unreachable. The macro's arguments `skip_lean` and `panics` are not accepted in FLS tests.
5. **Constructs without an observable value** declare `@no-equiv: <reason>` instead of a guard function: lifetimes, `#[repr]`, `PhantomData`, marker traits, and the other rows the input-language reference lists as erased by the value model. An item that extracts as an axiom, such as an opaque item or a function of an `extern` block, declares it too, since a guard calling it cannot evaluate without a hand-written model; the test then checks that the extraction builds. A test whose tier is `unsupported` for every backend needs neither.
6. **No crate-level attributes** such as `#![no_std]`, since the file is also compiled as a module of the `fls-tests` crate. A test of a `hax-lib` API that exists only in hax mode carries `#![cfg(hax)]` below its header, so that only the hax-mode run compiles it.
7. **No auxiliary files.** A test is a single file; a `mod name;` declaration is rejected.
8. **Coverage.** Every identifier of `tests/fls-ids.txt` and `tests/hax-ids.txt` is either claimed by a test or listed in `tests/fls-excluded.toml`, unless its chapter is in `pending-chapters` or it carries the `informational` flag; an informational paragraph is never excluded. The exclusion file has one table per chapter and category (`[expressions.legality]`) with a shared `reason`, an `ids` array, and an optional `overrides` table for identifiers whose reason differs; the categories are `lexical`, `legality`, `out-of-scope`, `unsafe`, `ffi`, `inline-assembly`, `concurrency`, and `macro-expanded`. An identifier that is both claimed and excluded is an error, since the exclusion is stale. A pending chapter may not have exclusion tables; the closing pull request of a chapter removes it from `pending-chapters` and adds its tables.

## Triaging a chapter

A chapter is triaged paragraph by paragraph, in specification order, into test claims and exclusion entries. Chapters above 300 paragraphs (`expressions`, `types-and-traits`, `entities-and-resolution`, `inline-assembly`) may land their tests in several pull requests grouped by sections while the chapter stays pending; the closing pull request adds the exclusion tables and removes the chapter from `pending-chapters`. Smaller chapters are one pull request.

### Rules

- A paragraph is **claimed by a test** when it defines a construct, states what the construct means or evaluates to, or illustrates it: Dynamic Semantics, definitional Legality Rules, Syntax, and Examples paragraphs. A test claims every paragraph of its section that its code exercises, and the Examples paragraph of the section when there is one. Several tests may claim the same paragraph.
- A Legality Rules paragraph goes to **`legality`** when its violation is rejected by rustc before hax sees the program, since the suite holds compiling programs only: "shall" and "shall not" constraints, static errors, type inference, type unification, type coercion, subtyping and variance, lifetime elision, object safety, implementation coherence and conformance, generic conformance, name resolution, visibility, and the crate and module structure.
- Undefined Behavior paragraphs go to **`unsafe`**, since undefined behavior needs unsafe code. Paragraphs about layout, representation, `#[repr]`, alignment, ABI, and the panic and unwinding strategy go to **`out-of-scope`**: the value model erases them and they have no value semantics to observe. Implementation Permissions of `ffi` go to **`ffi`**.
- A paragraph stating that an evaluation panics goes to **`out-of-scope`**, since a guard observes only the value of an evaluation that returns.
- An **unsupported construct** (the value-model boundary of the input-language reference: `union`, `static mut`, raw pointers and the other `unsafe` operations, `Cell`, `async fn`, atomics) gets one test when a compiling crate can exhibit it, with tier `unsupported` and a reason citing that boundary, so that the report shows the rejection and the classification catches an unexpected acceptance. The paragraphs that detail the construct beyond what the test exhibits go to the matching category: `unsafe`, `ffi`, `inline-assembly`, `concurrency`, or `out-of-scope` for `async`, generators, and `catch_unwind`.
- **Macros.** `macro_rules!` declarations, invocations, and `#[derive]` get tests showing that the expansion extracts. Paragraphs about the macro machinery (matching, transcription, hygiene, procedural macros) go to `macro-expanded`.
- **Attributes.** One test per attribute the input-language reference lists as transparent or erased (`derive`, `cfg`, `cfg_attr`, `repr`, `inline`, `must_use`, `non_exhaustive`, `track_caller`, the lint attributes) showing that the annotated item extracts and behaves as unannotated, with `@no-equiv` where nothing is observable. Attributes about compilation, linkage, testing, documentation, and macros go to `legality`, `out-of-scope` (linkage, `#[test]`, `#[doc]`), `macro-expanded` (`#[proc_macro*]`), or `ffi` (`#[link*]`, `#[no_mangle]`), whichever names the reason.
- **Erased constructs** (lifetimes, `PhantomData`, marker traits, type aliases, visibility, `Box` indirection) get tests with `@no-equiv` and tier `supported`; a test may combine an erased construct with a guard that observes the value it decorates, in which case it needs no `@no-equiv`.
- **Tiers** follow the `scope` and the notes of the rows of `docs/manual/input-language/features.toml` that the test names; a test that names no row follows the section of the input-language reference that describes its construct, and an exclusion specific to one backend follows the representation page of that backend. The F\* tier of a test agrees with its Lean tier, since F\* targets the same input language, except where F\* requires panic freedom, as the [panic-freedom section](../../docs/manual/fstar/input-language.md#panic-freedom) of the F\* representation page states. The ProVerif tier is `unsupported` where the Lean tier is, and where the test uses a construct outside the ProVerif subset, such as a `while` loop or a closure, which the [subset section](../../docs/manual/proverif/input-language.md#subset) of the ProVerif representation page lists; it is `supported` otherwise. A use in scope is `supported`, including one whose observable behaviour goes through a `core` or `alloc` model (floating point, containers, `Rc`, iterator adapters) or through the model of an opaque item (`extern` functions). For a row with scope `partial`, a use outside its scope is `unsupported`. F\* accepts only code it proves free of panics: a test whose example can panic by design, such as an overflow or a failing `unwrap`, is `unsupported` for F\*, and an operation that can panic only for inputs the test never passes gets a precondition instead, or operands that cannot overflow where no precondition can be stated, as in a closure or a function used as a value. One inside a loop needs a loop invariant, which would stop the Lean backend, so the test stays `planned` for F\* until the Lean backend supports `loop_invariant!`.
- **Reasons.** A stage below the tier gets a `@<backend>(reason)` that stands on its own: which tool stops and on what (the message of charon, aeneas, the hax engine, F\*, or ProVerif, shortened) and the section of the input-language reference that places the construct in the input language, or for a construct a backend excludes or a result its oracle cannot decide the section of the representation page of that backend, as in "aeneas rejects a `break` to an outer loop (`Breaks to outer loops are not supported yet`); the loops section of the input-language reference". The section is a pointer, never the whole reason, since the report lists the gap on its own. An `unexpectedly accepted` classification is resolved before the pull request lands, by fixing the tier or by a reason stating that the acceptance is under triage. No chapter lands with an unexplained gap.

### Procedure

1. `cargo run -p test-driver -- tests fls triage <chapter>` prints the paragraphs of the chapter that are neither claimed nor excluded nor informational, grouped by section, each with its rubric and its text from the FLS sources at the vendored revision (fetched on the first run). Work through the sections in order and decide per paragraph between a test claim and a category. `--all` prints the claimed and excluded paragraphs too, marked, for the review of an existing chapter.
2. Write the tests under `tests/fls/src/<chapter>/<section>/`; `cargo test --manifest-path tests/fls/Cargo.toml` and `RUSTFLAGS="" cargo test --manifest-path tests/fls/Cargo.toml` run the guards in Rust.
3. Add the tables to `tests/fls-excluded.toml`, remove the chapter from `pending-chapters` (closing pull request only), and run `fls coverage` until it reports no violation.
4. Run every backend on the chapter, `test-driver tests --suite fls -b <backend> --update-results -m <chapter>/` with `lean`, `fstar`, and `proverif`, and review the stages: every stage below the tier gets a reason, an unexpected acceptance is resolved as above.
5. Revert `tests/Cargo.lock`, which every driver run rewrites. The pull request description lists the tests per section and the exclusion counts per category.

## Running the suite

From the repository root, with `cargo-hax` and the backend toolchain on `PATH`, where `<backend>` is `lean`, `fstar`, or `proverif`:

```
cargo run -p test-driver -- tests --suite fls -b <backend>
```

The observed stage of every test is compared with its `@<backend>(stage)` line; any difference fails the run, prints the diff of the header lines, and writes it as a patch to `.hax-tests-cache/fls-stages/<backend>.patch`. `--matching <path>` restricts the run to the test at that path, such as `<chapter>/<section>/<name>`, or to the tests under it, such as `<chapter>/`; it may be given several times, and a test runs when it matches any of the values. A value that matches no test fails the run. `--no-verify` stops after extraction and skips the comparison.

The `cargo-hax` on `PATH` must be built from this checkout. The driver rejects a release of another version, but it accepts any build from a git checkout, since the commit such a build reports can be older than the build.

The Lean backend also needs `rustup` on `PATH`, since charon installs its Rust toolchain through it. Before the tests, the driver extracts a trivial crate and fails the run if that crate does not reach `extracted`, so a tool chain that cannot run, such as charon without `rustup`, is not recorded as a rejection of every test.

The F\* backend needs the hax frontend and engine, which a standalone `cargo-hax` lacks (see "For all backends" in the repository README), `fstar.exe` with the z3 4.13.3 it asks for, and `make`. Its stages:

- `rejected`: the hax frontend or engine reports an error on the test.
- `extracted`: `cargo hax into fstar` succeeds.
- `lax-checked`: F\* checks the extraction with its SMT queries admitted. F\*'s own `--lax` would be weaker, and cannot load the standard library F\* ships.
- `typechecked`: F\* verifies the extraction with its SMT queries, which proves that the test is free of panics. An operation that can panic, such as an addition that can overflow, needs a precondition (`#[hax_lib::requires]`) or a loop invariant that rules the panic out.
- `checked`: F\* verifies a guard module with one `assert_norm` per guard function. A guard that panics fails, since its call does not reduce to `true`.

The driver copies every extraction into one workspace under `.hax-tests-cache/fls/fstar-workspace` and lets `make` order the modules by the dependencies `fstar.exe --dep full` computes. The F\* library of hax is checked with its SMT queries admitted, since the suite does not check the proofs of the library; a failure there fails the run. The checked modules stay cached across runs.

The ProVerif backend needs the hax frontend and engine as well, and `proverif` on `PATH`. Its stages:

- `rejected`: the hax frontend or engine reports an error on the test.
- `extracted`: `cargo hax into proverif` succeeds.
- `parsed`: `proverif -parse-only` accepts the extraction with the libraries of `hax-lib/proof-libs/proverif`.
- `checked`: ProVerif proves that no guard process reaches its failure event, within two minutes.

The extraction declares every symbol it does not define in `missingdecl.pvl`, so parsing accepts the extraction of a construct without a model; only `checked` counts as an acceptance, and an unsupported test is unexpectedly accepted only there. The model leaves most arithmetic uninterpreted, so a supported test that reaches `parsed` but whose guard ProVerif does not prove is classified `unconfirmed` rather than `planned`; it still needs a reason.

## Coverage and identifier lists

`fls coverage` reads the test headers, the identifier lists, and the exclusion file, and fails on any violation, including a test without a reason whose stage is not classified as supported; it runs no backend and needs neither `cargo-hax` nor a toolchain:

```
cargo run -p test-driver -- tests fls coverage
```

`fls refresh` regenerates `tests/fls-ids.txt` from the FLS sources at a revision of `rust-lang/fls`; `--check` writes nothing; it prints the rows added and removed against the committed file and exits with code 3 when the regenerated file would differ apart from its revision, including a change of chapter or section order or of a chapter title:

```
cargo run -p test-driver -- tests fls refresh --rev <release>
cargo run -p test-driver -- tests fls refresh --rev <release> --check
```

The revision is a release tag of `rust-lang/fls`, one per Rust version, which the list records as `fls-version` beside the commit it names; a commit hash or a branch works too and records no version. The suite tracks the newest release rather than `main`, so that the identifiers move in reviewed steps, except where a chapter was reworked after that release: there the list is vendored from the commit that reworked it and names no version, and the next release subsumes it.

After a refresh, run `fls coverage`: paragraphs the new revision added show up as uncovered, and claims or exclusions of removed paragraphs fail.

`tests/hax-ids.txt` is hand-written and lists the hax features a test may claim beside the FLS paragraphs: the attributes and the `hax-lib` API for contracts, controlling extraction, logic and propositions, and refinement and abstraction. Each feature is a paragraph of the `hax` chapter, so the coverage rules apply to it as to an FLS chapter: a test under `src/hax/<section>/` claims it, or `tests/fls-excluded.toml` excludes it. A new feature gets a row with an identifier of the form `hax_<name>` in the section it belongs to; `fls refresh` leaves the file alone.

## Continuous integration

`fls-tests.yml` runs on every pull request and in the merge queue:

- The `fls-tests: coverage` job runs `fls coverage`, runs `cargo test` on the `fls-tests` crate in hax mode and without it for the Rust side of the `equiv` functions, and runs the unit tests of the report renderer under `docs/hooks/fls_report`. It needs no backend toolchain.
- The `fls-tests: select` job decides per backend what the `fls-tests: backend (<backend>)` job runs, with `.utils/fls-changed-tests.sh <backend> <base>`: the tests whose file the pull request adds, modifies, or renames, passed as `--matching` values; everything when `cli/` (cargo-hax with the tool versions it pins, the driver and its templates), `hax-lib` outside `core-models` and the proof libraries of the other backends, `hax-types`, the macros, the root manifest, the lockfile, the cargo configuration, the toolchain, the flake, the workflow, or this selection script changed, and for F\* and ProVerif also the frontend or the engine, and for ProVerif also the patch the flake applies to it; nothing when no test file changed, in which case the job of the backend is skipped. A deleted test is caught by `fls coverage` without a backend.
- The `fls-tests: backend (<backend>)` jobs, one per backend with tests to run, build the driver with `cargo run` and install `cargo hax` with `nix profile install .`, so they use the `cargo hax` of the checkout. The F\* job installs the F\* the flake pins, and the ProVerif job the patched ProVerif of the nixpkgs the flake pins. Every run pays the setup of the backend dependencies, and an F\* run also the check of the F\* library of hax; there is no cache.

Every backend runs its whole suite weekly and on `workflow_dispatch`; the scheduled run skips the `fls-tests: coverage` job, whose inputs the merge queue already checked. A failing weekly run of a backend keeps the issue labeled `fls-weekly-<backend>` current and the next passing run closes it.

When a backend job fails because the observed stages differ from the `@<backend>(stage)` lines, the job summary shows the patch that updates those lines and the artifact `fls-stages-<backend>` holds it: download it, apply it with `git apply`, and commit. A change of the tool versions needs a full run, which the selection triggers on its own, since they are pinned under `cli/` and in the flake.

`fls-drift.yml` runs `fls refresh --check` against the newest release tag of `rust-lang/fls` every month and keeps the issue labeled `fls-drift` open while the vendored identifier list differs; it never writes to the repository. It compares only when the vendored revision is an ancestor of that tag, so a list vendored from a later commit reports no drift until the next release.

## Updating the stages

- `--update-results` rewrites the `@<backend>(stage)` line of every test that ran and whose observed stage differs: it replaces the line, removes it for the top stage, or inserts it after the `@<backend>(tier)` line. Run it without `--matching` when the tool versions changed, so that every test is observed with the current tools; the run prints the versions it observed with.
- A tier change needs no run of the test, since the classification is derived from the tier and the stage in the header.
