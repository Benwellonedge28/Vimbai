<!-- Stream deadline; planned design only, no implementation claimed. -->

# Ownership

This file owns the stream deadline contract for Gateway `transports/streaming`. The pinned owner design declares `src/transports/streaming/stream_deadline.rs` at line 1376.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

A deadline expiry keeps explicit partial coverage and original operation identity. Wire parsing and transport response prove only their respective stages. Preserve exact units, edition, explicit absence and typed failed/unknown outcomes; do not infer finance from a success code. For stream deadline, use scoped operational budgets and controlled continuation. Pressure cannot grant access, drop durable work or change business semantics.

# Integration

~~~text
typed authorized request and registered response schema
   ↓
Stream deadline
   ↓
approved consumer and owner handlers
~~~

# Scalability

No semantic limit is imposed on eligible stream deadline work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedSchema`, `InvalidInput`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `request_id`, `content_type`, `outcome_kind`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. An exact amount survives a round trip; HTTP success without an independently scoped owner receipt remains accepted only. Isolated module check: Use a virtual deadline after first test item. Return deadline and partial cursor referring to original stream, not complete without second item.
