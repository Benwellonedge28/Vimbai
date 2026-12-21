# Ownership

This file owns the simulation module surface contract for Integrations `simulation`. The planned target `src/simulation/mod.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 2196.

Exact planned placement: [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 2196; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Simulated and observed results are different; no live external calls, arbitrary execution or third-party contacts in tests. Existing legacy GraphQL fixture results remain marked only as compatibility evidence. Expose the mapped local interfaces: `dry_run_plan.rs`, `failure_scenario.rs`, `replay_fixture.rs`, `simulated_connector.rs`, `simulated_provider.rs`, `simulated_response.rs`, `simulation_context.rs`, `simulation_result.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: Simulation facade differentiates simulated response, replay fixture and result descriptors from any real observation records. Direct child contracts: `dry_run_plan.rs`, `failure_scenario.rs`, `replay_fixture.rs`, `simulated_connector.rs`, `simulated_provider.rs`, `simulated_response.rs`, `simulation_context.rs`, `simulation_result.rs`.

# Integration

```text
approved synthetic observations and closed fixture interfaces
   ↓
simulation module surface
   ↓
integration verification and operators
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible simulation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SimulatedOnly`, `UnavailableEvidence`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `fixture_id`, `request_edition`, `expected_owner_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic failure scenario F and simulated provider result R are linked in test report; no live result entry is produced by enumerating descriptors.

Apply [I06](../../INTEGRATIONS-ACCEPTANCE-169.md#i06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
