<!-- Src Debt Securities interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `bond_liability.rs`, `convertible_components.rs`, `coupon_obligation.rs`, `debentures.rs`, `instrument_reference.rs`, `notes_payable.rs`, `redemption.rs`. The pinned owner design declares `src/debt/securities/mod.rs` at line 371.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`bond_liability`, `convertible_components`, `coupon_obligation`, `debentures`, `instrument_reference`, `notes_payable`, `redemption`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `bond_liability.rs`, `convertible_components.rs`, `coupon_obligation.rs`, `debentures.rs`, `instrument_reference.rs`, `notes_payable.rs`, `redemption.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized instrument and issuer evidence
   ↓
Src Debt Securities interface composition
   ↓
Liability securities register
~~~

# Scalability

No semantic limit is imposed on valid debt/securities records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by terms revision, contractual due date, then stable component/line ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stream by bounded schedule windows and persist versioned cursor without locking external Calculations or FX calls.

# Errors

Use typed outcomes for UnsupportedConvention / MissingRate / IncompleteSchedule / BasisMismatch. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `instrument_ref`, `tranche_ref`, `term_rev`, `component`, `carrying_basis`, `currency`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Schedules and precise currency exposures (NotRun). Test a USD1,000 term loan whose approved principal installments are USD150, USD250 and USD600 on irregular dates. Preserve terms, their exact sum and prior editions; legacy monthly Treasury response remains unchanged. Add ZWG500: report separate denominated exposures without approved FX. A qualified reporting-currency conversion may use only a valid explicit rate/basis; missing or stale returns unavailable, not 1. For this module, compare closure over `bond_liability.rs`, `convertible_components.rs`, `coupon_obligation.rs`, `debentures.rs`, `instrument_reference.rs`, `notes_payable.rs`, `redemption.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
