<!-- Adapters/Gateway uncertain outcome contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the uncertain outcome contract for Gateway `errors/categories`. The planned target `src/errors/categories/uncertain_outcome.rs` appears in the pinned master at source line 2603.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution; no external dispatch, authority change, or financial effect.

# Invariants

Wire parsing and transport response prove only their respective stages. Preserve exact units, edition, explicit absence and typed failed/unknown outcomes; do not infer finance from a success code. For uncertain outcome, bind the errors / categories interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect.

# Integration

~~~text
typed authorized request and registered response schema
   ↓
Adapters/Gateway uncertain outcome contract
   ↓
approved consumer and owner handlers
~~~

# Scalability

No semantic limit is imposed on eligible uncertain outcome work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedSchema`, `InvalidInput`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `request_id`, `content_type`, `outcome_kind`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An exact amount survives a round trip; HTTP success without an independently scoped owner receipt remains accepted only. Verify the uncertain outcome result tracks its own scoped evidence; an unavailable owner result stays unresolved.
