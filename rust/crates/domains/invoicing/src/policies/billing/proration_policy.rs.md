<!-- Policies / proration policy; planned design only, no implementation claimed. -->

# Ownership

This file owns the proration policy contract for Invoicing `policies/billing`. The planned target `src/policies/billing/proration_policy.rs` appears in the [pinned master](../../../INVOICING-DESIGN.md) at source line 2088.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants. No protected action is initiated by this companion.

# Invariants

Corrections, credit notes and debit notes never rewrite the issued edition. Require current approval, original scope and evidence; disputes and signals do not prove fraud or authorize automatic changes, charges or contact. For proration policy, preserve exact numeric value, named basis and required currency pair. Unknown, undefined and known zero are different states. A candidate invoice, qualified issuance, verified application and a durable posting receipt are separate evidence states. No settlement or external dispatch here.

# Integration

~~~text
issued original and reviewed correction/approval inputs
   ↓
Policies / proration policy
   ↓
qualified correction and dispute review
~~~

# Scalability

No semantic limit is imposed on eligible proration policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OriginalMissing`, `ApprovalStale`, `CorrectionUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `OriginalEdition`, `CorrectionId`, `AuthorityRef`, `Currency`, `ExactDelta`, `SourceEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For proration policy, preserve exact numeric value, named basis and required currency pair. The latter must retain prior qualified state and cannot grant authority. Use the same amount with a different Book, source edition or scoped counterparty as the adjacent rejection case.
