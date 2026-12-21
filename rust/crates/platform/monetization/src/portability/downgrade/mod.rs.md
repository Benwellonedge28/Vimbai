# Ownership

This file owns the portability / downgrade module surface contract for Monetization `portability/downgrade`. The planned target `src/portability/downgrade/mod.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1702.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Resume with original operation; mixed partial writes cannot appear activated. Offline cache must preserve authorized local access without extending expired premium entitlement. Expose the mapped local interfaces: `capability_restriction.rs`, `migration.rs`, `premium_data.rs`, `verification.rs`. Importing has no payment, authority, activation or execution side effects.

Keep restriction descriptions, data inventory, mapping and verification outcomes separately qualified.

# Integration

```text
durable original merchant intent and scoped entitlement state
   ↓
portability / downgrade module surface
   ↓
recovery and portability owners
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible portability / downgrade module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `writer_epoch`, `plan_edition`, `checkpoint`, `materialization_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A proposed downgrade has complete inventory but unresolved mapping; mark the migration unresolved without deleting or changing records.

Apply [M06](../../../MONETIZATION-ACCEPTANCE-168.md#m06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
