# Ownership

This file owns the purchase access contract for Purchases `security`. The planned target `src/security/purchase_access.rs` appears in the [pinned master](../../PURCHASES-DESIGN.md) at source line 2661.

Exact owning design pin: [rust/crates/domains/purchases/PURCHASES-DESIGN.md:2661](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/purchases/PURCHASES-DESIGN.md#L2661).

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity.

# Invariants

A transport ACK is not stock acceptance, posting, payment or compliance. Recheck current authority after reconnect; do not widen supplier or Book scope through an offline message. For purchase access, carry security data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

**File-specific invariant:** An ordinary purchase-report audience reference is separate from a particular purchase or supplier record visibility; no access permission or raw data retrieval follows.

# Integration

```text
authorized purchase-event evidence and current audience
   ↓
purchase access
   ↓
owned inventory, payables and reporting interfaces
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible purchase access work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two Books share same invoice display number. Book A has reviewed report metadata, Book B lacks review. Reader exposes A only with no B identifier or amount.

Original acceptance trace: `rust/crates/domains/purchases/PURCHASES-ACCEPTANCE-176.md#p03`. This is design qualification only; execution and owner acceptance remain NotRun.
