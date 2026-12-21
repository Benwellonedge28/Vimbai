<!-- Src Effective Interest interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `carrying_amount_rollforward.rs`, `discount_amortisation.rs`, `effective_interest_rate.rs`, `effective_interest_schedule.rs`, `effective_interest_solver.rs`, `effective_interest_validation.rs`, `fee_cash_flow.rs`, `initial_amount.rs`, `premium_amortisation.rs`, `revised_cash_flows.rs`, `transaction_cost_input.rs`. The pinned owner design declares `src/effective_interest/mod.rs` at line 619.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `carrying_amount_rollforward`, `discount_amortisation`, `effective_interest_rate`, `effective_interest_schedule`, `effective_interest_solver`, `effective_interest_validation`, `fee_cash_flow`, `initial_amount`, `premium_amortisation`, `revised_cash_flows`, `transaction_cost_input`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `carrying_amount_rollforward.rs`, `discount_amortisation.rs`, `effective_interest_rate.rs`, `effective_interest_schedule.rs`, `effective_interest_solver.rs`, `effective_interest_validation.rs`, `fee_cash_flow.rs`, `initial_amount.rs`, `premium_amortisation.rs`, `revised_cash_flows.rs`, `transaction_cost_input.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified initial amounts and cashflows
   ↓
Src Effective Interest interface composition
   ↓
Effective interest mathematical schedules
~~~

# Scalability

No semantic limit is imposed on valid effective interest records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by unadjusted/adjusted declared schedule role then stable line identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stream validated numeric schedules with bounded memory and preserve stated qualified residual.

# Errors

Use typed MissingSchedule / ScopeMismatch / InvalidTiming / UnreconciledResidual outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `instrument_ref`, `flow_ref`, `method`, `period`, `amount_currency`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Amortisation, residual and payment timing (NotRun). For qualified USD100 principal at 0% over three payments to cents with explicitly approved final-adjustment profile, emit USD33.33, USD33.33, USD33.34 and closing principal USD0.00. Preserve exact pre-round schedule separately. Independently test that positive-rate ordinary annuity and annuity due yield different timing results; a holiday changes dates only as explicitly specified. None of these rows indicate money paid or posted. For this module, compare closure over `carrying_amount_rollforward.rs`, `discount_amortisation.rs`, `effective_interest_rate.rs`, `effective_interest_schedule.rs`, `effective_interest_solver.rs`, `effective_interest_validation.rs`, `fee_cash_flow.rs`, `initial_amount.rs`, `premium_amortisation.rs`, `revised_cash_flows.rs`, `transaction_cost_input.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
