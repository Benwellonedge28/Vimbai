# Ownership

This file owns invitation scope for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 651; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. TENANCY-DESIGN.md line 651 specifies src/invitations/invitation_scope.rs.

Required behavior: Bind intended Book/org, invitee and proposed role grant separately from actual activated membership.

Planned module; absent at the pin. TENANCY-DESIGN.md line 651 specifies src/invitations/invitation_scope.rs.

Required behavior: Verify principal, organization, Book and exact eligible permission context before revealing details.

Reconciliation rule: The proposed invitation scope is inert versioned data, not evidence of a current membership.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
invitation scope for Tenancy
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

File-specific proposed acceptance (NotRun): Invitation descriptor I2 references B2 and proposed role label R1 without membership evidence; no membership is represented as active.

BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.

IN75-08 (NotRun): User forwards an invitation or leaves it opened on a different signed-in account. Expected: Protected artifacts remain inaccessible. Only recipient-bound valid owner flow can accept; opening a link proves nothing.


---



### Revision 73: Invitation Scope For Tenancy

**Planned; NotRun.** `src/invitations/invitation_scope.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 651.

Verify principal, organization, Book and exact eligible permission context before revealing details.

Acceptance: BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.


### Revision 75: Invitation Scope For Tenancy

**Planned; NotRun.** `src/invitations/invitation_scope.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 651.

Bind intended Book/org, invitee and proposed role grant separately from actual activated membership.

Acceptance: IN75-08 (NotRun): User forwards an invitation or leaves it opened on a different signed-in account. Expected: Protected artifacts remain inaccessible. Only recipient-bound valid owner flow can accept; opening a link proves nothing.
