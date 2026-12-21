# Ownership

This file owns the simulation module surface contract for Alerts `simulation`. The planned target `src/simulation/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 2201.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:2201](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L2201).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. Expose the mapped local interfaces: `alert_volume_estimation.rs`, `escalation_simulation.rs`, `historical_rule_evaluation.rs`, `side_effect_guard.rs`, `simulated_clock_binding.rs`, `simulated_observation.rs`, `simulated_rule.rs`, `simulation_context.rs`, `simulation_report.rs`, `threshold_sensitivity.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Simulation facade exposes isolated preview and synthetic evaluation contracts. Imports and simulation output cannot mutate owner records or dispatch notifications. Direct owner-local child contracts: `alert_volume_estimation.rs.md`, `escalation_simulation.rs.md`, `historical_rule_evaluation.rs.md`, `side_effect_guard.rs.md`, `simulated_clock_binding.rs.md`, `simulated_observation.rs.md`, `simulated_rule.rs.md`, `simulation_context.rs.md`, `simulation_report.rs.md`, `threshold_sensitivity.rs.md`.

# Integration

```text
approved rule and allowed evidence projection
   ↓
simulation module surface
   ↓
review, policy owners and authorized metrics
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible simulation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A05](../../ALERTS-ACCEPTANCE-169.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture simulation includes one action proposal. Report preview-only and assert zero owner mutations/delivery attempts.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a05`. This is design qualification only; execution and owner acceptance remain NotRun.
