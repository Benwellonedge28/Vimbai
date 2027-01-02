//! Payroll accounting: consumes approved payroll facts. It does not calculate pay, keep the workforce or pay anyone. An
//! approved run of 24 hours at USD 10 stays USD 240 when 26 hours are approved after the period closes; the extra USD 20
//! is a separate adjustment, and settlement is not claimed for either.

pub mod accrued_remuneration;
pub mod adjustments;
pub mod cost_allocation;
pub mod deductions;
pub mod employee_benefits;
pub mod employer_contributions;
pub mod gross_remuneration;
pub mod payroll_fact;
pub mod payroll_liabilities;
pub mod reconciliation;
pub mod settlement;
