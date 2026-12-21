# Ownership

This file owns the intake / processing module surface contract for Payments `intake/processing`. The planned target `src/intake/processing/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at pinned source line 1087.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Preserve source bytes by reference, stable source identity, provenance, exact amounts and currency basis. Parse partial and invalid inputs explicitly. External FX observations do not authorize conversion or prove settlement. Expose declared child interfaces: `conflicting_event.rs`, `duplicate_event.rs`, `event_acceptance.rs`, `intake_receipt.rs`, `out_of_order_event.rs`, `quarantined_event.rs`, `unsupported_event.rs`. Import is inert and cannot approve or move money.

Resume from the last durably stored intake position; a local parser checkpoint cannot establish that a record was committed.

# Integration

```text
qualified original receipts, sources and approved intake
   ↓
intake / processing module surface
   ↓
immutable reviewed payment observations
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible intake / processing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IntakeIncomplete`, `UnknownCurrency`, `SourceConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecordId`, `SourceRowId`, `ScopedProviderRef`, `ExactAmount`, `Currency`, `RateRef`, `ObservedAt`, `SourceEvidence`, `ReviewStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Interrupt after decoding row 4 but before confirming its storage. Resume from last durable cursor and ensure row 4 is persisted once without skipping row 5.

Original acceptance context: Apply [M](../../../PAYMENTS-ACCEPTANCE-158.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
