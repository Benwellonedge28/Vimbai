#![forbid(unsafe_code)]
//! Payroll sums: what is taken from pay, what the employer adds, and the journal that books it.
//!
//! The other sums that used to be here had second copies elsewhere, and now have one home each:
//!
//! * partners' profits, buyouts and goodwill, and pension plans: `vimbai_group_accounting`;
//! * earnings per share: `vimbai_ratios_statements`;
//! * partners who join, leave or die, revaluation and winding up: the partnerships domain;
//! * bonus and rights issues, dividends, share classes and share issues: the equity domain.

pub mod payroll;
pub mod payroll_accounting;
