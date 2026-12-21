# Ownership

This file owns invitation request for Tenancy.

Exact planned location: [pinned master](../../../TENANCY-DESIGN.md) line 657; design only, not implementation or execution evidence.

# Does not own

This file does not own notification transport, key cryptography, actor authentication or Book lifetime.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 657 specifies src/invitations/issuance/invitation_request.rs.

Required behavior: Require explicit authenticated inviter intent bound to recipient, Book, proposed role and stable operation.

Reconciliation rule: Invitation request description remains separate from observed invitation receipt and membership outcome.

# Integration

```text
qualified institutional inviter or intended principal
   ↓
invitation request for Tenancy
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

Historical named case `IN75-01` (NotRun), verified [catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1642.

File-specific proposed acceptance (NotRun): Synthetic request R1 references invitation I1 and no receipt; display request recorded, delivery and membership unknown.

IN75-01 (NotRun): An authorized sender invites an existing Vimbai user using the in-app channel. Expected: The intended signed-in recipient receives one private inbox copy. Accepting requires current owner evidence; sending itself doesn't grant access.


---



### Revision 75: Invitation Request For Tenancy

**Planned; NotRun.** `src/invitations/issuance/invitation_request.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 657.

Require explicit authenticated inviter intent bound to recipient, Book, proposed role and stable operation.

Acceptance: IN75-01 (NotRun): An authorized sender invites an existing Vimbai user using the in-app channel. Expected: The intended signed-in recipient receives one private inbox copy. Accepting requires current owner evidence; sending itself doesn't grant access.
