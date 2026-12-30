## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Economic_Events valuation observed; planned design only, no implementation claimed. -->

# Ownership

This file owns the valuation observed contract in Economic Events `events/measurement_changes`. Planned Rust target: `src/events/measurement_changes/valuation_observed.rs`. See pinned Economic Events design at source line 660. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Treat qualified quote/value as observation, not recognized balance. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Qualified Calculation and Accounting evidence
   ↓
Economic_Events valuation observed
   ↓
Measurement observation descriptors
~~~

# Scalability

No semantic limit is imposed on valid events/measurement changes records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `measure_ref`, `basis`, `cutoff`, `source_rev`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Separately verified observations across domains (NotRun).** Within one authorized Book, observe 12 ordered, 10 dispatched, nine accepted and one awaiting disposition. Amount proposed at USD2.50 per accepted unit is USD22.50 under approved terms, not evidence of issued payable, verified payment or journal. Source and destination facts are distinct. Administrative environmental/biological/production records use opaque eligible owner references only; no methods or operational controls. Separately verify this valuation observed read model reports unavailable rather than making an unqualified owner result appear complete.
