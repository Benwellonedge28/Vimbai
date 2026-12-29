## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`validate_lineage`: every revision is of one contract, numbered 1, 2, 3 without a gap. Two different revisions with one number are a conflict reported as such; neither is chosen.

| Rule | Where it is tested |
| --- | --- |
| Two revisions with one number conflict | `two_owners_with_one_contract_number_are_two_contracts_and_two_revisions_with_one_number_conflict` in `amendments/amendment_validation.rs` |

<!-- Contracts amendment validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the amendment validation contract in Common Contracts `amendments`. Planned Rust target: `src/amendments/amendment_validation.rs`. See pinned Common Contracts design at source line 1075. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Require applicable approved version and input policy. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Authorized proposed and effective revisions
   ↓
Contracts amendment validation contract
   ↓
Clause and contract revision views
~~~

# Scalability

No semantic limit is imposed on valid amendments records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by effective time, recorded edition and stable supersession or dispute ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage scoped dated changes without mutating historical reference or automatically carrying out remedies.

# Errors

Use typed StaleRevision / PrecedenceConflict / Disputed / ScopeMismatch outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `amendment_ref`, `old_rev`, `new_rev`, `scope`, `effective_at`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Amendments, restrictions and disputes (NotRun).** An authorized later amendment changes scope for a future period. Historical readers still see original terms at their recorded cutoff. One disputed obligation does not suspend unrelated obligations, and an approved limited termination preserves evidenced surviving terms. Apply only independently verified owner disposition, no automatic remedy, refund or accounting adjustment. Verify the amendment validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
