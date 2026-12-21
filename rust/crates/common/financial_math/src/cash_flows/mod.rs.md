<!-- Src Cash Flows interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cash_flow.rs`, `cash_flow_aggregation.rs`, `cash_flow_direction.rs`, `cash_flow_equivalence.rs`, `cash_flow_iterator.rs`, `cash_flow_normalisation.rs`, `cash_flow_series.rs`, `cash_flow_timing.rs`, `cash_flow_validation.rs`, `conditional_cash_flow.rs`, `dated_cash_flow.rs`, `irregular_cash_flow.rs`, `periodic_cash_flow.rs`, `residual_cash_flow.rs`, `terminal_cash_flow.rs`. The pinned owner design declares `src/cash_flows/mod.rs` at line 531.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `cash_flow`, `cash_flow_aggregation`, `cash_flow_direction`, `cash_flow_equivalence`, `cash_flow_iterator`, `cash_flow_normalisation`, `cash_flow_series`, `cash_flow_timing`, `cash_flow_validation`, `conditional_cash_flow`, `dated_cash_flow`, `irregular_cash_flow`, `periodic_cash_flow`, `residual_cash_flow`, `terminal_cash_flow`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `cash_flow.rs`, `cash_flow_aggregation.rs`, `cash_flow_direction.rs`, `cash_flow_equivalence.rs`, `cash_flow_iterator.rs`, `cash_flow_normalisation.rs`, `cash_flow_series.rs`, `cash_flow_timing.rs`, `cash_flow_validation.rs`, `conditional_cash_flow.rs`, `dated_cash_flow.rs`, `irregular_cash_flow.rs`, `periodic_cash_flow.rs`, `residual_cash_flow.rs`, `terminal_cash_flow.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Caller-qualified financial amounts and dates
   ↓
Src Cash Flows interface composition
   ↓
Cashflow mathematical series
~~~

# Scalability

No semantic limit is imposed on valid cash flows records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by unadjusted/adjusted declared schedule role then stable line identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stream validated numeric schedules with bounded memory and preserve stated qualified residual.

# Errors

Use typed MissingSchedule / ScopeMismatch / InvalidTiming / UnreconciledResidual outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `line_id`, `scope`, `date_or_period`, `amount_currency`, `direction`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Amortisation, residual and payment timing (NotRun). For qualified USD100 principal at 0% over three payments to cents with explicitly approved final-adjustment profile, emit USD33.33, USD33.33, USD33.34 and closing principal USD0.00. Preserve exact pre-round schedule separately. Independently test that positive-rate ordinary annuity and annuity due yield different timing results; a holiday changes dates only as explicitly specified. None of these rows indicate money paid or posted. For this module, compare closure over `cash_flow.rs`, `cash_flow_aggregation.rs`, `cash_flow_direction.rs`, `cash_flow_equivalence.rs`, `cash_flow_iterator.rs`, `cash_flow_normalisation.rs`, `cash_flow_series.rs`, `cash_flow_timing.rs`, `cash_flow_validation.rs`, `conditional_cash_flow.rs`, `dated_cash_flow.rs`, `irregular_cash_flow.rs`, `periodic_cash_flow.rs`, `residual_cash_flow.rs`, `terminal_cash_flow.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
