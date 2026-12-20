<!-- Extensions / extension compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns the extension compatibility contract for Wire `extensions`. The planned target `src/extensions/extension_compatibility.rs` appears in the [pinned master](../../WIRE-DESIGN.md) at source line 2875.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting. No protected effect is executed here.

# Invariants

No arbitrary commands, movements, external calls or permission changes arise from a DTO. Transport receipt remains separate from receiver processing or business effects. For extension compatibility, preserve original scoped identity and revision at its durable checkpoint; an unknown outcome cannot justify a duplicate or reuse stale authority. A versioned encoding or recorded status is not transport, authorization, delivery, or proof of an owner side effect.

# Integration

~~~text
versioned owner facts and isolated fixture inputs
   ↓
Extensions / extension compatibility
   ↓
registered interoperable and scoped consumers
~~~

# Scalability

No semantic limit is imposed on eligible extension compatibility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnqualified`, `RecipientRevoked`, `ReceiverUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `subscription_ref`, `fixture_ref`, `correlation_id`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/extensions/extension_compatibility.rs, use an isolated fixture for this contract: For extension compatibility, preserve original scoped identity and revision at its durable checkpoint; an unknown outcome cannot justify a duplicate or reuse stale authority. Remove one independently qualifying reference; report unavailable, incomplete, or unknown rather than promoting readiness.
