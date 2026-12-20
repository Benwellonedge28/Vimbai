<!-- Src Schedules module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named schedules module interfaces, including `amortization_schedule.rs`, `calendar_reference.rs`, `contractual_cash_flows.rs`, `frequency_reference.rs`, `incremental_generation.rs`, `interest_schedule.rs`, `irregular_payments.rs`, `maturity_schedule.rs`, `payment_holidays.rs`, `reconciliation.rs`, `schedule_contract.rs`, `schedule_generation.rs`, `schedule_revision.rs`. The pinned owner design declares `src/schedules/mod.rs` at line 412.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared sibling contracts (`amortization_schedule`, `calendar_reference`, `contractual_cash_flows`, `frequency_reference`, `incremental_generation`, `interest_schedule`, `irregular_payments`, `maturity_schedule`, `payment_holidays`, `reconciliation`, `schedule_contract`, `schedule_generation`, `schedule_revision`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Expose each previously verified child interface only in its declared role: `amortization_schedule.rs`, `calendar_reference.rs`, `contractual_cash_flows.rs`, `frequency_reference.rs`, `incremental_generation.rs`, `interest_schedule.rs`, `irregular_payments.rs`, `maturity_schedule.rs`, `payment_holidays.rs`, `reconciliation.rs`, `schedule_contract.rs`, `schedule_generation.rs`, `schedule_revision.rs`. Importing the group dispatches no work.

# Integration

~~~text
Versioned terms and Calculation results
   ↓
Src Schedules module boundary
   ↓
Liability schedule register
~~~

# Scalability

No semantic limit is imposed on valid schedules records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by terms revision, contractual due date, then stable component/line ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stream by bounded schedule windows and persist versioned cursor without locking external Calculations or FX calls.

# Errors

Use typed outcomes for UnsupportedConvention / MissingRate / IncompleteSchedule / BasisMismatch. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `schedule_id`, `revision`, `calendar_rev`, `due_at`, `component`, `amount`, `currency`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Schedules and precise currency exposures (NotRun). Test a USD1,000 term loan whose approved principal installments are USD150, USD250 and USD600 on irregular dates. Preserve terms, their exact sum and prior editions; legacy monthly Treasury response remains unchanged. Add ZWG500: report separate denominated exposures without approved FX. A qualified reporting-currency conversion may use only a valid explicit rate/basis; missing or stale returns unavailable, not 1. In a synthetic composition fixture, import each previously qualified child (`amortization_schedule.rs`, `calendar_reference.rs`, `contractual_cash_flows.rs`, `frequency_reference.rs`, `incremental_generation.rs`, `interest_schedule.rs`, `irregular_payments.rs`, `maturity_schedule.rs`, `payment_holidays.rs`, `reconciliation.rs`, `schedule_contract.rs`, `schedule_generation.rs`, `schedule_revision.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
