<!-- Resources / concurrency budget binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the concurrency budget binding contract for Integrations `resources`. The planned target `src/resources/concurrency_budget_binding.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 2055.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines. No protected effect is executed here.

# Invariants

Exchange only explicitly permitted data to approved destinations, under current scope. Do not accept arbitrary commands or treat provider messages as instructions. For concurrency budget binding, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly. This is a read-only interpretation of recorded adapter metadata. It starts no transport, request, callback, schedule, download, or externally applied operation.

# Integration

~~~text
approved provider binding and current Book policy
   ↓
Resources / concurrency budget binding
   ↓
safe data admission and redacted telemetry
~~~

# Scalability

No semantic limit is imposed on eligible concurrency budget binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `DestinationUnapproved`, `DataScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `purpose_scope`, `decision_ref`, `provider_scope`, `policy_edition`, `minimal_fields`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/resources/concurrency_budget_binding.rs, use an isolated fixture for this contract: For concurrency budget binding, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
