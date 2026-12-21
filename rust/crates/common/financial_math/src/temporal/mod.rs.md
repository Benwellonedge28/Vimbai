<!-- Src Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src temporal module surface and declared child composition, including `accrual_interval.rs`, `calculation_date.rs`, `day_count_reference.rs`, `financial_time.rs`, `irregular_period.rs`, `period_reference.rs`, `reference_date.rs`, `schedule_reference.rs`, `temporal_validation.rs`, `year_fraction_reference.rs`. The pinned owner design declares `src/temporal/mod.rs` at line 458.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `accrual_interval`, `calculation_date`, `day_count_reference`, `financial_time`, `irregular_period`, `payment_timing`, `period_reference`, `reference_date`, `schedule_reference`, `temporal_validation`, `year_fraction_reference`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Keep the previously verified interfaces `accrual_interval.rs`, `calculation_date.rs`, `day_count_reference.rs`, `financial_time.rs`, `irregular_period.rs`, `period_reference.rs`, `reference_date.rs`, `schedule_reference.rs`, `temporal_validation.rs`, `year_fraction_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Pinned Calendar terms and approved contract schedules
   ↓
Src Temporal composition boundary
   ↓
Financial time inputs
~~~

# Scalability

No semantic limit is imposed on valid temporal records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified method and precision edition, typed operand and original input position. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use exact Common numeric values and checked math; never make network or clock calls for pure math.

# Errors

Use typed MissingOperand / IncompatibleUnit / PrecisionUnsupported / Overflow outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `calendar_ref`, `edition`, `start`, `end`, `day_count`, `basis`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Exact operands and time conventions (NotRun). 100 basis points encode exactly as fraction 1/100. Distinguish a missing rate from explicit zero and distinguish Common Money USD10 from ZWG10. Exact date comparison uses pinned Calendar basis: absent day-count convention cannot silently become a month or a 365-day year. Unsupported intermediate precision returns typed PrecisionUnsupported and never publishes a rounded result as exact. Exercise the composition with the verified neighboring interfaces `accrual_interval.rs`, `calculation_date.rs`, `day_count_reference.rs`, `financial_time.rs`, `irregular_period.rs`, `period_reference.rs`, `reference_date.rs`, `schedule_reference.rs`, `temporal_validation.rs`, `year_fraction_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
