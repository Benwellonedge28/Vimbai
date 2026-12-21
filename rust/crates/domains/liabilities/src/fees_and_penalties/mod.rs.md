<!-- Src Fees And Penalties interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation.rs`, `commitment_fees.rs`, `fee_terms.rs`, `late_payment_penalties.rs`, `origination_fees.rs`, `prepayment_fees.rs`, `waiver.rs`. The pinned owner design declares `src/fees_and_penalties/mod.rs` at line 632.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`allocation`, `commitment_fees`, `fee_terms`, `late_payment_penalties`, `origination_fees`, `prepayment_fees`, `waiver`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `allocation.rs`, `commitment_fees.rs`, `fee_terms.rs`, `late_payment_penalties.rs`, `origination_fees.rs`, `prepayment_fees.rs`, `waiver.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized fee terms and assessment
   ↓
Src Fees And Penalties interface composition
   ↓
Liability component register
~~~

# Scalability

No semantic limit is imposed on valid fees and penalties records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by terms revision, contractual due date, then stable component/line ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stream by bounded schedule windows and persist versioned cursor without locking external Calculations or FX calls.

# Errors

Use typed outcomes for UnsupportedConvention / MissingRate / IncompleteSchedule / BasisMismatch. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `obligation_ref`, `fee_ref`, `fee_kind`, `terms_rev`, `amount`, `currency`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Schedules and precise currency exposures (NotRun). Test a USD1,000 term loan whose approved principal installments are USD150, USD250 and USD600 on irregular dates. Preserve terms, their exact sum and prior editions; legacy monthly Treasury response remains unchanged. Add ZWG500: report separate denominated exposures without approved FX. A qualified reporting-currency conversion may use only a valid explicit rate/basis; missing or stale returns unavailable, not 1. For this module, compare closure over `allocation.rs`, `commitment_fees.rs`, `fee_terms.rs`, `late_payment_penalties.rs`, `origination_fees.rs`, `prepayment_fees.rs`, `waiver.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
