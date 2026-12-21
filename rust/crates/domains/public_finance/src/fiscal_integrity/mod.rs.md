# Ownership

This file owns the fiscal integrity module surface contract for Public Finance `fiscal_integrity`. Planned target `src/fiscal_integrity/mod.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 2883. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/public_finance/PUBLIC-FINANCE-DESIGN.md:2883](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/public_finance/PUBLIC-FINANCE-DESIGN.md#L2883).

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Signals and suggestions never authorize operations. Query complete scope on a stable snapshot; distinguish incomplete, unverified, missing and zero. A moving forecast does not change a posted or previously published result. Expose these declared child interfaces: `appropriation_misclassification_signal.rs`, `commitment_bypass_signal.rs`, `conflict_of_interest_reference.rs`, `duplicate_expenditure_signal.rs`, `evidence_preservation.rs`, `fund_diversion_signal.rs`, `integrity_case_reference.rs`, `integrity_context.rs`, `procurement_fragmentation_signal.rs`, `revenue_leakage_signal.rs`, `suspicious_transfer_signal.rs`, `unauthorised_expenditure_signal.rs`, `unexplained_fiscal_adjustment.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect.

**File-specific invariant:** Inert owner-local facade preserves source fiscal record and supplied integrity-check/review evidence descriptors separately from actual conformity or spending authority. Import changes no financial or authority state. Exact direct Rust planned child contracts: integrity_context.rs, unauthorised_expenditure_signal.rs, duplicate_expenditure_signal.rs, commitment_bypass_signal.rs, appropriation_misclassification_signal.rs, fund_diversion_signal.rs, procurement_fragmentation_signal.rs, revenue_leakage_signal.rs, suspicious_transfer_signal.rs, unexplained_fiscal_adjustment.rs, conflict_of_interest_reference.rs, integrity_case_reference.rs, evidence_preservation.rs, verification.rs. Direct owner-local child contracts: `appropriation_misclassification_signal.rs.md`, `commitment_bypass_signal.rs.md`, `conflict_of_interest_reference.rs.md`, `duplicate_expenditure_signal.rs.md`, `evidence_preservation.rs.md`, `fund_diversion_signal.rs.md`, `integrity_case_reference.rs.md`, `integrity_context.rs.md`, `procurement_fragmentation_signal.rs.md`, `revenue_leakage_signal.rs.md`, `suspicious_transfer_signal.rs.md`, `unauthorised_expenditure_signal.rs.md`, `unexplained_fiscal_adjustment.rs.md`, `verification.rs.md`.

# Integration

```text
qualified appropriation and financial snapshots
   ↓
fiscal integrity module surface
   ↓
read-only monitoring and decision review
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible fiscal integrity module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `CoverageMissing`, `CursorMismatch`, `UnqualifiedSignal`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `MetricId`, `RuleVersion`, `Scope`, `SnapshotId`, `Cutoff`, `Cursor`, `Completeness`, `SignalStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [M](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#m) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Two toy fiscal integrity reports share total but different source coverage and one missing mandatory result. Reader records incomplete without spending or filing.

Original acceptance trace: `rust/crates/domains/public_finance/PUBLIC-FINANCE-ACCEPTANCE-152.md#m`. This is design qualification only; execution and owner acceptance remain NotRun.
