## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Economic_Events provenance validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the provenance validation contract in Economic Events `provenance`. Planned Rust target: `src/provenance/provenance_validation.rs`. See pinned Economic Events design at source line 905. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Refuse contradictory scope, missing predecessor or unqualified owner. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Versioned producer facts and transformation records
   ↓
Economic_Events provenance validation contract
   ↓
Event provenance view
~~~

# Scalability

No semantic limit is imposed on valid provenance records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified source edition, evidence identity and permitted purpose. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Retain scoped opaque references and approved projections. Do not expose private values via diagnostics or lookup errors.

# Errors

Use typed DisclosureDenied / EvidenceUnavailable / IntegrityMismatch / OwnerMismatch outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `source_ref`, `owner_ref`, `edition`, `transform`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Integrity, privacy and authority (NotRun).** Prepare independently intact evidence for another Book with same amounts and original-looking ID. Qualified validation refuses scope despite matching bytes/metadata. A restricted beneficiary reference remains opaque in authorized minimum-data projection and absent where not authorized. Correcting a source preserves original independently authorized evidence and disclosure cutoffs. Verify the provenance validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
