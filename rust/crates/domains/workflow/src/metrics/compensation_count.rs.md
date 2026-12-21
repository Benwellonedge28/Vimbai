<!-- Compensation Count; planned design only, no implementation claimed. -->

# Ownership

This file owns the compensation count contract for Workflow `metrics`. The planned target `src/metrics/compensation_count.rs` is declared in its pinned owner design, line 2365.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Import models as inert data; reject active scripts or unregistered capabilities. Legacy status does not become qualified effect. Simulation and analytical recommendations cannot act; migrate with original IDs and explicit outcome equivalence. Resolve compensation count using original scoped identity and durable owner evidence. Stopping a task does not erase effects; do not repeat or undo uncertain actions.

# Integration

~~~text
qualified historical records and inert scenario inputs
   ↓
Compensation Count
   ↓
reviewed compatibility/metrics and migration
~~~

# Scalability

No semantic limit is imposed on eligible compensation count work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `UnsupportedModel`, `CoverageMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `DefinitionEdition`, `ImportedRef`, `OriginalId`, `ModelRef`, `RunStatus`, `ObservedCoverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Import a fixture with an unsupported executable operation and validate without running it. Equal completed counts with differing receipts block cutover. In the compensation count projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
