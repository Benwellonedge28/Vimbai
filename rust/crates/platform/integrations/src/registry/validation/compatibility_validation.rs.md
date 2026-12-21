<!-- Registry / compatibility validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility validation contract for Integrations `registry/validation`. The planned target `src/registry/validation/compatibility_validation.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 528.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines. No protected effect is executed here.

# Invariants

Registration is metadata, not current authorization, readiness or verified outcome. Only approved data exchange with a registered provider and typed closed contracts is in scope. For compatibility validation, record the registry / validation fact with effective scope and source edition. A request or transport result cannot advance independent business state. This is a read-only interpretation of recorded adapter metadata. It starts no transport, request, callback, schedule, download, or externally applied operation.

# Integration

~~~text
approved provider registry and scoped consumer request
   ↓
Registry / compatibility validation
   ↓
integration qualification
~~~

# Scalability

No semantic limit is imposed on eligible compatibility validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownConnector`, `UnsupportedContract`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `connector_id`, `provider_id`, `contract_edition`, `scope_ref`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/registry/validation/compatibility_validation.rs, use an isolated fixture for this contract: For compatibility validation, record the registry / validation fact with effective scope and source edition. Remove one independently qualifying reference; report unavailable, incomplete, or unknown rather than promoting readiness.
