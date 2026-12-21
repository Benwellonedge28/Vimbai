# Ownership

This file owns invitation rejection for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:671](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L671).

# Does not own

This file does not own notification transport, key cryptography, actor authentication or Book lifetime.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 671 specifies src/invitations/termination/invitation_rejection.rs.

Required behavior: Record explicit reject decision by intended principal without changing unrelated Book membership or attention state.

**File-specific invariant:** Recipient rejection records exact original invite identity and disposition without automatically accepting, reissuing or revoking unrelated membership.

# Integration

```text
qualified institutional inviter or intended principal
   ↓
invitation rejection for Tenancy
   ↓
authorised membership and invitation consumer
```

# Scalability

No semantic limit is imposed on retained history, recipient, invitation or occurrence counts. Use stable pagination, explicit budgets and typed partial outcomes.

# Determinism

Freeze scope, evidence cut, version and ordering. Replays deduplicate by logical identity without changing qualification.

# Resource safety

Safe Rust only. Bound payload/working memory, accounts and queues. Cancellation preserves durable outcomes and minimum authorized evidence.

# Errors

Distinguish invalid scope, expired, unavailable, conflict and unknown outcome. Never leak private links, advice, credentials or unrelated recipients.

# Serialization

Version evidence and bind originating scope, recipient/occurrence and prior revision. Project only allowed fields; do not serialize key or redemption secrets.

# Testing

IN75-10 (NotRun): A notice is read while the related alert occurrence persists or its invite is still unaccepted. Expected: Read, alert acknowledgement, alert closure and membership activation remain independent evidence.


---



### Revision 75: Invitation Rejection For Tenancy

**Planned; NotRun.** `src/invitations/termination/invitation_rejection.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 671.

Record explicit reject decision by intended principal without changing unrelated Book membership or attention state.

Acceptance: IN75-10 (NotRun): A notice is read while the related alert occurrence persists or its invite is still unaccepted. Expected: Read, alert acknowledgement, alert closure and membership activation remain independent evidence.

**File-specific proposed acceptance (NotRun):** Two toy invitations share recipient label but distinct IDs. Rejection marker applies only to I1; I2 unchanged, no active membership or communication.

Original acceptance trace: `IN75-10`. This is design qualification only; execution and owner acceptance remain NotRun.
