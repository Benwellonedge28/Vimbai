<!-- Aging Policy; planned design only, no implementation claimed. -->

# Ownership

This file owns the aging policy contract for Invoicing `collections`. The pinned owner design declares `src/collections/aging_policy.rs` at line 1536.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Observation, external settlement, application, updated invoice status and durable posting must track separate evidence. Preserve applied plus unapplied amount and original identity; overpayment is classified separately under approved policy; no collecting or charging. Carry aging policy with the exact named collections record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
qualified observed receipts, actual allocation and independent Accounting evidence
   ↓
Aging Policy
   ↓
invoice subledger and posting review
~~~

# Scalability

No semantic limit is imposed on eligible aging policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `AllocationConflict`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `ReceiptId`, `ApplicationId`, `OperationId`, `Currency`, `Applied`, `Unapplied`, `PostingReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 issued and USD 30 observed: restore original decision after reply loss. Without independently qualified application still USD 100 due; after application USD 70, journal not posted until owner receipt. For the aging policy boundary, assert the named invariant without changing owner state; record missing coverage separately.
