# Ownership

This file owns invitation creation for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:660](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L660).

# Does not own

This file does not own notification transport, key cryptography, actor authentication or Book lifetime.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 660 specifies src/invitations/issuance/invitation_creation.rs.

Required behavior: Persist pending invitation with stable scoped identity and optional notification intent; channels cannot create this authority record.

**File-specific invariant:** Invitation creation preserves exact issuance identity, scope and recipient reference separately from delivery and active membership. Matching replay cannot produce duplicate invitation.

# Integration

```text
qualified institutional inviter or intended principal
   ↓
invitation creation for Tenancy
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

IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.


---



### Revision 75: Invitation Creation For Tenancy

**Planned; NotRun.** `src/invitations/issuance/invitation_creation.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 660.

Persist pending invitation with stable scoped identity and optional notification intent; channels cannot create this authority record.

Acceptance: IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.

**File-specific proposed acceptance (NotRun):** Two synthetic issuance reports reuse original key and recipient A; one later reference conflicts with recipient B. Exact repeated reference remains single identity, mismatch refused, no send/grant.

Original acceptance trace: `IN75-04`. This is design qualification only; execution and owner acceptance remain NotRun.
