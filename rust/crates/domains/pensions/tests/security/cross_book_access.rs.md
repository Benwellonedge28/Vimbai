# Ownership

This file owns the cross book access verification fixture for Pensions `tests/security`. The planned target `tests/security/cross_book_access.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 2701.

Exact owning design pin: [rust/crates/domains/pensions/PENSIONS-DESIGN.md:2701](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/pensions/PENSIONS-DESIGN.md#L2701).

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Restored records are not writer authority. Preserve exact source identity and original operation across retries and cutover. Isolate the cross book access fixture, freeze its inputs and assert the owned outcome plus absence of unrelated writes; benchmark evidence is not a semantic pass.

**File-specific invariant:** Proposed fixture tests opaque admitted-coverage marker and scope identity metadata; no live accounts or protected records.

# Integration

```text
scoped legacy records with checkpoint and overlay provenance
   ↓
cross book access
   ↓
migration, recovery and verification owners
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible cross book access work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceLinkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_identity`, `target_identity`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P08](../../PENSIONS-ACCEPTANCE-164.md#p08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Given two simulated Book descriptors with same name, one view has supplied limited coverage. Assert metadata reports limited coverage without other Book identity or payment information.

Original acceptance trace: `rust/crates/domains/pensions/PENSIONS-ACCEPTANCE-164.md#p08`. This is design qualification only; execution and owner acceptance remain NotRun.
