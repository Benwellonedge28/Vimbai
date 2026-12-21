# Ownership

This file owns invitation status for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 652; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. TENANCY-DESIGN.md line 652 specifies src/invitations/invitation_status.rs.

Required behavior: Opening, notification read, accepted and active membership are distinct states.

Planned module; absent at the pin. TENANCY-DESIGN.md line 652 specifies src/invitations/invitation_status.rs.

Required behavior: Distinguish created/delivered/accepted/revoked/expired without equating message receipt to activation.

Reconciliation rule: States are distinct qualified observations rather than an automatic ordered chain inferred from notification status.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
invitation status for Tenancy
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

File-specific proposed acceptance (NotRun): Invitation A read notice only, B explicitly accepted with membership pending; neither status is rendered active.

BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.

IN75-10 (NotRun): A notice is read while the related alert occurrence persists or its invite is still unaccepted. Expected: Read, alert acknowledgement, alert closure and membership activation remain independent evidence.


---



### Revision 73: Invitation Status For Tenancy

**Planned; NotRun.** `src/invitations/invitation_status.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 652.

Distinguish created/delivered/accepted/revoked/expired without equating message receipt to activation.

Acceptance: BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.


### Revision 75: Invitation Status For Tenancy

**Planned; NotRun.** `src/invitations/invitation_status.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 652.

Opening, notification read, accepted and active membership are distinct states.

Acceptance: IN75-10 (NotRun): A notice is read while the related alert occurrence persists or its invite is still unaccepted. Expected: Read, alert acknowledgement, alert closure and membership activation remain independent evidence.
