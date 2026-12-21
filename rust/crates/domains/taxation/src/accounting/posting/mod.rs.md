# Ownership

This file owns the accounting / posting module surface contract for Taxation `accounting/posting`. The planned target `src/accounting/posting/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 1734.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:1734](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L1734).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Taxation determines qualified tax candidates; Accounting owns treatment and Ledger Services owns durable posting receipt. Deferred projection/timing and current liability are distinct. A report or filing acceptance never proves ledger movement. Expose mapped local interfaces: `account_purpose_binding.rs`, `accounting_command_binding.rs`, `ledger_commit_receipt.rs`, `posting_reconciliation.rs`, `tax_posting_intent.rs`, `uncertain_posting.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** Inert owner-local facade preserves original tax-related journal intent descriptor and supplied owner receipt evidence separate from acknowledged filing status. Import changes no financial or authority state. Exact direct Rust planned child contracts: tax_posting_intent.rs, account_purpose_binding.rs, accounting_command_binding.rs, ledger_commit_receipt.rs, posting_reconciliation.rs, uncertain_posting.rs. Direct owner-local child contracts: `account_purpose_binding.rs.md`, `accounting_command_binding.rs.md`, `ledger_commit_receipt.rs.md`, `posting_reconciliation.rs.md`, `tax_posting_intent.rs.md`, `uncertain_posting.rs.md`.

# Integration

```text
approved Taxation inputs and independently owned accounting evidence
   ↓
accounting / posting module surface
   ↓
qualified financial review and reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible accounting / posting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two fake tax record entries share amount and posted label but only one links supplied ledger receipt; reader preserves uncertain record and no posting.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#g`. This is design qualification only; execution and owner acceptance remain NotRun.
