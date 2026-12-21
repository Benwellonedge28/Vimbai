# Ownership

This file owns book scope binding for Offline Sync.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:2029](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2029).

# Does not own

This file does not own institutional membership policy, transport provider, general authentication or financial posting.

# Invariants

Planned module; absent at the pin. OFFLINE-SYNC-DESIGN.md line 2029 specifies src/authority_binding/book_scope_binding.rs.

Required behavior: Resolve exact Book and intended receipt association with qualified scope, not name or copied context.

**File-specific invariant:** Book scope binding uses exact original Book ID and operation scope, not same display title or replica location; mismatched source scope cannot disclose or apply.

# Integration

```text
authorised replica, principal and Book owner evidence
   ↓
book scope binding for Offline Sync
   ↓
authorised invitation state or replica consumer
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

IN75-15 (NotRun): An invite or alert migration keeps counts but swaps owner, recipient, privacy scope or original operation links. Expected: Block activation on exact linkage discrepancy and retain prior readable state.


---



### Revision 75: Book Scope Binding For Offline Sync

**Planned; NotRun.** `src/authority_binding/book_scope_binding.rs` is absent from `2187ba166dcc`; see [OFFLINE-SYNC-DESIGN.md](../../OFFLINE-SYNC-DESIGN.md), pinned blob `1dab8ded10d8c311f8e9330ede3221a754625a1c`, line 2029.

Resolve exact Book and intended receipt association with qualified scope, not name or copied context.

Acceptance: IN75-15 (NotRun): An invite or alert migration keeps counts but swaps owner, recipient, privacy scope or original operation links. Expected: Block activation on exact linkage discrepancy and retain prior readable state.

**File-specific proposed acceptance (NotRun):** Two fictitious Book references share title but IDs differ. Sync descriptor targets A and supplied evidence refers to B; refuse mismatch and show no protected details.

Original acceptance trace: `IN75-15`. This is design qualification only; execution and owner acceptance remain NotRun.
