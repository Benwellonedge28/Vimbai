<!-- Liabilities settlement reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the settlement reconciliation contract in Liabilities `reconciliation`. Planned Rust target: `src/reconciliation/settlement_reconciliation.rs`; repository design at pinned line 806. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome; no external dispatch, physical control, or financial effect.

# Invariants

Verify independent observation, accept allocation and durable posting individually, including residual. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

~~~text
Independent liability, payment and financial owners
   ↓
Liabilities settlement reconciliation contract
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

**Proposed; NotRun.** **Settlement and lost reply (NotRun).** For USD1,000 principal plus USD70 separate eligible charges, observe actual USD240 paid. Before allocation the liability component outcome remains unapplied. Approved allocation of USD200 principal and USD40 eligible charges yields USD800 and USD30 remaining respectively. Replaying original receipt after a lost reply applies no second effect; replacing its currency/recipient conflicts. Ledger posting remains unconfirmed until its original receipt is matched. Verify the settlement reconciliation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
