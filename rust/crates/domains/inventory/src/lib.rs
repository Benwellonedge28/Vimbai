//! Stock by quantity: what there is, what came in and what went out, in whatever unit it is bought or sold in.
//!
//! It is the `inventory-service` of the catalogue. No figure here is money. What stock is worth and what a sale cost is decided by other parts, from their own evidence.

#![forbid(unsafe_code)]

pub mod items;
pub mod measurements;
pub mod movements;
pub mod stock;
