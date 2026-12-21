# Ownership

This file owns ownership registry for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 691; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 691 specifies src/ownership/ownership_registry.rs.

Required behavior: Use canonical owner set and transactional invariant protecting last eligible owner.

Reconciliation rule: Ownership register projection preserves supplied observed owner relationship identity and historical revision; display does not confer authority.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
ownership registry for Tenancy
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

File-specific proposed acceptance (NotRun): Synthetic prior relation O1 and candidate O2; projection displays O1 observed and O2 proposed without changing ownership.

BK73-11 (NotRun): Two operators concurrently remove the last two valid institutional owners. Expected: At least one valid authorised owner remains; denied operation cannot undermine history or report success.


---



### Revision 73: Ownership Registry For Tenancy

**Planned; NotRun.** `src/ownership/ownership_registry.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 691.

Use canonical owner set and transactional invariant protecting last eligible owner.

Acceptance: BK73-11 (NotRun): Two operators concurrently remove the last two valid institutional owners. Expected: At least one valid authorised owner remains; denied operation cannot undermine history or report success.
