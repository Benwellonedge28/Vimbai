#![forbid(unsafe_code)]
//! What a business owns for years: how it is written off, valued again, and sold.
//!
//! Services here: depreciation-service, amortization-service, revaluation-model-service and goodwill-service. The values of
//! stock, inventory-valuation-service and net-realizable-value-service, are in `calculations/performance_measures`.
//!
//! Investment property (IAS 40), biological assets (IAS 41) and fixed asset
//! disposals live here too, so every asset question the platform answers is in
//! one crate.
//!
//! Record-owning services whose records are on the store, answered from here:
//!
//! * `fixed-assets-register-service` and `fixed-assets-schedule-service` - the one `:FixedAsset`
//!   register, its depreciation entries, disposals and scheduled summaries.
//! * `intangible-assets-service` - intangibles and their amortisation entries.
//! * `revaluation-reserve-service` - revaluations, their utilisation and the running reserve.
//! * `disposal-group-service` - IFRS 5 disposal groups, their assets and impairment tests.
//! * `lease-termination-service` - lease exits, their settlements, approval and completion.
//!
//! Also answered from here: `investment-property-service`, `biological-assets-service` and
//! `disposal-account-service`.

pub mod amortization;
pub mod asset_schedule;
pub mod biological_assets;
pub mod depreciation;
pub mod disposal_account;
pub mod disposal_groups;
pub mod fixed_assets;
pub mod fixed_assets_register;
pub mod goodwill;
pub mod intangible_assets;
pub mod investment_property;
pub mod lease_termination;
pub mod revaluation;
pub mod revaluation_reserve;

pub use amortization::amortization_from_json;
pub use asset_schedule::{
    generate_schedule, list_with_count as list_register_with_count, summary as schedule_summary,
    update_asset as update_registered_asset,
};
pub use biological_assets::{
    biological_classify_from_json, disclosure_from_json as biological_disclosure_from_json,
    level1_from_json, level2_from_json, level3_from_json, measure_from_json,
};
pub use depreciation::{depreciation_batch_from_json, depreciation_method_from_json};
pub use disposal_account::{
    calculate_asset_disposal, calculate_from_json as disposal_calculate_from_json, post_disposal,
    post_from_json as disposal_post_from_json, DisposalEntry, DisposalJournal, DisposalRequest,
    JournalLine,
};
pub use disposal_groups::{
    add_asset as add_disposal_asset, create_group as create_disposal_group,
    get_group as get_disposal_group, impairment_test as disposal_impairment_test,
    list_assets as list_disposal_assets, list_groups as list_disposal_groups,
    update_status as update_disposal_status,
};
pub use fixed_assets::analyze_fixed_assets_from_json;
pub use fixed_assets_register::{
    create_asset, depreciate, dispose as dispose_registered_asset, get_asset, list_assets,
    list_entries, summary as asset_register_summary, CATEGORIES,
};
pub use goodwill::impairment_test_from_json;
pub use intangible_assets::{
    amortize, create_asset as create_intangible, get_asset as get_intangible,
    list_assets as list_intangibles, list_entries as list_amortization_entries,
    TYPES as INTANGIBLE_TYPES,
};

pub use investment_property::{
    cost_model_from_json, disclosure_from_json, fair_value_model_from_json, transfer_from_json,
    yields_from_json,
};
pub use lease_termination::{
    approve as approve_termination, calculate_settlement, complete as complete_termination,
    create_termination, get_termination, list_terminations,
};
pub use revaluation::{
    depreciation_after_from_json, impairment_after_from_json, indexation_from_json, revaluation,
    revalue_from_json, surplus_from_json, AssetBook, DepreciationAdjustment, Revaluation,
    RevaluationAsset, RevaluationRow,
};
pub use revaluation_reserve::{
    cumulative as cumulative_revaluation, list_revaluations, record_revaluation,
    record_utilization as record_revaluation_utilization, summary as revaluation_summary,
};
