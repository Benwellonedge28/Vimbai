<!-- Src Language Bindings Python interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility_binding.rs`, `decimal_binding.rs`, `json_string_binding.rs`. The pinned owner design declares `src/language_bindings/python/mod.rs` at line 2434.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

No arbitrary commands, movements, external calls or permission changes arise from a DTO. Transport receipt remains separate from receiver processing or business effects. Expose only the mapped local interfaces: `compatibility_binding.rs`, `decimal_binding.rs`, `json_string_binding.rs`. Importing starts neither processing nor financial effects. Verify the declared composition of these previously qualified child contracts: `compatibility_binding.rs`, `decimal_binding.rs`, `json_string_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned owner facts and isolated fixture inputs
   ↓
Src Language Bindings Python interface composition
   ↓
registered interoperable and scoped consumers
~~~

# Scalability

No semantic limit is imposed on eligible language bindings / python module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnqualified`, `RecipientRevoked`, `ReceiverUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `subscription_ref`, `fixture_ref`, `correlation_id`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An event subscriber acknowledges delivery but no independent application evidence exists. Wire reports delivered-to-transport and not applied, without a duplicate issue. For this module, compare closure over `compatibility_binding.rs`, `decimal_binding.rs`, `json_string_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
