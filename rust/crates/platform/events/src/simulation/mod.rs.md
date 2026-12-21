# Ownership

This file owns the simulation module surface contract for Events `simulation`. The planned target `src/simulation/mod.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 2646.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Do not erase prior failed attempts or upgrade status after migration. Incomplete, rejected or historical unverified fields remain explicit. Restore must qualify metadata, bytes and scoped references independently; simulation cannot trigger live dispatch. Expose only declared child interfaces: `failure_scenario.rs`, `replay_simulation.rs`, `simulated_clock_binding.rs`, `simulated_consumer.rs`, `simulated_delivery.rs`, `simulated_event.rs`, `simulated_producer.rs`, `simulated_transport.rs`, `simulation_context.rs`, `simulation_report.rs`. Import does not render, publish, transmit or grant access.

Simulation results stay identified as synthetic, even when their record values match observed events.

# Integration

```text
scoped evidence, definitions and versioned operational records
   ↓
simulation module surface
   ↓
authorization-preserving diagnostics and recovery review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible simulation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CompatibilityBlocked`, `EvidenceIncomplete`, `PolicyHeld`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `EventId`, `SchemaEdition`, `ArtifactRef`, `ReasonCode`, `Checkpoint`, `RetentionState`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A simulated USD25 event and an observed USD25 event remain separate result types; reporting does not count the simulation as an authoritative event.

Apply [J](../../EVENTS-ACCEPTANCE-156.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
