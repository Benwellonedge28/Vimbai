# Ownership

This file owns the import module surface contract for Payments `import`. The planned target `src/import/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 2364.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Preserve source bytes by reference, stable source identity, provenance, exact amounts and currency basis. Parse partial and invalid inputs explicitly. External FX observations do not authorize conversion or prove settlement. Expose declared child interfaces: `bank_statement_mapping.rs`, `duplicate_detection.rs`, `fee_mapping.rs`, `historical_payment_mapping.rs`, `import_preview.rs`, `import_reconciliation.rs`, `import_request.rs`, `import_validation.rs`, `mobile_money_mapping.rs`, `pos_transaction_mapping.rs`, `provider_statement_mapping.rs`, `refund_mapping.rs`, `settlement_mapping.rs`, `source_mapping.rs`. Import is inert and cannot approve or move money.

Imported record retains original source identity; byte-identical retry does not add an observation, while equal-valued distinct source rows remain separate.

# Integration

```text
qualified original receipts, sources and approved intake
   ↓
import module surface
   ↓
immutable reviewed payment observations
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible import module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IntakeIncomplete`, `UnknownCurrency`, `SourceConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecordId`, `SourceRowId`, `ScopedProviderRef`, `ExactAmount`, `Currency`, `RateRef`, `ObservedAt`, `SourceEvidence`, `ReviewStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Import mock statement records A and B both USD20 twice. Preview and retained evidence show two original observations, never four and never one.

Apply [M](../../PAYMENTS-ACCEPTANCE-158.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
