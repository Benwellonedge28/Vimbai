# Ownership

This file owns the actuarial data preparation contract for Pensions `benches`. The planned target `benches/actuarial_data_preparation.rs` appears in the [pinned master](../PENSIONS-DESIGN.md) at source line 2763.

Exact planned placement: [pinned master](../PENSIONS-DESIGN.md) at source line 2763; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Restored records are not writer authority. Preserve exact source identity and original operation across retries and cutover. Isolate the actuarial data preparation fixture, freeze its inputs and assert the owned outcome plus absence of unrelated writes; benchmark evidence is not a semantic pass.

Reconciliation rule: Benchmark preparing fabricated plan-administration record descriptors while preserving exact source identities and missing fields; no real personnel data or actuarial calculation.

# Integration

```text
scoped legacy records with checkpoint and overlay provenance
   ↓
actuarial data preparation
   ↓
migration, recovery and verification owners
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible actuarial data preparation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceLinkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_identity`, `target_identity`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy input contains 101 fictitious plan record IDs and one absent contribution-document pointer; assert all 101 IDs retained with one missing pointer and no benefit result.

Apply [P08](../PENSIONS-ACCEPTANCE-164.md#p08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
