<!-- Src Maturity interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `callable_obligations.rs`, `contractual_maturity.rs`, `current_portion.rs`, `due_dates.rs`, `expected_maturity.rs`, `maturity_buckets.rs`, `maturity_profile.rs`. The pinned owner design declares `src/maturity/mod.rs` at line 702.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`callable_obligations`, `contractual_maturity`, `current_portion`, `due_dates`, `expected_maturity`, `maturity_buckets`, `maturity_profile`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `callable_obligations.rs`, `contractual_maturity.rs`, `current_portion.rs`, `due_dates.rs`, `expected_maturity.rs`, `maturity_buckets.rs`, `maturity_profile.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved term and reporting policy
   ↓
Src Maturity interface composition
   ↓
Liability maturity projection
~~~

# Scalability

No semantic limit is imposed on valid maturity records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by terms revision, contractual due date, then stable component/line ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stream by bounded schedule windows and persist versioned cursor without locking external Calculations or FX calls.

# Errors

Use typed outcomes for UnsupportedConvention / MissingRate / IncompleteSchedule / BasisMismatch. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `obligation_ref`, `as_of`, `due_at`, `date_basis`, `bucket`, `amount`, `currency`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Schedules and precise currency exposures (NotRun). Test a USD1,000 term loan whose approved principal installments are USD150, USD250 and USD600 on irregular dates. Preserve terms, their exact sum and prior editions; legacy monthly Treasury response remains unchanged. Add ZWG500: report separate denominated exposures without approved FX. A qualified reporting-currency conversion may use only a valid explicit rate/basis; missing or stale returns unavailable, not 1. For this module, compare closure over `callable_obligations.rs`, `contractual_maturity.rs`, `current_portion.rs`, `due_dates.rs`, `expected_maturity.rs`, `maturity_buckets.rs`, `maturity_profile.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
