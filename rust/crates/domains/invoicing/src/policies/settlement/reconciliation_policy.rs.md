<!-- Invoicing reconciliation policy contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the reconciliation policy contract for Invoicing `policies/settlement`. The planned target `src/policies/settlement/reconciliation_policy.rs` appears in the pinned master at source line 2097.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants; no communication, payment execution, credit decision, or financial effect.

# Invariants

Corrections, credit notes and debit notes never rewrite the issued edition. Require current approval, original scope and evidence; disputes and signals do not prove fraud or authorize automatic changes, charges or contact. Reconciliation policy binds exact amounts, sign, currency, original account and both source IDs. Resolve through qualified evidence or expose residual and unresolved candidates.

# Integration

~~~text
issued original and reviewed correction/approval inputs
   ↓
Invoicing reconciliation policy contract
   ↓
qualified correction and dispute review
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OriginalMissing`, `ApprovalStale`, `CorrectionUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `OriginalEdition`, `CorrectionId`, `AuthorityRef`, `Currency`, `ExactDelta`, `SourceEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Issue a USD 10 authorized credit note against original USD 100. Preserve original bytes and the correction separately; an unapproved draft notes no movement. Verify the reconciliation policy result tracks its own scoped evidence; an unavailable owner result stays unresolved.
