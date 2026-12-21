# Ownership

This file owns matching requirements for npo.

Exact planned placement: [pinned master](../../../NPO-DESIGN.md) at source line 906; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own custody, payment initiation, independent assurance, accounting recognition or ledger posting.

# Invariants

Planned module, absent at the pin. NPO-DESIGN.md line 906 specifies src/grants/agreements/matching_requirements.rs.

Required behavior: Preserve eligible proportion and funding source independence; unreceived promises do not qualify.

Reconciliation rule: The grant record stores externally supplied matching-requirement document edition separately from any qualified receipt or accepted grant outcome.

# Integration

```text
authorized grant, gift, terms or fund evidence
   ↓
matching requirements for npo
   ↓
authorized restricted-fund, grants or Accounting consumer
```

# Scalability

No semantic limit is imposed on authorized historical records or native-currency evidence. Use stable pagination and configurable budgets.

# Determinism

Freeze exact scope, record versions, date basis, currency, policy and witness identities. Replay at the original cut.

# Resource safety

Use Safe Rust. Bound work and allocations by execution budgets, maintain checkpoints and release transient resources on cancellation.

# Errors

Distinguish invalid, missing, unauthorized, conflicting, unsupported, stale and unknown outcomes. Never claim an unobserved financial effect.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

Historical case `FS78-03` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1710; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): A toy community library project grant descriptor references requirement M2, no assigned contribution receipts; read M2 and contribution fulfillment unknown.

FS78-03 (NotRun): Approve an award of USD 500 and request USD 200 with no confirmed funding. Expected: Approved/requested are visible; received stays zero; no external payment is initiated.


---



### Revision 78: matching requirements for npo

**Planned; NotRun.** See [NPO-DESIGN.md](../../../NPO-DESIGN.md), pinned blob `c77281e3fe1d3cf4c244477b586d5e510f3fef6e`, line 906.

Preserve eligible proportion and funding source independence; unreceived promises do not qualify.

Acceptance: FS78-03 (NotRun): Approve an award of USD 500 and request USD 200 with no confirmed funding. Expected: Approved/requested are visible; received stays zero; no external payment is initiated.
