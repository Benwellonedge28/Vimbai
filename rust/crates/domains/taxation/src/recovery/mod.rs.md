# Ownership

This file owns the recovery module surface contract for Taxation `recovery`. The planned target `src/recovery/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2832.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:2832](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L2832).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

No duplicate effects. Preserve original return/assessment, taxpayer, jurisdiction, currency and exact source. Offline authority is provisional before current qualification; resolve by original ID after uncertain result. Matching totals are not valid migration if taxpayer identifiers differ. Expose mapped local interfaces: `interrupted_assessment.rs`, `interrupted_batch.rs`, `interrupted_credit_utilisation.rs`, `interrupted_determination.rs`, `interrupted_filing.rs`, `interrupted_legislation_update.rs`, `interrupted_return_preparation.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_plan.rs`, `recovery_verification.rs`, `tax_projection_rebuild.rs`, `uncertain_authority_response.rs`, `uncertain_settlement.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** Inert owner-local facade preserves original historical operation identity, supplied receipt/checkpoint and observed recovery evidence descriptors, no submission or retry. Import changes no financial or authority state. Exact direct Rust planned child contracts: recovery_context.rs, interrupted_determination.rs, interrupted_batch.rs, interrupted_assessment.rs, interrupted_return_preparation.rs, interrupted_filing.rs, uncertain_authority_response.rs, uncertain_settlement.rs, interrupted_credit_utilisation.rs, interrupted_legislation_update.rs, tax_projection_rebuild.rs, recovery_plan.rs, recovery_verification.rs, recovery_evidence.rs. Direct owner-local child contracts: `interrupted_assessment.rs.md`, `interrupted_batch.rs.md`, `interrupted_credit_utilisation.rs.md`, `interrupted_determination.rs.md`, `interrupted_filing.rs.md`, `interrupted_legislation_update.rs.md`, `interrupted_return_preparation.rs.md`, `recovery_context.rs.md`, `recovery_evidence.rs.md`, `recovery_plan.rs.md`, `recovery_verification.rs.md`, `tax_projection_rebuild.rs.md`, `uncertain_authority_response.rs.md`, `uncertain_settlement.rs.md`.

# Integration

```text
original scoped operation, policy revision and qualified receipt
   ↓
recovery module surface
   ↓
recoverable tax observations and cutover
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MigrationBlocked`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `PackageEdition`, `ReceiptRef`, `Outcome`, `CutoverState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [J](../../TAXATION-ACCEPTANCE-162.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two toy filing observations share submitted label but one missing authority receipt. Reader preserves unknown outcome without re-filing.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#j`. This is design qualification only; execution and owner acceptance remain NotRun.
