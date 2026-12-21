# Ownership

This file owns the adjustments / corrections module surface contract for Invoicing `adjustments/corrections`. The planned target `src/adjustments/corrections/mod.rs` appears in the [pinned master](../../../INVOICING-DESIGN.md) at pinned source line 1339.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Corrections, credit notes and debit notes never rewrite the issued edition. Require current approval, original scope and evidence; disputes and signals do not prove fraud or authorize automatic changes, charges or contact. Expose declared child interfaces: `currency_correction.rs`, `discount_correction.rs`, `pricing_correction.rs`, `quantity_correction.rs`, `tax_correction_binding.rs`. Import is inert and cannot approve or move money.

Keep revision correction, replacement proposal and prior issued version independently visible, with no in-place edits or automatic posting.

# Integration

```text
issued original and reviewed correction/approval inputs
   ↓
adjustments / corrections module surface
   ↓
qualified correction and dispute review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible adjustments / corrections module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OriginalMissing`, `ApprovalStale`, `CorrectionUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `OriginalEdition`, `CorrectionId`, `AuthorityRef`, `Currency`, `ExactDelta`, `SourceEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A qualified correction proposal for I1 does not replace immutable issued I1. Owner approval creates a separately referenced outcome; an identical correction for I2 has no effect.

Shared acceptance context: Apply [P](../../../INVOICING-ACCEPTANCE-159.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
