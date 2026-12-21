# Ownership

This file owns the integrity verification contract for Monetization `portability/export`. The planned target `src/portability/export/integrity_verification.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1695.

Exact repository placement verified against [pinned master](../../../MONETIZATION-DESIGN.md) line 1695 for `rust/crates/platform/monetization/src/portability/export/integrity_verification.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Resume with original operation; mixed partial writes cannot appear activated. Offline cache must preserve authorized local access without extending expired premium entitlement. For integrity verification, pin the portability / export record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

Reconciliation rule: A portability verification report distinguishes archive identity metadata from separately supplied verified-content evidence; absence of evidence remains unresolved.

# Integration

```text
durable original merchant intent and scoped entitlement state
   ↓
integrity verification
   ↓
recovery and portability owners
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible integrity verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `writer_epoch`, `plan_edition`, `checkpoint`, `materialization_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two export manifest records share a display title and item count, but only one has a matching independently supplied content verification reference; show other report unresolved, not verified.

Case trace: [m06](../../../MONETIZATION-ACCEPTANCE-168.md#m06).

Apply [M06](../../../MONETIZATION-ACCEPTANCE-168.md#m06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
