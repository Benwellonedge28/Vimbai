<!-- Src Planning module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named planning module interfaces, including `capital_expenditure_inputs.rs`, `forecast_inputs.rs`, `lifecycle_cost_inputs.rs`, `remaining_useful_life.rs`, `replacement_requirements.rs`, `scenario_measurement.rs`. The pinned owner design declares `src/planning/mod.rs` at line 718.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Physical transfer, maintenance status, sale, verified proceeds and derecognition are independently evidenced. Inventory ownership remains separate. Expose the mapped local interfaces: `capital_expenditure_inputs.rs`, `forecast_inputs.rs`, `lifecycle_cost_inputs.rs`, `remaining_useful_life.rs`, `replacement_requirements.rs`, `scenario_measurement.rs`. Importing the module commits nothing and changes no authority. Expose each previously verified child interface only in its declared role: `capital_expenditure_inputs.rs`, `forecast_inputs.rs`, `lifecycle_cost_inputs.rs`, `remaining_useful_life.rs`, `replacement_requirements.rs`, `scenario_measurement.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized physical action and owner handoff evidence
   ↓
Src Planning module boundary
   ↓
asset status and disposition reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible planning module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PhysicalEventUnverified`, `ExitUnqualified`, `ProceedsUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_id`, `estate_ref`, `physical_event_ref`, `settlement_ref`, `disposal_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An asset is retired and a USD300 quote exists, but no receipt or Accounting decision; mark retired while settlement and derecognition remain unconfirmed. In a synthetic composition fixture, import each previously qualified child (`capital_expenditure_inputs.rs`, `forecast_inputs.rs`, `lifecycle_cost_inputs.rs`, `remaining_useful_life.rs`, `replacement_requirements.rs`, `scenario_measurement.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
