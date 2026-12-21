# Ownership

This file owns the observability / health module surface contract for Integrations `observability/health`. The planned target `src/observability/health/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 2483.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 2483; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Simulated and observed results are different; no live external calls, arbitrary execution or third-party contacts in tests. Existing legacy GraphQL fixture results remain marked only as compatibility evidence. Expose the mapped local interfaces: `connector_health.rs`, `freshness.rs`, `health_evidence.rs`, `provider_health.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: The health facade exposes separate connector and provider observations plus their recorded freshness and evidence metadata without claiming operation outcomes. Direct child contracts: `connector_health.rs`, `freshness.rs`, `health_evidence.rs`, `provider_health.rs`.

# Integration

```text
approved synthetic observations and closed fixture interfaces
   ↓
observability / health module surface
   ↓
integration verification and operators
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible observability / health module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SimulatedOnly`, `UnavailableEvidence`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `fixture_id`, `request_edition`, `expected_owner_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read fictional provider P1 connector A healthy yesterday and connector B unavailable today; preserve observation times and each state.

Apply [I06](../../../INTEGRATIONS-ACCEPTANCE-169.md#i06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
