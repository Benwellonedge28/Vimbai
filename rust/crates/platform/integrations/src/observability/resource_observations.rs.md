<!-- Observability / resource observations; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource observations contract for Integrations `observability`. The planned target `src/observability/resource_observations.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 2479.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines. No protected effect is executed here.

# Invariants

Simulated and observed results are different; no live external calls, arbitrary execution or third-party contacts in tests. Existing legacy GraphQL fixture results remain marked only as compatibility evidence. For resource observations, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly. This is a read-only interpretation of recorded adapter metadata. It starts no transport, request, callback, schedule, download, or externally applied operation.

# Integration

~~~text
approved synthetic observations and closed fixture interfaces
   ↓
Observability / resource observations
   ↓
integration verification and operators
~~~

# Scalability

No semantic limit is imposed on eligible resource observations work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SimulatedOnly`, `UnavailableEvidence`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `fixture_id`, `request_edition`, `expected_owner_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/observability/resource_observations.rs, use an isolated fixture for this contract: For resource observations, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
