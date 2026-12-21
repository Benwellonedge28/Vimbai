# Ownership

This file owns the accounting / recognition module surface contract for Taxation `accounting/recognition`. The planned target `src/accounting/recognition/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 1726.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:1726](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L1726).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Taxation determines qualified tax candidates; Accounting owns treatment and Ledger Services owns durable posting receipt. Deferred projection/timing and current liability are distinct. A report or filing acceptance never proves ledger movement. Expose mapped local interfaces: `accounting_treatment_binding.rs`, `recognition_requirement.rs`, `recoverability_requirement.rs`, `tax_expense_classification.rs`, `taxable_event_binding.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** Inert owner-local facade preserves supplied treatment classification/basis record and original rule/source edition metadata, not accounting recognition or tax advice. Import changes no financial or authority state. Exact direct Rust planned child contracts: taxable_event_binding.rs, recognition_requirement.rs, recoverability_requirement.rs, tax_expense_classification.rs, accounting_treatment_binding.rs. Direct owner-local child contracts: `accounting_treatment_binding.rs.md`, `recognition_requirement.rs.md`, `recoverability_requirement.rs.md`, `tax_expense_classification.rs.md`, `taxable_event_binding.rs.md`.

# Integration

```text
approved Taxation inputs and independently owned accounting evidence
   ↓
accounting / recognition module surface
   ↓
qualified financial review and reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible accounting / recognition module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecognitionUnverified`, `PostingUnknown`, `TemporalBasisMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxFactRef`, `RecognitionPolicy`, `JournalIntent`, `LedgerReceipt`, `Scope`, `ExactAmount`, `Currency`, `TemporalBasis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G](../../../TAXATION-ACCEPTANCE-162.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two toy treatment descriptors share category label but different source editions and one missing review. Reader labels documentary coverage, no recognition.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#g`. This is design qualification only; execution and owner acceptance remain NotRun.
