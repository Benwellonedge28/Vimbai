# Ownership

This file owns acceptance validation for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:666](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L666).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. TENANCY-DESIGN.md line 666 specifies src/invitations/acceptance/acceptance_validation.rs.

Required behavior: Revalidate expiry, revocation, role/scope version and invitee-specific key readiness where required.

Planned module; absent at the pin. TENANCY-DESIGN.md line 666 specifies src/invitations/acceptance/acceptance_validation.rs.

Required behavior: Check current version, expiry and once-only state; aged invitations never auto reactivate.

**File-specific invariant:** Invitation acceptance is distinct from delivery, recipient opening and membership outcome; current exact invitation revision and intended recipient identity are required.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
acceptance validation for Tenancy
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

IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.


---



### Revision 73: Acceptance Validation For Tenancy

**Planned; NotRun.** `src/invitations/acceptance/acceptance_validation.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 666.

Check current version, expiry and once-only state; aged invitations never auto reactivate.

Acceptance: BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.


### Revision 75: Acceptance Validation For Tenancy

**Planned; NotRun.** `src/invitations/acceptance/acceptance_validation.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 666.

Revalidate expiry, revocation, role/scope version and invitee-specific key readiness where required.

Acceptance: IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.

**File-specific proposed acceptance (NotRun):** Toy invitation I1 has delivered marker but bound recipient mismatch. Expected acceptance refused/unqualified, membership absent, no notification or grant.

Original acceptance trace: `BK73-02`. This is design qualification only; execution and owner acceptance remain NotRun.
