# Ownership

This file owns the altered invoice signal contract for Invoicing `fraud_evidence`. The planned target `src/fraud_evidence/altered_invoice_signal.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 1755.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Corrections, credit notes and debit notes never rewrite the issued edition. Require current approval, original scope and evidence; disputes and signals do not prove fraud or authorize automatic changes, charges or contact. Carry altered invoice signal with the exact named fraud evidence record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Identify conflicting authoritative editions or line references by scoped record evidence; do not infer motive, exploit or produce a finding.

# Integration

```text
issued original and reviewed correction/approval inputs
   ↓
altered invoice signal
   ↓
qualified correction and dispute review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible altered invoice signal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OriginalMissing`, `ApprovalStale`, `CorrectionUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `OriginalEdition`, `CorrectionId`, `AuthorityRef`, `Currency`, `ExactDelta`, `SourceEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two authorized owner snapshots for same final invoice reason unexpectedly disagree on line revision. Emit a review marker with both record IDs only, no accusation or financial adjustment.

Shared acceptance context: Apply [P](../../INVOICING-ACCEPTANCE-159.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
