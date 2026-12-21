# Ownership

This file owns the connector health contract for Integrations `observability/health`. The planned target `src/observability/health/connector_health.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 2484.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 2484; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Simulated and observed results are different; no live external calls, arbitrary execution or third-party contacts in tests. Existing legacy GraphQL fixture results remain marked only as compatibility evidence. For connector health, use registered scope and independently approved destination with current authority. A user-supplied string cannot widen audience or activate execution.

Reconciliation rule: A connector health observation pertains only to the identified connector edition and observation time, not all related records.

# Integration

```text
approved synthetic observations and closed fixture interfaces
   ↓
connector health
   ↓
integration verification and operators
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible connector health work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SimulatedOnly`, `UnavailableEvidence`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `fixture_id`, `request_edition`, `expected_owner_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

## local-integrations-src-observability-health-connector-health

New local acceptance (NotRun): Read observation healthy for connector C edition 1 and unknown for edition 2; preserve edition-specific status, no inferred health for edition 2.

Historical reference I06 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

Apply I06 (historical unresolved reference) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
