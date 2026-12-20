<!-- Disputes / contractual dispute; planned design only, no implementation claimed. -->

# Ownership

This file owns the contractual dispute contract for Receivables `disputes/classifications`. The planned target `src/disputes/classifications/contractual_dispute.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 1496.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money. No protected action is initiated by this companion.

# Invariants

Promises and draft arrangements do not equal receipt or recognition. Disputed and protected balances are visible only in authorized scope, never silently re-aged. This boundary records case evidence only, with no automated outreach, collection enforcement or legal determination. Carry contractual dispute with the exact named disputes / classifications record, original scope and owner status. Do not infer commitment, authority or verified cash from a label. An observation remains unapplied until qualified by its owner; a promise, dispute or equal total cannot reduce the verified open amount. No funds movement here.

# Integration

~~~text
qualified due dates, resolved disputes and human-approved case evidence
   ↓
Disputes / contractual dispute
   ↓
account ageing and supervised collection review
~~~

# Scalability

No semantic limit is imposed on eligible contractual dispute work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CaseRestricted`, `UnderDispute`, `ArrangementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OpenItemId`, `DatedTerms`, `CaseRef`, `AsOf`, `DisputeStatus`, `PromiseRef`, `ReviewReceipt`, `Amount`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Carry contractual dispute with the exact named disputes / classifications record, original scope and owner status. The latter must retain prior qualified state and cannot grant authority. Change the reviewed payload revision alone; a stale qualification does not issue, apply, settle or post anything.
