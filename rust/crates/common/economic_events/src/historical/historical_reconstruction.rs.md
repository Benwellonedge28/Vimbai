## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`as_known`: the events written down by a day, without those a correction written down by then replaced. A later correction leaves an earlier reading as it was (D141-C).

| Rule | Where it is tested |
| --- | --- |
| A correction recorded later never changes the earlier reading | `a_correction_recorded_later_changes_the_later_reading_and_never_the_earlier_one_and_a_replay_counts_once` in `tests.rs` |

<!-- Economic_Events historical reconstruction contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical reconstruction contract in Economic Events `historical`. Planned Rust target: `src/historical/historical_reconstruction.rs`. See pinned Economic Events design at source line 967. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Replay deterministic causal order and preserve unresolved dependencies. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Pinned definitions and recorded event history
   ↓
Economic_Events historical reconstruction contract
   ↓
As-of reconstruction
~~~

# Scalability

No semantic limit is imposed on valid historical records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by causal edges, original scoped ID and effective/recorded cutoffs. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage local qualification without holding locks through external owner checks; use original operation identity after uncertainty.

# Errors

Use typed EpochConflict / DuplicateIntent / DependencyMissing / OutcomeUnknown outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_ref`, `effective_cutoff`, `recorded_cutoff`, `schema_rev`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Partial fulfillment, concurrency and historical correction (NotRun).** Version an original commitment of ten units, independently confirm six, then accept a correction to five under later recorded time. Old cutoff still reconstructs six versus four remaining; corrected cutoff five versus five. Replaying original operation does not double count. Incompatible cause or scope fails. Transport acknowledgements do not confer fulfillment or registry visibility. Verify the historical reconstruction result tracks its own scoped evidence; an unavailable owner result stays unresolved.
