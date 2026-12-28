#![forbid(unsafe_code)]
//! Payroll services.
//!
//! * *benefits-admin-service* ([`benefits`]): the benefit plans a Book offers, who is enrolled in them, and the leave
//!   each person has accrued.
//! * *pay runs* ([`payroll_runs`]): who is paid for a month, what is taken off, and what each person takes home, kept from
//!   draft to posted.
//!
//! The service keeps its records on the store, scoped to the caller and the Book, and is safe Rust by construction.

pub mod benefits;
pub mod payroll_runs;
