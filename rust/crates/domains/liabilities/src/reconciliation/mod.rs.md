<!-- Src Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `correction_proposal.rs`, `counterparty_reconciliation.rs`, `debt_reconciliation.rs`, `discrepancy.rs`, `interest_reconciliation.rs`, `payable_reconciliation.rs`, `register_to_ledger.rs`, `schedule_reconciliation.rs`, `settlement_reconciliation.rs`. The pinned owner design declares `src/reconciliation/mod.rs` at line 803.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared sibling contracts (`correction_proposal`, `counterparty_reconciliation`, `debt_reconciliation`, `discrepancy`, `interest_reconciliation`, `payable_reconciliation`, `register_to_ledger`, `schedule_reconciliation`, `settlement_reconciliation`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Expose each previously verified child interface only in its declared role: `correction_proposal.rs`, `counterparty_reconciliation.rs`, `debt_reconciliation.rs`, `discrepancy.rs`, `interest_reconciliation.rs`, `payable_reconciliation.rs`, `register_to_ledger.rs`, `schedule_reconciliation.rs`, `settlement_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
Independent liability, payment and financial owners
   ↓
Src Reconciliation module boundary
   ↓
Liability discrepancy log
~~~

# Scalability

No semantic limit is imposed on valid reconciliation records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by original scoped operation, effective component date and approved allocation line. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Persist local intent and result independently from owners. Resume interrupted work by original scoped operation, with no external call while holding a write lock.

# Errors

Use typed outcomes for PartialAllocation / OutcomeUnknown / ScopeMismatch / UnsupportedSettlement. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `case_id`, `scope`, `source_refs`, `amount`, `currency`, `reason`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Settlement and lost reply (NotRun). For USD1,000 principal plus USD70 separate eligible charges, observe actual USD240 paid. Before allocation the liability component outcome remains unapplied. Approved allocation of USD200 principal and USD40 eligible charges yields USD800 and USD30 remaining respectively. Replaying original receipt after a lost reply applies no second effect; replacing its currency/recipient conflicts. Ledger posting remains unconfirmed until its original receipt is matched. In a synthetic composition fixture, import each previously qualified child (`correction_proposal.rs`, `counterparty_reconciliation.rs`, `debt_reconciliation.rs`, `discrepancy.rs`, `interest_reconciliation.rs`, `payable_reconciliation.rs`, `register_to_ledger.rs`, `schedule_reconciliation.rs`, `settlement_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
