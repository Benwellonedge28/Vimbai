<!-- Backpressure binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the backpressure binding contract for Gateway `frameworks/tower`. The pinned owner design declares `src/frameworks/tower/backpressure_binding.rs` at line 1449.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Tower adapter reports explicit capacity and retained work rather than silently dropping or admitting a queued scope. Wire parsing and transport response prove only their respective stages. Preserve exact units, edition, explicit absence and typed failed/unknown outcomes; do not infer finance from a success code. For backpressure binding, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied.

# Integration

~~~text
typed authorized request and registered response schema
   ↓
Backpressure binding
   ↓
approved consumer and owner handlers
~~~

# Scalability

No semantic limit is imposed on eligible backpressure binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedSchema`, `InvalidInput`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `request_id`, `content_type`, `outcome_kind`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. An exact amount survives a round trip; HTTP success without an independently scoped owner receipt remains accepted only. Isolated module check: Give an isolated local service one configured slot and two harmless requests. Second is deferred or backpressured without altering first outcome.
