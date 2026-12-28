//! Consolidation, under the path this crate has always offered it.
//!
//! The one place for it is `vimbai_group_accounting`. A second copy of the arithmetic used to be here, with made-up figures
//! for the parent and for anything a subsidiary did not send.

pub use vimbai_group_accounting::consolidation::{
    consolidate, consolidate_statement_from_json, ConsolidationRequest, ConsolidationResult,
    IntercompanyTransaction, ParentFinancials, SubsidiaryFinancials,
};
pub use vimbai_group_accounting::consolidation_views::{
    currency_translation, eliminations, goodwill_on_acquisition, nci, validate,
};
