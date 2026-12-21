# Ownership

This file owns the actuarial verification fixture for Pensions `tests/integration`. The planned target `tests/integration/actuarial.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 2665.

Exact owning design pin: [rust/crates/domains/pensions/PENSIONS-DESIGN.md:2665](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/pensions/PENSIONS-DESIGN.md#L2665).

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Restored records are not writer authority. Preserve exact source identity and original operation across retries and cutover. Isolate the actuarial fixture, freeze its inputs and assert the owned outcome plus absence of unrelated writes; benchmark evidence is not a semantic pass.

**File-specific invariant:** Proposed integration fixture verifies supplied valuation basis and observed benefit-record reference remain separate; it tests reference/edition fidelity not actuarial correctness or regulated decision.

# Integration

```text
scoped legacy records with checkpoint and overlay provenance
   ↓
actuarial
   ↓
migration, recovery and verification owners
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible actuarial work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Given synthetic estimate E1 and benefit record B1 with identical nominal value but different source revision, assert read projection preserves distinct basis, both IDs, and no update to recorded pension account.

Original acceptance trace: `rust/crates/domains/pensions/PENSIONS-ACCEPTANCE-164.md#p08`. This is design qualification only; execution and owner acceptance remain NotRun.
