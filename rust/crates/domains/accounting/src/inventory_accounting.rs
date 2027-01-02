//! Inventory accounting: the accounting treatment of inventory movements that the stock owner has confirmed. This module
//! is not the authority on stock. Three units received at USD 10 each, two accepted and one quarantined, give USD 20 of
//! inventory; a profit asked for before the issue cost is known leaves that cost unknown.

pub mod acquisition_cost;
pub mod conversion_cost;
pub mod cost_assignment;
pub mod cost_of_sales;
pub mod losses;
pub mod recognition;
pub mod reconciliation;
pub mod returns;
pub mod stock_adjustments;
pub mod valuation;
