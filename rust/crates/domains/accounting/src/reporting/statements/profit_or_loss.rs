//! Profit or loss: revenue, cost of sales and expenses for one scope and basis. Missing mandatory inputs are flagged
//! before any total is given, and a missing cost is never invented.

pub mod builder;
pub mod cost_of_sales;
pub mod expenses;
pub mod revenue;
