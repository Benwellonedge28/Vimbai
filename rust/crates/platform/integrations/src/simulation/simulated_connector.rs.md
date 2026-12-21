# Ownership

This file owns the simulated connector contract for Integrations `simulation`. The planned target `src/simulation/simulated_connector.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 2199.

Exact planned placement: [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 2199; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Simulated and observed results are different; no live external calls, arbitrary execution or third-party contacts in tests. Existing legacy GraphQL fixture results remain marked only as compatibility evidence. For simulated connector, use registered scope and independently approved destination with current authority. A user-supplied string cannot widen audience or activate execution.

Reconciliation rule: A simulated connector descriptor remains explicitly hypothetical and cannot qualify actual connectivity or readiness.

# Integration

```text
approved synthetic observations and closed fixture interfaces
   ↓
simulated connector
   ↓
integration verification and operators
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible simulated connector work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SimulatedOnly`, `UnavailableEvidence`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `fixture_id`, `request_edition`, `expected_owner_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Create hypothetical connector descriptor S1 in fixture, with simulated ready label; show simulated label and no real connectivity observation.

Apply [I06](../../INTEGRATIONS-ACCEPTANCE-169.md#i06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
