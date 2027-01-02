## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`ContractRevision` and `terms_on`: a revision governs from a day and was recorded on a day. The terms of a day as known on another are the latest revision recorded by then that governs from that day or before (D145-D).

| Rule | Where it is tested |
| --- | --- |
| An amendment for a later period leaves earlier days and earlier readers as they were | `an_amendment_for_a_later_period_leaves_earlier_days_and_earlier_readers_as_they_were` in `amendments/amendment_validation.rs` |

<!-- Contracts contract revision contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the contract revision contract in Common Contracts `historical`. Planned Rust target: `src/historical/contract_revision.rs`. See pinned Common Contracts design at source line 1209. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Keep immutable edition and exact parents/effective date. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Pinned append-only contract evidence
   ↓
Contracts contract revision contract
   ↓
Historical contract reconstruction
~~~

# Scalability

No semantic limit is imposed on valid historical records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by effective time, recorded edition and stable supersession or dispute ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage scoped dated changes without mutating historical reference or automatically carrying out remedies.

# Errors

Use typed StaleRevision / PrecedenceConflict / Disputed / ScopeMismatch outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `contract_ref`, `effective_cutoff`, `recorded_cutoff`, `revision`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Amendments, restrictions and disputes (NotRun).** An authorized later amendment changes scope for a future period. Historical readers still see original terms at their recorded cutoff. One disputed obligation does not suspend unrelated obligations, and an approved limited termination preserves evidenced surviving terms. Apply only independently verified owner disposition, no automatic remedy, refund or accounting adjustment. Verify the contract revision result tracks its own scoped evidence; an unavailable owner result stays unresolved.
