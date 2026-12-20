<!-- Provider Descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns the provider descriptor contract for Integrations `providers`. The pinned owner design declares `src/providers/provider_descriptor.rs` at line 546.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Registration is metadata, not current authorization, readiness or verified outcome. Only approved data exchange with a registered provider and typed closed contracts is in scope. For provider descriptor, use registered scope and independently approved destination with current authority. A user-supplied string cannot widen audience or activate execution.

# Integration

~~~text
approved provider registry and scoped consumer request
   ↓
Provider Descriptor
   ↓
integration qualification
~~~

# Scalability

No semantic limit is imposed on eligible provider descriptor work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownConnector`, `UnsupportedContract`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `connector_id`, `provider_id`, `contract_edition`, `scope_ref`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A registered connector lacks the requested approved contract edition. Return unsupported without contacting a provider or fabricating results. At the provider descriptor boundary, verify that for provider descriptor, use registered scope and independently approved destination with current authority. Record unfinished coverage separately.
