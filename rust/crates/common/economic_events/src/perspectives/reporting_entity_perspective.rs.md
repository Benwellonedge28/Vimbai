## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Economic_Events reporting entity perspective contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the reporting entity perspective contract in Economic Events `perspectives`. Planned Rust target: `src/perspectives/reporting_entity_perspective.rs`. See pinned Economic Events design at source line 841. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use authorized entity/cutoff, not legal/entity identity inferred from view. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Scoped participant, resource and reporting evidence
   ↓
Economic_Events reporting entity perspective contract
   ↓
Economic viewpoint projections
~~~

# Scalability

No semantic limit is imposed on valid perspectives records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified source edition, evidence identity and permitted purpose. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Retain scoped opaque references and approved projections. Do not expose private values via diagnostics or lookup errors.

# Errors

Use typed DisclosureDenied / EvidenceUnavailable / IntegrityMismatch / OwnerMismatch outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `perspective`, `scope`, `edition`, `fact_ref`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Integrity, privacy and authority (NotRun).** Prepare independently intact evidence for another Book with same amounts and original-looking ID. Qualified validation refuses scope despite matching bytes/metadata. A restricted beneficiary reference remains opaque in authorized minimum-data projection and absent where not authorized. Correcting a source preserves original independently authorized evidence and disclosure cutoffs. Verify the reporting entity perspective result tracks its own scoped evidence; an unavailable owner result stays unresolved.
