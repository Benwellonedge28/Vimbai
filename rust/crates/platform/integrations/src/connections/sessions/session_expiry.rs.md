<!-- Connections / session expiry; planned design only, no implementation claimed. -->

# Ownership

This file owns the session expiry contract for Integrations `connections/sessions`. The planned target `src/connections/sessions/session_expiry.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 701.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines. No protected effect is executed here.

# Invariants

Registration is metadata, not current authorization, readiness or verified outcome. Only approved data exchange with a registered provider and typed closed contracts is in scope. For session expiry, record the connections / sessions fact with effective scope and source edition. A request or transport result cannot advance independent business state. This is a read-only interpretation of recorded adapter metadata. It starts no transport, request, callback, schedule, download, or externally applied operation.

# Integration

~~~text
approved provider registry and scoped consumer request
   ↓
Connections / session expiry
   ↓
integration qualification
~~~

# Scalability

No semantic limit is imposed on eligible session expiry work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownConnector`, `UnsupportedContract`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `connector_id`, `provider_id`, `contract_edition`, `scope_ref`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/connections/sessions/session_expiry.rs, use an isolated fixture for this contract: For session expiry, record the connections / sessions fact with effective scope and source edition. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
