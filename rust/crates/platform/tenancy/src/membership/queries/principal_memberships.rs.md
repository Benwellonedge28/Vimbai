# Ownership

This file owns principal memberships for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:604](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L604).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 604 specifies src/membership/queries/principal_memberships.rs.

Required behavior: Filter locked/out-of-scope records before projection; Invitations are not membership evidence.

**File-specific invariant:** Principal membership summary binds opaque principal ID and requested tenant scope, not display name or invitation opening. Pending membership does not become active.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
principal memberships for Tenancy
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



### Revision 73: Principal Memberships For Tenancy

**Planned; NotRun.** `src/membership/queries/principal_memberships.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 604.

Filter locked/out-of-scope records before projection; Invitations are not membership evidence.

Acceptance: BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.

**File-specific proposed acceptance (NotRun):** Two fictional principals share display label and one has pending member record. Query descriptor for A cannot include B; pending remains separate from active, no access.

Original acceptance trace: `BK73-02`. This is design qualification only; execution and owner acceptance remain NotRun.
