# Ownership

This file owns membership registry for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 574; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 574 specifies src/membership/membership_registry.rs.

Required behavior: Enforce qualified active relationship uniqueness and minimum owner invariant in authoritative store.

Reconciliation rule: Historical membership index records exact supplied membership identities and observation revision, not new grants.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
membership registry for Tenancy
   ↓
authorised Book service, Access Control or Security policy consumer
```

# Scalability

No semantic limit is imposed on qualified Books, memberships or retained history. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, generation cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, Book/organisation identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical named case `BK73-11` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1608.

File-specific proposed acceptance (NotRun): Two history rows share display label and distinct membership IDs; preserve both without changing membership state.

BK73-11 (NotRun): Two operators concurrently remove the last two valid institutional owners. Expected: At least one valid authorised owner remains; denied operation cannot undermine history or report success.


---



### Revision 73: Membership Registry For Tenancy

**Planned; NotRun.** `src/membership/membership_registry.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 574.

Enforce qualified active relationship uniqueness and minimum owner invariant in authoritative store.

Acceptance: BK73-11 (NotRun): Two operators concurrently remove the last two valid institutional owners. Expected: At least one valid authorised owner remains; denied operation cannot undermine history or report success.
