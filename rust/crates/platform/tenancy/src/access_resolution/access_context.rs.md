# Ownership

This file owns access context for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:891](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L891).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 891 specifies src/access_resolution/access_context.rs.

Required behavior: Carry owner evidence and access mode independently of launch profile and entitlement; no assumed role.

**File-specific invariant:** Resolve requested access mode from explicit Book/organization scope and current owner evidence; an entitlement, profile or stored membership does not confer operation authority.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
access context for Tenancy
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

BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.


---



### Revision 73: Access Context For Tenancy

**Planned; NotRun.** `src/access_resolution/access_context.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 891.

Carry owner evidence and access mode independently of launch profile and entitlement; no assumed role.

Acceptance: BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.

**File-specific proposed acceptance (NotRun):** Two toy access contexts share Book label but one is revoked organization membership with direct Book row. Keep ordinary compatibility route separately labelled and protected request refused; no new membership or data access.

Original acceptance trace: `BK73-12`. This is design qualification only; execution and owner acceptance remain NotRun.
