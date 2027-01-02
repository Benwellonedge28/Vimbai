//! The cash flow statement: operating, investing and financing flows by the direct or indirect method, with schedules
//! and a reconciliation to the change in cash. Accounting classifies the flows; it moves no money.

pub mod direct;
pub mod financing;
pub mod indirect;
pub mod investing;
pub mod operating;
pub mod reconciliation;
pub mod schedules;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    Operating,
    Investing,
    Financing,
}
