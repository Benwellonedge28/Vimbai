<!-- Adapters/Wire decimal binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the decimal binding contract for Wire `language_bindings/python`. The planned target `src/language_bindings/python/decimal_binding.rs` appears in the pinned master at source line 2436.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting; no external dispatch, authority change, or financial effect.

# Invariants

No arbitrary commands, movements, external calls or permission changes arise from a DTO. Transport receipt remains separate from receiver processing or business effects. For decimal binding, preserve exact serialized type and version with explicit units or time basis. Missing, null, invalid and verified zero must be represented separately.

# Integration

~~~text
versioned owner facts and isolated fixture inputs
   ↓
Adapters/Wire decimal binding contract
   ↓
registered interoperable and scoped consumers
~~~

# Scalability

No semantic limit is imposed on eligible decimal binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnqualified`, `RecipientRevoked`, `ReceiverUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `subscription_ref`, `fixture_ref`, `correlation_id`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An event subscriber acknowledges delivery but no independent application evidence exists. Wire reports delivered-to-transport and not applied, without a duplicate issue. Verify the decimal binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
