# Ownership

This file owns the disputes module surface contract for Invoicing `disputes`. The planned target `src/disputes/mod.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 1554.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Corrections, credit notes and debit notes never rewrite the issued edition. Require current approval, original scope and evidence; disputes and signals do not prove fraud or authorize automatic changes, charges or contact. Expose declared child interfaces: `adjustment_binding.rs`, `customer_response.rs`, `dispute.rs`, `dispute_closure.rs`, `dispute_evidence.rs`, `dispute_history.rs`, `dispute_reason.rs`, `dispute_registry.rs`, `disputed_amount.rs`, `disputed_line.rs`, `internal_review.rs`, `proposed_resolution.rs`, `resolution_approval.rs`. Import is inert and cannot approve or move money.

Expose separate disputed line, accepted outcome and commercial adjustment evidence; do not suspend unrelated invoice lines.

# Integration

```text
issued original and reviewed correction/approval inputs
   ↓
disputes module surface
   ↓
qualified correction and dispute review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible disputes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OriginalMissing`, `ApprovalStale`, `CorrectionUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `OriginalEdition`, `CorrectionId`, `AuthorityRef`, `Currency`, `ExactDelta`, `SourceEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Dispute applies to one USD20 line of USD100; undisputed USD80 remains identifiable and no issued value changes absent exact independently applied adjustment.

Shared acceptance context: Apply [P](../../INVOICING-ACCEPTANCE-159.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
