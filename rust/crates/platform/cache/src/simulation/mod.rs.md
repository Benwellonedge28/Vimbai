<!-- Src Simulation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `access_trace.rs`, `admission_simulation.rs`, `capacity_simulation.rs`, `coherence_simulation.rs`, `eviction_simulation.rs`, `failure_simulation.rs`, `simulated_backend.rs`, `simulated_clock.rs`, `simulated_workload.rs`, `simulation_context.rs`, `simulation_report.rs`. The pinned owner design declares `src/simulation/mod.rs` at line 2787.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Operational counts and synthetic tests do not qualify business decisions. Preserve clear outcome categories without retaining private values or making diagnostics authoritative. Expose the mapped local interfaces: `access_trace.rs`, `admission_simulation.rs`, `capacity_simulation.rs`, `coherence_simulation.rs`, `eviction_simulation.rs`, `failure_simulation.rs`, `simulated_backend.rs`, `simulated_clock.rs`, `simulated_workload.rs`, `simulation_context.rs`, `simulation_report.rs`. Importing the module performs no cache population, authoritative write or reference activation. Verify the declared composition of these previously qualified child contracts: `access_trace.rs`, `admission_simulation.rs`, `capacity_simulation.rs`, `coherence_simulation.rs`, `eviction_simulation.rs`, `failure_simulation.rs`, `simulated_backend.rs`, `simulated_clock.rs`, `simulated_workload.rs`, `simulation_context.rs`, `simulation_report.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
redacted counters and scoped operational decisions
   ↓
Src Simulation interface composition
   ↓
authorized admins and controlled diagnostics
~~~

# Scalability

No semantic limit is imposed on eligible simulation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TelemetryIncomplete`, `PrivacyDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `metric_scope`, `sample_window`, `policy_edition`, `reason_code`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A cache reports no hits after telemetry ingestion failed. Show unknown rather than verified zero and expose no key material in the diagnostic. For this module, compare closure over `access_trace.rs`, `admission_simulation.rs`, `capacity_simulation.rs`, `coherence_simulation.rs`, `eviction_simulation.rs`, `failure_simulation.rs`, `simulated_backend.rs`, `simulated_clock.rs`, `simulated_workload.rs`, `simulation_context.rs`, `simulation_report.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
