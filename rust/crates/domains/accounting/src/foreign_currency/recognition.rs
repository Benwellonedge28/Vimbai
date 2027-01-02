//! Initial recognition of foreign currency items, routed by whether the item is monetary and by the approved basis. The
//! original currency is kept either way.

pub mod initial;
pub mod monetary_items;
pub mod nonmonetary_items;
