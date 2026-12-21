# Ownership

This file owns grant for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:593](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L593).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 593 specifies src/membership/operations/grant.rs.

Required behavior: Bind operation key and exact intended membership scope under eligible issuer; repeated invite cannot add duplicate.

**File-specific invariant:** Grant request and independently confirmed owner lifecycle result are separate; invite/role proposal cannot create membership without exact qualified recipient/scope.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
grant for Tenancy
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

BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.


---



### Revision 73: Grant For Tenancy

**Planned; NotRun.** `src/membership/operations/grant.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 593.

Bind operation key and exact intended membership scope under eligible issuer; repeated invite cannot add duplicate.

Acceptance: BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.

**File-specific proposed acceptance (NotRun):** An inert member-grant request references intended principal and no owner result. Keep pending, no active grant or protected access.

Original acceptance trace: `BK73-02`. This is design qualification only; execution and owner acceptance remain NotRun.
