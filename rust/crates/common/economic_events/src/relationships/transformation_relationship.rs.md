## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `relationships/fulfilment_relationship.rs`; the rest waits for a user that needs it.

<!-- Economic_Events transformation relationship contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the transformation relationship contract in Economic Events `relationships`. Planned Rust target: `src/relationships/transformation_relationship.rs`. See pinned Economic Events design at source line 820. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Keep accepted input/output references and owner-proven scope; no process procedure. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Authorized scoped event links
   ↓
Economic_Events transformation relationship contract
   ↓
Event relationship graph
~~~

# Scalability

No semantic limit is imposed on valid relationships records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by causal edges, original scoped ID and effective/recorded cutoffs. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage local qualification without holding locks through external owner checks; use original operation identity after uncertainty.

# Errors

Use typed EpochConflict / DuplicateIntent / DependencyMissing / OutcomeUnknown outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `from_ref`, `to_ref`, `kind`, `edition`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Partial fulfillment, concurrency and historical correction (NotRun).** Version an original commitment of ten units, independently confirm six, then accept a correction to five under later recorded time. Old cutoff still reconstructs six versus four remaining; corrected cutoff five versus five. Replaying original operation does not double count. Incompatible cause or scope fails. Transport acknowledgements do not confer fulfillment or registry visibility. Verify the transformation relationship result tracks its own scoped evidence; an unavailable owner result stays unresolved.
