<!-- Request identity; planned design only, no implementation claimed. -->

# Ownership

This file owns the request identity contract for Gateway `requests`. The pinned owner design declares `src/requests/request_identity.rs` at line 840.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Identify each scoped original request exactly; request equality on user-interface label does not determine retry identity. Wire parsing and transport response prove only their respective stages. Preserve exact units, edition, explicit absence and typed failed/unknown outcomes; do not infer finance from a success code. For request identity, use current scoped owner evidence. Input-provided labels are not verified claims, and health, commercial access and technical visibility cannot create grants.

# Integration

~~~text
typed authorized request and registered response schema
   ↓
Request identity
   ↓
approved consumer and owner handlers
~~~

# Scalability

No semantic limit is imposed on eligible request identity work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedSchema`, `InvalidInput`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `request_id`, `content_type`, `outcome_kind`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. An exact amount survives a round trip; HTTP success without an independently scoped owner receipt remains accepted only. Isolated module check: Create two isolated same-label requests with unique IDs and resolve one after an artificial missing reply; assert second not marked observed.
