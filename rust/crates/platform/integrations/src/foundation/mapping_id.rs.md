<!-- Foundation / mapping id; planned design only, no implementation claimed. -->

# Ownership

This file owns the mapping id contract for Integrations `foundation`. The planned target `src/foundation/mapping_id.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 448.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines. No protected effect is executed here.

# Invariants

Registration is metadata, not current authorization, readiness or verified outcome. Only approved data exchange with a registered provider and typed closed contracts is in scope. For mapping id, preserve raw reference, source unit, schema edition and row outcome. Unknown or malformed values remain explicit and cannot trigger owner updates. This is a read-only interpretation of recorded adapter metadata. It starts no transport, request, callback, schedule, download, or externally applied operation.

# Integration

~~~text
approved provider registry and scoped consumer request
   ↓
Foundation / mapping id
   ↓
integration qualification
~~~

# Scalability

No semantic limit is imposed on eligible mapping id work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownConnector`, `UnsupportedContract`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `connector_id`, `provider_id`, `contract_edition`, `scope_ref`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/foundation/mapping_id.rs, use an isolated fixture for this contract: For mapping id, preserve raw reference, source unit, schema edition and row outcome. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
