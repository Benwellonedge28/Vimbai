# registry/lookup.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Finds a unit by identity, sign or name, in that order. A sign goes before a sign with a prefix.

| Rule | Where it is tested |
| --- | --- |
| By identity, sign and name | `a_unit_is_found_by_identity_sign_and_name` |
| Capitals change the unit | `capitals_change_the_unit` |
| What can mean two things is not chosen | `what_can_mean_two_things_is_not_chosen` |
| No sign with a prefix can be read as two units | `no_sign_with_a_prefix_can_be_read_as_two_units` |
| An edition that is not there is refused | `an_edition_that_is_not_there_is_refused` |

<!-- Units lookup contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **lookup** for `units/registry`. Planned target `src/registry/lookup.rs` appears in the pinned design at source line 788; no existing source is replaced.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Stage complete validated immutable snapshots. Scope overlays and preserve old editions; qualified conflicts block activation without replacing the active snapshot. Keep lookup candidates stable under input permutation; absence and equally qualified candidates must be distinguishable.

# Integration

~~~text
governed measurement reference data
   ↓
Units lookup contract
   ↓
offline readers and compatibility gates
~~~

# Scalability

No semantic limit is imposed on valid lookup inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned snapshot and stable identity. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: validate bounded candidate input and retain the previous snapshot after failure. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ActivationBlocked`, `VersionUnavailable`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `datasetId`, `snapshotId`, `schemaVersion`, `sourceEvidence`, `activationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Snapshot activation (NotRun).** An offline reader pinned to S1 retains S1 while S2 stages. A missing referenced unit blocks S2. After activation of a corrected S2, S1 replay preserves exact results. Verify the lookup result tracks its own scoped evidence; an unavailable owner result stays unresolved.
