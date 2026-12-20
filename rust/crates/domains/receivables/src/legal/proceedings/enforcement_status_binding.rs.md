<!-- Enforcement Status Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the enforcement status binding contract for Receivables `legal/proceedings`. The planned target `src/legal/proceedings/enforcement_status_binding.rs` is declared in its pinned owner design, line 1825.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Promises and draft arrangements do not equal receipt or recognition. Disputed and protected balances are visible only in authorized scope, never silently re-aged. This boundary records case evidence only, with no automated outreach, collection enforcement or legal determination. Carry enforcement status binding with the exact named legal / proceedings record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
qualified due dates, resolved disputes and human-approved case evidence
   ↓
Enforcement Status Binding
   ↓
account ageing and supervised collection review
~~~

# Scalability

No semantic limit is imposed on eligible enforcement status binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CaseRestricted`, `UnderDispute`, `ArrangementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OpenItemId`, `DatedTerms`, `CaseRef`, `AsOf`, `DisputeStatus`, `PromiseRef`, `ReviewReceipt`, `Amount`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A debtor promises USD 50 and disputes USD 20 of a USD 100 invoice. Keep USD 100 open with separate promise/dispute labels; no funds, external message or write-off occurs. In the enforcement status binding projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
