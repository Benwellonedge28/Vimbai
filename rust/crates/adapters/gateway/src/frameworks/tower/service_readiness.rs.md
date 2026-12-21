<!-- Service Readiness; planned design only, no implementation claimed. -->

# Ownership

This file owns the service readiness contract for Gateway `frameworks/tower`. The planned target `src/frameworks/tower/service_readiness.rs` is declared in its pinned owner design, line 1447.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Wire parsing and transport response prove only their respective stages. Preserve exact units, edition, explicit absence and typed failed/unknown outcomes; do not infer finance from a success code. For service readiness, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Missing evidence keeps status explicit and cannot change access.

# Integration

~~~text
typed authorized request and registered response schema
   ↓
Service Readiness
   ↓
approved consumer and owner handlers
~~~

# Scalability

No semantic limit is imposed on eligible service readiness work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedSchema`, `InvalidInput`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `request_id`, `content_type`, `outcome_kind`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An exact amount survives a round trip; HTTP success without an independently scoped owner receipt remains accepted only. In the service readiness projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
