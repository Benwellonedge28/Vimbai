## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Contracts specific performance reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the specific performance reference contract in Common Contracts `remedies`. Planned Rust target: `src/remedies/specific_performance_reference.rs`. See pinned Common Contracts design at source line 1140. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Carry authoritative external determination rather than initiate enforcement. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Qualified contractual remedy terms
   ↓
Contracts specific performance reference contract
   ↓
Descriptive remedies references
~~~

# Scalability

No semantic limit is imposed on valid remedies records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by effective time, recorded edition and stable supersession or dispute ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage scoped dated changes without mutating historical reference or automatically carrying out remedies.

# Errors

Use typed StaleRevision / PrecedenceConflict / Disputed / ScopeMismatch outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `remedy_ref`, `scope`, `trigger`, `valid_interval`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Amendments, restrictions and disputes (NotRun).** An authorized later amendment changes scope for a future period. Historical readers still see original terms at their recorded cutoff. One disputed obligation does not suspend unrelated obligations, and an approved limited termination preserves evidenced surviving terms. Apply only independently verified owner disposition, no automatic remedy, refund or accounting adjustment. Verify the specific performance reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
