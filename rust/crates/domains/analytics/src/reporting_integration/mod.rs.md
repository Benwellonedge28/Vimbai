<!-- Src Reporting Integration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reporting integration module interfaces, including `analytical_dataset_contract.rs`, `analytical_table.rs`, `chart_dataset.rs`, `comparative_dataset.rs`, `dashboard_data_request.rs`, `dashboard_data_result.rs`, `drill_through_contract.rs`, `forecast_dataset.rs`, `metric_card_data.rs`, `presentation_metadata.rs`, `report_snapshot_reference.rs`, `scorecard_dataset.rs`. The pinned owner design declares `src/reporting_integration/mod.rs` at line 2698.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Analytics supplies a read-only dataset and provenance. Reporting owns layout and issue state; confirmed delivery needs independently accepted evidence. A rendered table cannot upgrade result completeness. Expose these mapped children: `analytical_dataset_contract.rs`, `analytical_table.rs`, `chart_dataset.rs`, `comparative_dataset.rs`, `dashboard_data_request.rs`, `dashboard_data_result.rs`, `drill_through_contract.rs`, `forecast_dataset.rs`, `metric_card_data.rs`, `presentation_metadata.rs`, `report_snapshot_reference.rs`, `scorecard_dataset.rs`. Module import does not execute work. Expose each previously verified child interface only in its declared role: `analytical_dataset_contract.rs`, `analytical_table.rs`, `chart_dataset.rs`, `comparative_dataset.rs`, `dashboard_data_request.rs`, `dashboard_data_result.rs`, `drill_through_contract.rs`, `forecast_dataset.rs`, `metric_card_data.rs`, `presentation_metadata.rs`, `report_snapshot_reference.rs`, `scorecard_dataset.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified analytical results and scope proofs
   ↓
Src Reporting Integration module boundary
   ↓
Reporting publication workflows
~~~

# Scalability

No semantic limit is imposed on eligible reporting integration module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `IncompleteDataset`, `EditionMismatch`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `ResultId`, `PublicationEdition`, `SnapshotId`, `Scope`, `Completeness`, `DatasetRefs`, `DeliveryEvidence`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Render a partial aggregate and retain its visible limitation. A later approved export is recorded separately; no receiver acceptance can be inferred from creation or dispatch. In a synthetic composition fixture, import each previously qualified child (`analytical_dataset_contract.rs`, `analytical_table.rs`, `chart_dataset.rs`, `comparative_dataset.rs`, `dashboard_data_request.rs`, `dashboard_data_result.rs`, `drill_through_contract.rs`, `forecast_dataset.rs`, `metric_card_data.rs`, `presentation_metadata.rs`, `report_snapshot_reference.rs`, `scorecard_dataset.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
