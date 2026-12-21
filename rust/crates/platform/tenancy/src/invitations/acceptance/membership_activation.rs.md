# Ownership

This file owns membership activation for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:667](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L667).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. TENANCY-DESIGN.md line 667 specifies src/invitations/acceptance/membership_activation.rs.

Required behavior: Commit one valid membership and consume the correct invitation, with separate eligible owner proof before reporting actual activation.

Planned module; absent at the pin. TENANCY-DESIGN.md line 667 specifies src/invitations/acceptance/membership_activation.rs.

Required behavior: Bind durable membership reservation/activation and invite consumption under qualified transaction or explicitly staged coordination.

**File-specific invariant:** Accepting an invitation may reference a proposed membership activation only with current owner evidence; acceptance label cannot itself create member or active entitlement.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
membership activation for Tenancy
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

IN75-01 (NotRun): An authorized sender invites an existing Vimbai user using the in-app channel. Expected: The intended signed-in recipient receives one private inbox copy. Accepting requires current owner evidence; sending itself doesn't grant access.


---



### Revision 73: Membership Activation For Tenancy

**Planned; NotRun.** `src/invitations/acceptance/membership_activation.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 667.

Bind durable membership reservation/activation and invite consumption under qualified transaction or explicitly staged coordination.

Acceptance: BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.


### Revision 75: Membership Activation For Tenancy

**Planned; NotRun.** `src/invitations/acceptance/membership_activation.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 667.

Commit one valid membership and consume the correct invitation, with separate eligible owner proof before reporting actual activation.

Acceptance: IN75-01 (NotRun): An authorized sender invites an existing Vimbai user using the in-app channel. Expected: The intended signed-in recipient receives one private inbox copy. Accepting requires current owner evidence; sending itself doesn't grant access.

**File-specific proposed acceptance (NotRun):** A synthetic invitation acceptance report links proposed membership M1 but no independent activation receipt. Membership stays pending, no new access.

Original acceptance trace: `BK73-02`. This is design qualification only; execution and owner acceptance remain NotRun.
