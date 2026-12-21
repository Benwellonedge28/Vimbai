# Ownership

This file owns the accounting / current module surface contract for Taxation `accounting/current`. The planned target `src/accounting/current/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 1718.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:1718](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L1718).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Taxation determines qualified tax candidates; Accounting owns treatment and Ledger Services owns durable posting receipt. Deferred projection/timing and current liability are distinct. A report or filing acceptance never proves ledger movement. Expose mapped local interfaces: `current_tax_asset_requirement.rs`, `current_tax_expense_requirement.rs`, `current_tax_liability_requirement.rs`, `current_tax_measurement.rs`, `current_tax_reconciliation.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** Inert owner-local facade preserves supplied current tax matter source rule/basis and reviewed accounting evidence metadata, not statutory advice or posting. Import changes no financial or authority state. Exact direct Rust planned child contracts: current_tax_measurement.rs, current_tax_expense_requirement.rs, current_tax_asset_requirement.rs, current_tax_liability_requirement.rs, current_tax_reconciliation.rs. Direct owner-local child contracts: `current_tax_asset_requirement.rs.md`, `current_tax_expense_requirement.rs.md`, `current_tax_liability_requirement.rs.md`, `current_tax_measurement.rs.md`, `current_tax_reconciliation.rs.md`.

# Integration

```text
approved Taxation inputs and independently owned accounting evidence
   ↓
accounting / current module surface
   ↓
qualified financial review and reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible accounting / current module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two synthetic result descriptors share amount but distinct reporting periods and source editions; one basis absent. Reader preserves unqualified result without tax decision.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#g`. This is design qualification only; execution and owner acceptance remain NotRun.
