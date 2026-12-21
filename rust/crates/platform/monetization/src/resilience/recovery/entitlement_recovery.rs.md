# Ownership

This file owns the entitlement recovery contract for Monetization `resilience/recovery`. The planned target `src/resilience/recovery/entitlement_recovery.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1821.

Exact owning design pin: [rust/crates/platform/monetization/MONETIZATION-DESIGN.md:1821](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/monetization/MONETIZATION-DESIGN.md#L1821).

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Resume with original operation; mixed partial writes cannot appear activated. Offline cache must preserve authorized local access without extending expired premium entitlement. For entitlement recovery, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Never transfer commercial entitlement across Books or treat expiry as revocation of authorized local records.

**File-specific invariant:** Record-only boundary preserves original recovery request identity and supplied stored entitlement observation plus coverage outcome independently, without recovery execution. A catalogue or observation reference cannot grant rights, perform payment, authorize an operation or change recorded outcome; keep exact source identity, edition and supplied evidence coverage.

# Integration

```text
durable original merchant intent and scoped entitlement state
   ↓
entitlement recovery
   ↓
recovery and portability owners
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible entitlement recovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `writer_epoch`, `plan_edition`, `checkpoint`, `materialization_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M06](../../../MONETIZATION-ACCEPTANCE-168.md#m06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two simulated recovery descriptors share plan title but distinct request IDs and one lacks checkpoint/result pointer. Reader reports unknown prior outcome and no recovery or entitlement action.

Original acceptance trace: `rust/crates/platform/monetization/MONETIZATION-ACCEPTANCE-168.md#m06`. This is design qualification only; execution and owner acceptance remain NotRun.
