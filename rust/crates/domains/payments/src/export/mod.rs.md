# Ownership

This file owns the export module surface contract for Payments `export`. The planned target `src/export/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 2385.

Exact planned location: [pinned master](../../PAYMENTS-DESIGN.md) line 2385; design only, not implementation or execution evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Preserve source bytes by reference, stable source identity, provenance, exact amounts and currency basis. Parse partial and invalid inputs explicitly. External FX observations do not authorize conversion or prove settlement. Expose declared child interfaces: `dispute_export.rs`, `export_receipt.rs`, `export_request.rs`, `export_scope.rs`, `fee_export.rs`, `payment_export.rs`, `reconciliation_export.rs`, `redaction_binding.rs`, `refund_export.rs`, `regulatory_export_binding.rs`, `settlement_export.rs`, `terminal_export.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Exports preserve the selected evidence cut and label observation records distinctly from confirmed amounts. Exact direct child contracts: `dispute_export.rs`, `export_receipt.rs`, `export_request.rs`, `export_scope.rs`, `fee_export.rs`, `payment_export.rs`, `reconciliation_export.rs`, `redaction_binding.rs`, `refund_export.rs`, `regulatory_export_binding.rs`, `settlement_export.rs`, `terminal_export.rs`.

# Integration

```text
qualified original receipts, sources and approved intake
   ↓
export module surface
   ↓
immutable reviewed payment observations
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible export module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IntakeIncomplete`, `UnknownCurrency`, `SourceConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecordId`, `SourceRowId`, `ScopedProviderRef`, `ExactAmount`, `Currency`, `RateRef`, `ObservedAt`, `SourceEvidence`, `ReviewStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Export snapshot S1 lists two pending observations and one qualified receipt; preserve three separate statuses.

Apply [M](../../PAYMENTS-ACCEPTANCE-158.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
