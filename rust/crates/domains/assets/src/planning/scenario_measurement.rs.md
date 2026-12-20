<!-- Assets scenario measurement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the scenario measurement contract for Assets `planning`. The planned target `src/planning/scenario_measurement.rs` appears in the pinned master at source line 723.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting; no external dispatch, physical control, or financial effect.

# Invariants

Physical transfer, maintenance status, sale, verified proceeds and derecognition are independently evidenced. Inventory ownership remains separate. For scenario measurement, pin method, inputs, exact units, cutoff and provenance. Keep observed facts, assumptions and calculations distinct, and reject missing or incompatible inputs.

# Integration

~~~text
authorized physical action and owner handoff evidence
   ↓
Assets scenario measurement contract
   ↓
asset status and disposition reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible scenario measurement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PhysicalEventUnverified`, `ExitUnqualified`, `ProceedsUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_id`, `estate_ref`, `physical_event_ref`, `settlement_ref`, `disposal_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An asset is retired and a USD300 quote exists, but no receipt or Accounting decision; mark retired while settlement and derecognition remain unconfirmed. Separate synthetic fixture: For scenario measurement, compare a qualified closed snapshot to the same amounts from a later edition containing pending evidence. The earlier edition cannot acquire later evidence or label it an actual.
