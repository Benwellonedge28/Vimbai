<!-- Invoicing cancellation policy contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the cancellation policy contract for Invoicing `policies/issuance`. The planned target `src/policies/issuance/cancellation_policy.rs` appears in the pinned master at source line 2083.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants; no communication, payment execution, credit decision, or financial effect.

# Invariants

Corrections, credit notes and debit notes never rewrite the issued edition. Require current approval, original scope and evidence; disputes and signals do not prove fraud or authorize automatic changes, charges or contact. Carry cancellation policy with the exact named policies / issuance record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
issued original and reviewed correction/approval inputs
   ↓
Invoicing cancellation policy contract
   ↓
qualified correction and dispute review
~~~

# Scalability

No semantic limit is imposed on eligible cancellation policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OriginalMissing`, `ApprovalStale`, `CorrectionUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `OriginalEdition`, `CorrectionId`, `AuthorityRef`, `Currency`, `ExactDelta`, `SourceEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Issue a USD 10 authorized credit note against original USD 100. Preserve original bytes and the correction separately; an unapproved draft notes no movement. Verify the cancellation policy result tracks its own scoped evidence; an unavailable owner result stays unresolved.
