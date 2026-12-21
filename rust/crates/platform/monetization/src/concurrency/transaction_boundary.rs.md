# Ownership

This file owns the transaction boundary contract for Monetization `concurrency`. The planned target `src/concurrency/transaction_boundary.rs` appears in the [pinned master](../../MONETIZATION-DESIGN.md) at source line 1788.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Resume with original operation; mixed partial writes cannot appear activated. Offline cache must preserve authorized local access without extending expired premium entitlement. For transaction boundary, accept only typed approved business capability inputs. No arbitrary payload execution, external destinations or effects. Confirm completion independently with the owning service.

A completed observation group must include every named component before it qualifies as complete.

# Integration

```text
durable original merchant intent and scoped entitlement state
   ↓
transaction boundary
   ↓
recovery and portability owners
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible transaction boundary work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `writer_epoch`, `plan_edition`, `checkpoint`, `materialization_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A group lists quote and invoice references but invoice is absent; report incomplete and preserve the quote independently.

Apply [M06](../../MONETIZATION-ACCEPTANCE-168.md#m06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
