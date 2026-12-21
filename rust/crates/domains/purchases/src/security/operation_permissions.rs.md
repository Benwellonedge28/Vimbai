# Ownership

This file owns the operation permissions contract for Purchases `security`. The planned target `src/security/operation_permissions.rs` appears in the [pinned master](../../PURCHASES-DESIGN.md) at source line 2659.

Exact owning design pin: [rust/crates/domains/purchases/PURCHASES-DESIGN.md:2659](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/purchases/PURCHASES-DESIGN.md#L2659).

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity.

# Invariants

A transport ACK is not stock acceptance, posting, payment or compliance. Recheck current authority after reconnect; do not widen supplier or Book scope through an offline message. For operation permissions, respect current verified Book scope and approved owner interface; avoid stale or broader disclosure. Data presence or a local process does not grant access.

**File-specific invariant:** External ordinary purchase operation-review reference remains separate from actual authority, order confirmation and payment evidence; reader does not grant rights.

# Integration

```text
authorized purchase-event evidence and current audience
   ↓
operation permissions
   ↓
owned inventory, payables and reporting interfaces
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible operation permissions work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityStale`, `OwnerUnconfirmed`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `scope_ref`, `decision_revision`, `accepted_quantity`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P03](../../PURCHASES-ACCEPTANCE-176.md#p03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fictional purchase request R references review note D, owner accepted order receipt missing. Reader marks R unresolved and no order/purchase.

Original acceptance trace: `rust/crates/domains/purchases/PURCHASES-ACCEPTANCE-176.md#p03`. This is design qualification only; execution and owner acceptance remain NotRun.
