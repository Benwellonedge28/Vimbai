## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Contracts confirmed breach reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the confirmed breach reference contract in Common Contracts `breach`. Planned Rust target: `src/breach/confirmed_breach_reference.rs`. See pinned Common Contracts design at source line 1122. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Reference verified determination only; no automatic enforcement. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Independent performance/qualified determination evidence
   ↓
Contracts confirmed breach reference contract
   ↓
Contract breach facts
~~~

# Scalability

No semantic limit is imposed on valid breach records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by effective time, recorded edition and stable supersession or dispute ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage scoped dated changes without mutating historical reference or automatically carrying out remedies.

# Errors

Use typed StaleRevision / PrecedenceConflict / Disputed / ScopeMismatch outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `breach_ref`, `obligation_ref`, `scope`, `condition`, `evidence`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Amendments, restrictions and disputes (NotRun).** An authorized later amendment changes scope for a future period. Historical readers still see original terms at their recorded cutoff. One disputed obligation does not suspend unrelated obligations, and an approved limited termination preserves evidenced surviving terms. Apply only independently verified owner disposition, no automatic remedy, refund or accounting adjustment. Verify the confirmed breach reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
