<!-- Src Disputes Classifications module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classifications module interfaces, including `contractual_dispute.rs`, `identity_dispute.rs`, `invoice_dispute.rs`, `payment_dispute.rs`, `pricing_dispute.rs`, `quantity_dispute.rs`, `service_dispute.rs`. The pinned owner design declares `src/disputes/classifications/mod.rs` at line 1489.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Promises and draft arrangements do not equal receipt or recognition. Disputed and protected balances are visible only in authorized scope, never silently re-aged. This boundary records case evidence only, with no automated outreach, collection enforcement or legal determination. Expose declared child interfaces: `contractual_dispute.rs`, `identity_dispute.rs`, `invoice_dispute.rs`, `payment_dispute.rs`, `pricing_dispute.rs`, `quantity_dispute.rs`, `service_dispute.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `contractual_dispute.rs`, `identity_dispute.rs`, `invoice_dispute.rs`, `payment_dispute.rs`, `pricing_dispute.rs`, `quantity_dispute.rs`, `service_dispute.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified due dates, resolved disputes and human-approved case evidence
   ↓
Src Disputes Classifications module boundary
   ↓
account ageing and supervised collection review
~~~

# Scalability

No semantic limit is imposed on eligible disputes / classifications module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CaseRestricted`, `UnderDispute`, `ArrangementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OpenItemId`, `DatedTerms`, `CaseRef`, `AsOf`, `DisputeStatus`, `PromiseRef`, `ReviewReceipt`, `Amount`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A debtor promises USD 50 and disputes USD 20 of a USD 100 invoice. Keep USD 100 open with separate promise/dispute labels; no funds, external message or write-off occurs. In a synthetic composition fixture, import each previously qualified child (`contractual_dispute.rs`, `identity_dispute.rs`, `invoice_dispute.rs`, `payment_dispute.rs`, `pricing_dispute.rs`, `quantity_dispute.rs`, `service_dispute.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
