<!-- Requests / request metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns the request metadata contract for Gateway `requests`. The planned target `src/requests/request_metadata.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 842.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution. No protected effect is executed here.

# Invariants

Wire parsing and transport response prove only their respective stages. Preserve exact units, edition, explicit absence and typed failed/unknown outcomes; do not infer finance from a success code. For request metadata, pin exact intended scope, payload and effective edition. Separate draft, scope check, approval, applied state and ownership evidence. The record describes supported shape or a qualified result only. It cannot forward a request, change access, or infer a downstream write.

# Integration

~~~text
typed authorized request and registered response schema
   ↓
Requests / request metadata
   ↓
approved consumer and owner handlers
~~~

# Scalability

No semantic limit is imposed on eligible request metadata work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedSchema`, `InvalidInput`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `request_id`, `content_type`, `outcome_kind`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/requests/request_metadata.rs, use an isolated fixture for this contract: For request metadata, pin exact intended scope, payload and effective edition. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
