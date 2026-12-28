## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`dart_table` writes the app's table of languages from the register, and `expected_cases` writes amounts in every language as the engine writes them. The app's tests read that file and must write the same, so the app and the engine cannot drift apart.

| Rule | Where it is tested |
| --- | --- |
| The app holds the engine's languages and is tested against the engine's own writing | `the_app_holds_the_engines_languages_and_is_tested_against_the_engines_own_writing` in `tests/interoperability/flutter_conformance.rs` |

<!-- Internationalisation snapshot contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **snapshot** for `internationalisation/providers`. Planned target `src/providers/snapshot.rs` appears in the pinned design at source line 1842; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use a qualified immutable dataset version, validate before activation, preserve available old editions and report missing data instead of approximating historic output. Pin snapshot before lookup and replay; a missing version cannot silently resolve to the newest edition.

# Integration

~~~text
governed datasets and repeatable fixtures
   ↓
Internationalisation snapshot contract
   ↓
historical and offline presentation readers
~~~

# Scalability

No semantic limit is imposed on valid snapshot inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by immutable provider snapshot and ordered source references. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded datasets before activation; isolate readers without requiring live network. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `DatasetInvalid`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `sourceEdition`, `algorithmEdition`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Historical rendering (NotRun).** Concurrent readers retain their pinned editions during activation. A missing historical edition yields VersionUnavailable, and incomplete data never becomes ready. Verify the snapshot result tracks its own scoped evidence; an unavailable owner result stays unresolved.
