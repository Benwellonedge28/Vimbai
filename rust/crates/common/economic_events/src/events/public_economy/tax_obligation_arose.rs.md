## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Economic_Events tax obligation arose; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax obligation arose contract in Economic Events `events/public_economy`. Planned Rust target: `src/events/public_economy/tax_obligation_arose.rs`. See pinned Economic Events design at source line 701. This is not an implemented target at the pin.

# Does not own

This file does not own Accounting recognition, Ledger Core integrity, Ledger Services confirmation, platform Events transport, legal title, custody or movement of money, or operational procedures. Underlying sources remain governed by their respective owners; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Use qualified Taxation/authority reference, no calculation or legal assessment. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct.

# Integration

~~~text
Approved Public Finance and other qualified sources
   ↓
Economic_Events tax obligation arose
   ↓
Public economic descriptors
~~~

# Scalability

No semantic limit is imposed on valid events/public economy records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `authority_ref`, `amount_unit`, `receipt`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Separately verified observations across domains (NotRun).** Within one authorized Book, observe 12 ordered, 10 dispatched, nine accepted and one awaiting disposition. Amount proposed at USD2.50 per accepted unit is USD22.50 under approved terms, not evidence of issued payable, verified payment or journal. Source and destination facts are distinct. Administrative environmental/biological/production records use opaque eligible owner references only; no methods or operational controls. Separately verify this tax obligation arose read model reports unavailable rather than making an unqualified owner result appear complete.
