# Ownership

This file owns the resolve book membership contract for Tenancy `examples`. The planned target `examples/resolve_book_membership.rs` appears in the [pinned master](../TENANCY-DESIGN.md) at source line 2035.


Exact planned placement: [pinned master](../TENANCY-DESIGN.md) at source line 2035; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Events expose exact committed lifecycle facts only to eligible consumers; transport receipt and diagnostic visibility confer no access grants. Run resolve book membership with isolated synthetic data; capture owned outcomes and cross-scope negative assertions. A benchmark cannot qualify semantic acceptance.

Reconciliation rule: A synthetic membership resolver displays membership reference separately from the Book record access decision.

# Integration

```text
committed tenant changes and sanitized fixture metadata
   ↓
resolve book membership
   ↓
scoped observability and verification
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible resolve book membership work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `ScopeDenied`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `event_id`, `source_revision`, `access_ref`, `receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Fixture P has historical membership M but Book state is denied; record M as historical in the test evidence, with no Book read fields.

Apply [T05](../TENANCY-ACCEPTANCE-167.md#t05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
