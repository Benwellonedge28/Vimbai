<!-- Payment terms / amendment history; planned design only, no implementation claimed. -->

# Ownership

This file owns the amendment history contract for Payables `payment_terms/amendments`. The planned target `src/payment_terms/amendments/amendment_history.rs` appears in the [pinned master](../../../PAYABLES-DESIGN.md) at source line 1021.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants. No protected action is initiated by this companion.

# Invariants

Append immutable correction against original; do not overwrite issued bill, assume tax applicability or infer actual refund or penalty. Hold/dispute affects eligibility under policy, not a fictional reduction. Preserve date/currency and versioned treatment. Pin amendment history with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history. Keep submitted, matched, approved and applied evidence distinct; a matching or approval status alone neither moves funds nor posts a ledger effect.

# Integration

~~~text
original issued document and independently approved changes
   ↓
Payment terms / amendment history
   ↓
reviewed corrections and contractual timing
~~~

# Scalability

No semantic limit is imposed on eligible amendment history work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AdjustmentUnapproved`, `OriginalMissing`, `EffectiveDateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `OriginalSourceRef`, `Revision`, `AdjustmentRef`, `Amount`, `Currency`, `EffectivePeriod`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Pin amendment history with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history. The latter must retain prior qualified state and cannot grant authority. Use the same amount with a different Book, source edition or scoped counterparty as the adjacent rejection case.
