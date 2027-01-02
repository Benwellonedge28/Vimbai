## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`admit`: new, a repeat of the same identity and content, which adds nothing, or a conflict of the same identity and other content, in which both are kept (D141-C).

| Rule | Where it is tested |
| --- | --- |
| A replay counts once and a rival conflicts | `a_correction_recorded_later_changes_the_later_reading_and_never_the_earlier_one_and_a_replay_counts_once` in `tests.rs` |

<!-- Economic_Events duplicate resolution contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the duplicate resolution contract in Economic Events `corrections`. Planned Rust target: `src/corrections/duplicate_resolution.rs`. See pinned Economic Events design at source line 876. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use scoped source IDs and corroboration, never same amount alone. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Authorized correction and durable source facts
   ↓
Economic_Events duplicate resolution contract
   ↓
Immutable revision lineage
~~~

# Scalability

No semantic limit is imposed on valid corrections records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by causal edges, original scoped ID and effective/recorded cutoffs. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage local qualification without holding locks through external owner checks; use original operation identity after uncertainty.

# Errors

Use typed EpochConflict / DuplicateIntent / DependencyMissing / OutcomeUnknown outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `original_ref`, `operation_id`, `new_revision`, `reason`, `qualified_fields`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Partial fulfillment, concurrency and historical correction (NotRun).** Version an original commitment of ten units, independently confirm six, then accept a correction to five under later recorded time. Old cutoff still reconstructs six versus four remaining; corrected cutoff five versus five. Replaying original operation does not double count. Incompatible cause or scope fails. Transport acknowledgements do not confer fulfillment or registry visibility. Verify the duplicate resolution result tracks its own scoped evidence; an unavailable owner result stays unresolved.
