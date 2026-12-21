# Ownership

This file owns invitation reference for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 649; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. TENANCY-DESIGN.md line 649 specifies src/invitations/invitation_reference.rs.

Required behavior: Use opaque reference without transferable authorization. Authenticated lookup rechecks intended recipient, current scope and eligibility.

Planned module; absent at the pin. TENANCY-DESIGN.md line 649 specifies src/invitations/invitation_reference.rs.

Required behavior: Pin scope and immutable invitation identity without returning a reusable secret in display or telemetry.

Reconciliation rule: An opaque invitation identifier identifies the historical record but does not carry any authority semantics.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
invitation reference for Tenancy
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

Historical named case `BK73-02` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1599.

File-specific proposed acceptance (NotRun): Two supplied metadata rows share display label Invited but references I1 and I2; rows remain distinct and no grant result inferred.

BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.

IN75-08 (NotRun): User forwards an invitation or leaves it opened on a different signed-in account. Expected: Protected artifacts remain inaccessible. Only recipient-bound valid owner flow can accept; opening a link proves nothing.


---



### Revision 73: Invitation Reference For Tenancy

**Planned; NotRun.** `src/invitations/invitation_reference.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 649.

Pin scope and immutable invitation identity without returning a reusable secret in display or telemetry.

Acceptance: BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.


### Revision 75: Invitation Reference For Tenancy

**Planned; NotRun.** `src/invitations/invitation_reference.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 649.

Use opaque reference without transferable authorization. Authenticated lookup rechecks intended recipient, current scope and eligibility.

Acceptance: IN75-08 (NotRun): User forwards an invitation or leaves it opened on a different signed-in account. Expected: Protected artifacts remain inaccessible. Only recipient-bound valid owner flow can accept; opening a link proves nothing.
