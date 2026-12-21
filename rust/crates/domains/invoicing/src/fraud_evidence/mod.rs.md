# Ownership

This file owns the fraud evidence module surface contract for Invoicing `fraud_evidence`. The planned target `src/fraud_evidence/mod.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 1752.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Corrections, credit notes and debit notes never rewrite the issued edition. Require current approval, original scope and evidence; disputes and signals do not prove fraud or authorize automatic changes, charges or contact. Expose declared child interfaces: `altered_invoice_signal.rs`, `duplicate_invoice_signal.rs`, `duplicate_payment_signal.rs`, `evidence_reference.rs`, `incident_binding.rs`, `inconsistent_customer_signal.rs`, `risk_escalation_binding.rs`, `suspicious_adjustment_signal.rs`, `unsupported_settlement_signal.rs`, `unusual_discount_signal.rs`. Import is inert and cannot approve or move money.

Preserve separate signal markers and reviewer states without aggregating approximate resemblance into a finding or mutating financial truths.

# Integration

```text
issued original and reviewed correction/approval inputs
   ↓
fraud evidence module surface
   ↓
qualified correction and dispute review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible fraud evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OriginalMissing`, `ApprovalStale`, `CorrectionUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `OriginalEdition`, `CorrectionId`, `AuthorityRef`, `Currency`, `ExactDelta`, `SourceEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An independently qualified duplicate-identity marker and another unresolved adjustment marker remain separate with scope; neither authorizes a credit or declaration of wrongdoing.

Shared acceptance context: Apply [P](../../INVOICING-ACCEPTANCE-159.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
