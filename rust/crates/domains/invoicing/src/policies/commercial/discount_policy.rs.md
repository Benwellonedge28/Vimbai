<!-- Policies / discount policy; planned design only, no implementation claimed. -->

# Ownership

This file owns the discount policy contract for Invoicing `policies/commercial`. The planned target `src/policies/commercial/discount_policy.rs` appears in the [pinned master](../../../INVOICING-DESIGN.md) at source line 2073.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants. No protected action is initiated by this companion.

# Invariants

Corrections, credit notes and debit notes never rewrite the issued edition. Require current approval, original scope and evidence; disputes and signals do not prove fraud or authorize automatic changes, charges or contact. Carry discount policy with the exact named policies / commercial record, original scope and owner status. Do not infer commitment, authority or verified cash from a label. A candidate invoice, qualified issuance, verified application and a durable posting receipt are separate evidence states. No settlement or external dispatch here.

# Integration

~~~text
issued original and reviewed correction/approval inputs
   ↓
Policies / discount policy
   ↓
qualified correction and dispute review
~~~

# Scalability

No semantic limit is imposed on eligible discount policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OriginalMissing`, `ApprovalStale`, `CorrectionUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `OriginalEdition`, `CorrectionId`, `AuthorityRef`, `Currency`, `ExactDelta`, `SourceEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Carry discount policy with the exact named policies / commercial record, original scope and owner status. The latter must retain prior qualified state and cannot grant authority. Replace only the quoted or rule edition and keep the reported amount equal; the new approval cannot be inherited and past issued amounts remain unchanged.
