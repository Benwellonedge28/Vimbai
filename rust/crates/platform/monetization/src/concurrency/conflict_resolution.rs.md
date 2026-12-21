# Ownership

This file owns the conflict resolution contract for Monetization `concurrency`. The planned target `src/concurrency/conflict_resolution.rs` appears in the [pinned master](../../MONETIZATION-DESIGN.md) at source line 1797.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Resume with original operation; mixed partial writes cannot appear activated. Offline cache must preserve authorized local access without extending expired premium entitlement. For conflict resolution, pin provider, applicable version and dependency evidence. Report unsupported, unknown and degraded separately; acknowledgement or registration is not readiness.

Conflicting proposed subscription revisions remain distinct until authoritative outcome evidence identifies one accepted edition.

# Integration

```text
durable original merchant intent and scoped entitlement state
   ↓
conflict resolution
   ↓
recovery and portability owners
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible conflict resolution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `writer_epoch`, `plan_edition`, `checkpoint`, `materialization_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic proposals share revision 1 as base and differ in plan; keep both proposed and mark conflict, not an inferred renewal.

Apply [M06](../../MONETIZATION-ACCEPTANCE-168.md#m06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
