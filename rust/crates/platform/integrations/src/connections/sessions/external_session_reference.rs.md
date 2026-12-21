<!-- Integrations external session reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the external session reference contract for Integrations `connections/sessions`. The planned target `src/connections/sessions/external_session_reference.rs` appears in the pinned master at source line 699.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Registration is metadata, not current authorization, readiness or verified outcome. Only approved data exchange with a registered provider and typed closed contracts is in scope. For external session reference, record the connections / sessions fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
approved provider registry and scoped consumer request
   ↓
Integrations external session reference
   ↓
integration qualification
~~~

# Scalability

No semantic limit is imposed on eligible external session reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownConnector`, `UnsupportedContract`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `connector_id`, `provider_id`, `contract_edition`, `scope_ref`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A registered connector lacks the requested approved contract edition. Return unsupported without contacting a provider or fabricating results. Separately verify this external session reference read model reports unavailable rather than making an unqualified owner result appear complete.
