# Ownership

This file owns active membership for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:602](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L602).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. TENANCY-DESIGN.md line 602 specifies src/membership/queries/active_membership.rs.

Required behavior: Only eligible activated membership can satisfy scope. Pending invitation, read receipt or notification acceptance cannot.

Planned module; absent at the pin. TENANCY-DESIGN.md line 602 specifies src/membership/queries/active_membership.rs.

Required behavior: Confirm scope, active state and validity at current cut, not membership row presence.

**File-specific invariant:** Active query must distinguish currently eligible membership from historical or legacy active label; revocation or expiry prevents protected route.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
active membership for Tenancy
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

IN75-10 (NotRun): A notice is read while the related alert occurrence persists or its invite is still unaccepted. Expected: Read, alert acknowledgement, alert closure and membership activation remain independent evidence.


---



### Revision 73: Active Membership For Tenancy

**Planned; NotRun.** `src/membership/queries/active_membership.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 602.

Confirm scope, active state and validity at current cut, not membership row presence.

Acceptance: BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.


### Revision 75: Active Membership For Tenancy

**Planned; NotRun.** `src/membership/queries/active_membership.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 602.

Only eligible activated membership can satisfy scope. Pending invitation, read receipt or notification acceptance cannot.

Acceptance: IN75-10 (NotRun): A notice is read while the related alert occurrence persists or its invite is still unaccepted. Expected: Read, alert acknowledgement, alert closure and membership activation remain independent evidence.

**File-specific proposed acceptance (NotRun):** A toy read-side query sees direct Book row active but owner org membership revoked. Active protected-membership result refused/absent; no source disclosure.

Original acceptance trace: `BK73-12`. This is design qualification only; execution and owner acceptance remain NotRun.
