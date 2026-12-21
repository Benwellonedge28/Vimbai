<!-- External Collection Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the external collection binding contract for Receivables `collections/escalation`. The pinned owner design declares `src/collections/escalation/external_collection_binding.rs` at line 1391.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Promises and draft arrangements do not equal receipt or recognition. Disputed and protected balances are visible only in authorized scope, never silently re-aged. This boundary records case evidence only, with no automated outreach, collection enforcement or legal determination. Carry external collection binding with the exact named collections / escalation record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
qualified due dates, resolved disputes and human-approved case evidence
   ↓
External Collection Binding evidence boundary
   ↓
account ageing and supervised collection review
~~~

# Scalability

No semantic limit is imposed on eligible external collection binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CaseRestricted`, `UnderDispute`, `ArrangementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OpenItemId`, `DatedTerms`, `CaseRef`, `AsOf`, `DisputeStatus`, `PromiseRef`, `ReviewReceipt`, `Amount`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A debtor promises USD 50 and disputes USD 20 of a USD 100 invoice. Keep USD 100 open with separate promise/dispute labels; no funds, external message or write-off occurs. At the external collection binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Carry external collection binding with the exact named collections / escalation record, original scope and owner status. Compare the independent source result, not an inferred write.
