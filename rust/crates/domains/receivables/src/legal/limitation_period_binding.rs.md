<!-- Limitation Period Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the limitation period binding contract for Receivables `legal`. The pinned owner design declares `src/legal/limitation_period_binding.rs` at line 1817.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Promises and draft arrangements do not equal receipt or recognition. Disputed and protected balances are visible only in authorized scope, never silently re-aged. This boundary records case evidence only, with no automated outreach, collection enforcement or legal determination. Pin limitation period binding with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history.

# Integration

~~~text
qualified due dates, resolved disputes and human-approved case evidence
   ↓
Limitation Period Binding evidence boundary
   ↓
account ageing and supervised collection review
~~~

# Scalability

No semantic limit is imposed on eligible limitation period binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CaseRestricted`, `UnderDispute`, `ArrangementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OpenItemId`, `DatedTerms`, `CaseRef`, `AsOf`, `DisputeStatus`, `PromiseRef`, `ReviewReceipt`, `Amount`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A debtor promises USD 50 and disputes USD 20 of a USD 100 invoice. Keep USD 100 open with separate promise/dispute labels; no funds, external message or write-off occurs. At the limitation period binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Pin limitation period binding with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history. Compare the independent source result, not an inferred write.
