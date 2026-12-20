<!-- Receivables original receivable binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the original receivable binding contract for Receivables `bad_debts`. The planned target `src/bad_debts/original_receivable_binding.rs` appears in the pinned master at source line 1721.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money; no communication, payment execution, credit decision, or financial effect.

# Invariants

Keep estimated loss, allowance, approved write-off, extinguishment and recovered cash separately. Use qualified calculation owners and preserve independent authority for assignment. No legal, payment, credit or contract enforcement actions. Carry original receivable binding with the exact named bad debts record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
qualified exposure evidence and approved accounting policies
   ↓
Receivables original receivable binding contract
   ↓
approved impairment, assignment and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible original receivable binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnqualified`, `RecoveryUnverified`, `WriteOffUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExposureId`, `MethodEdition`, `SourceRef`, `OwnerApproval`, `Allowance`, `WriteOffRef`, `RecoveryReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** USD 100 gross and USD 20 allowance are not a USD 20 receipt or write-off. A subsequent verified recovery must attach to its original written-off item and count only once. Verify the original receivable binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
