<!-- Concurrency / codec context; planned design only, no implementation claimed. -->

# Ownership

This file owns the codec context contract for Wire `concurrency`. The planned target `src/concurrency/codec_context.rs` appears in the [pinned master](../../WIRE-DESIGN.md) at source line 2623.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting. No protected effect is executed here.

# Invariants

Separate received, accepted, durable storage, owner application and posting. Retry ownership belongs to owning service; deterministic wire response preserves unresolved status. For codec context, reference original authorized source revision and stable coordinate or time span. Candidate output and uncertain coverage remain explicit until reviewed. A versioned encoding or recorded status is not transport, authorization, delivery, or proof of an owner side effect.

# Integration

~~~text
owned operation evidence and qualified typed response
   ↓
Concurrency / codec context
   ↓
request lifecycle and authorized readers
~~~

# Scalability

No semantic limit is imposed on eligible codec context work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EffectUnknown`, `EditionStale`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `state_kind`, `owner_effect_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/concurrency/codec_context.rs, use an isolated fixture for this contract: For codec context, reference original authorized source revision and stable coordinate or time span. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
