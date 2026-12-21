# Ownership

This file owns last owner protection for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:710](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L710).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 710 specifies src/ownership/protection/last_owner_protection.rs.

Required behavior: Enforce nonzero eligible owners on authoritative transaction; surface concurrent conflicting demotion.

**File-specific invariant:** Last-owner protection requires at least one qualified active owner for institutional organization; membership or duplicate historical row is not a valid substitute.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
last owner protection for Tenancy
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

BK73-11 (NotRun): Two operators concurrently remove the last two valid institutional owners. Expected: At least one valid authorised owner remains; denied operation cannot undermine history or report success.


---



### Revision 73: Last Owner Protection For Tenancy

**Planned; NotRun.** `src/ownership/protection/last_owner_protection.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 710.

Enforce nonzero eligible owners on authoritative transaction; surface concurrent conflicting demotion.

Acceptance: BK73-11 (NotRun): Two operators concurrently remove the last two valid institutional owners. Expected: At least one valid authorised owner remains; denied operation cannot undermine history or report success.

**File-specific proposed acceptance (NotRun):** Toy organization has one current owner A and former owner B plus duplicate A row. Proposed removal of A refused; owner relation and historical evidence unchanged.

Original acceptance trace: `BK73-11`. This is design qualification only; execution and owner acceptance remain NotRun.
