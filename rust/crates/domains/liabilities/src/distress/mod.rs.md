<!-- Src Distress interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acceleration.rs`, `arrears.rs`, `default_status.rs`, `disputed_obligation.rs`, `forbearance.rs`, `insolvency_reference.rs`, `moratorium.rs`, `resolution.rs`. The pinned owner design declares `src/distress/mod.rs` at line 657.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`acceleration`, `arrears`, `default_status`, `disputed_obligation`, `forbearance`, `insolvency_reference`, `moratorium`, `resolution`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `acceleration.rs`, `arrears.rs`, `default_status.rs`, `disputed_obligation.rs`, `forbearance.rs`, `insolvency_reference.rs`, `moratorium.rs`, `resolution.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Owner-verified contract and payment events
   ↓
Src Distress interface composition
   ↓
Liability distressed status
~~~

# Scalability

No semantic limit is imposed on valid distress records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by original scoped operation, effective component date and approved allocation line. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Persist local intent and result independently from owners. Resume interrupted work by original scoped operation, with no external call while holding a write lock.

# Errors

Use typed outcomes for PartialAllocation / OutcomeUnknown / ScopeMismatch / UnsupportedSettlement. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `obligation_ref`, `trigger_ref`, `event_at`, `affected_amount`, `currency`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Settlement and lost reply (NotRun). For USD1,000 principal plus USD70 separate eligible charges, observe actual USD240 paid. Before allocation the liability component outcome remains unapplied. Approved allocation of USD200 principal and USD40 eligible charges yields USD800 and USD30 remaining respectively. Replaying original receipt after a lost reply applies no second effect; replacing its currency/recipient conflicts. Ledger posting remains unconfirmed until its original receipt is matched. For this module, compare closure over `acceleration.rs`, `arrears.rs`, `default_status.rs`, `disputed_obligation.rs`, `forbearance.rs`, `insolvency_reference.rs`, `moratorium.rs`, `resolution.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
