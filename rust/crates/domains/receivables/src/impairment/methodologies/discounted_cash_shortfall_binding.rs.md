<!-- Receivables discounted cash shortfall binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the discounted cash shortfall binding contract for Receivables `impairment/methodologies`. The planned target `src/impairment/methodologies/discounted_cash_shortfall_binding.rs` appears in the pinned master at source line 1191.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money; no communication, payment execution, credit decision, or financial effect.

# Invariants

Keep estimated loss, allowance, approved write-off, extinguishment and recovered cash separately. Use qualified calculation owners and preserve independent authority for assignment. No legal, payment, credit or contract enforcement actions. Publish discounted cash shortfall binding with currency, basis and availability evidence. An unapplied receipt, expected payment or internally booked value is not an applied reduction.

# Integration

~~~text
qualified exposure evidence and approved accounting policies
   ↓
Receivables discounted cash shortfall binding contract
   ↓
approved impairment, assignment and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible discounted cash shortfall binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnqualified`, `RecoveryUnverified`, `WriteOffUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExposureId`, `MethodEdition`, `SourceRef`, `OwnerApproval`, `Allowance`, `WriteOffRef`, `RecoveryReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** USD 100 gross and USD 20 allowance are not a USD 20 receipt or write-off. A subsequent verified recovery must attach to its original written-off item and count only once. Verify the discounted cash shortfall binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
