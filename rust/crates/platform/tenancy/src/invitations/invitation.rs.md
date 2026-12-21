# Ownership

This file owns invitation for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 648; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. TENANCY-DESIGN.md line 648 specifies src/invitations/invitation.rs.

Required behavior: Treat create, release to channel, recipient acceptance and membership activation as distinct effects. In-app launch is recipient-bound.

Planned module; absent at the pin. TENANCY-DESIGN.md line 648 specifies src/invitations/invitation.rs.

Required behavior: Bind issuer, recipient, scope, action and expiry distinctly. Invitation status isn't a member grant.

Reconciliation rule: The administrative invitation record distinguishes issue, notification observation, acceptance and independent membership outcome.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
invitation for Tenancy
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

File-specific proposed acceptance (NotRun): Fixture I1 issued, notice seen and acceptance unknown; presentation shows distinct phases with no active membership claim.

BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.

IN75-01 (NotRun): An authorized sender invites an existing Vimbai user using the in-app channel. Expected: The intended signed-in recipient receives one private inbox copy. Accepting requires current owner evidence; sending itself doesn't grant access.


---



### Revision 73: Invitation For Tenancy

**Planned; NotRun.** `src/invitations/invitation.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 648.

Bind issuer, recipient, scope, action and expiry distinctly. Invitation status isn't a member grant.

Acceptance: BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.


### Revision 75: Invitation For Tenancy

**Planned; NotRun.** `src/invitations/invitation.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 648.

Treat create, release to channel, recipient acceptance and membership activation as distinct effects. In-app launch is recipient-bound.

Acceptance: IN75-01 (NotRun): An authorized sender invites an existing Vimbai user using the in-app channel. Expected: The intended signed-in recipient receives one private inbox copy. Accepting requires current owner evidence; sending itself doesn't grant access.
