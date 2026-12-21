# Ownership

This file owns invitation expiration for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:673](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L673).

# Does not own

This file does not own notification transport, key cryptography, actor authentication or Book lifetime.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 673 specifies src/invitations/termination/invitation_expiration.rs.

Required behavior: Make overdue references non-actionable after qualified cut; previously finalized valid memberships remain separately governed.

**File-specific invariant:** Expiration is current invitation lifecycle evidence, distinct from previous queue/delivery state. Expired invitation cannot proceed to acceptance from stale local data.

# Integration

```text
qualified institutional inviter or intended principal
   ↓
invitation expiration for Tenancy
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

IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.


---



### Revision 75: Invitation Expiration For Tenancy

**Planned; NotRun.** `src/invitations/termination/invitation_expiration.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 673.

Make overdue references non-actionable after qualified cut; previously finalized valid memberships remain separately governed.

Acceptance: IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.

**File-specific proposed acceptance (NotRun):** A synthetic queued invitation passes its declared expiry before a supplied delivery report. Keep earlier queue history, current acceptance blocked/expired, no send or effect.

Original acceptance trace: `IN75-07`. This is design qualification only; execution and owner acceptance remain NotRun.
