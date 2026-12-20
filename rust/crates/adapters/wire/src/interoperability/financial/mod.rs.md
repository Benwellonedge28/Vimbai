<!-- Src Interoperability Financial module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named financial module interfaces, including `camt_binding.rs`, `fix_binding.rs`, `fpml_binding.rs`, `iso20022_binding.rs`, `iso8583_binding.rs`, `mt940_binding.rs`, `ofx_binding.rs`, `qif_binding.rs`. The pinned owner design declares `src/interoperability/financial/mod.rs` at line 2363.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

No arbitrary commands, movements, external calls or permission changes arise from a DTO. Transport receipt remains separate from receiver processing or business effects. Expose only the mapped local interfaces: `camt_binding.rs`, `fix_binding.rs`, `fpml_binding.rs`, `iso20022_binding.rs`, `iso8583_binding.rs`, `mt940_binding.rs`, `ofx_binding.rs`, `qif_binding.rs`. Importing starts neither processing nor financial effects. Expose each previously verified child interface only in its declared role: `camt_binding.rs`, `fix_binding.rs`, `fpml_binding.rs`, `iso20022_binding.rs`, `iso8583_binding.rs`, `mt940_binding.rs`, `ofx_binding.rs`, `qif_binding.rs`. Importing the group dispatches no work.

# Integration

~~~text
versioned owner facts and isolated fixture inputs
   ↓
Src Interoperability Financial module boundary
   ↓
registered interoperable and scoped consumers
~~~

# Scalability

No semantic limit is imposed on eligible interoperability / financial module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnqualified`, `RecipientRevoked`, `ReceiverUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `subscription_ref`, `fixture_ref`, `correlation_id`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An event subscriber acknowledges delivery but no independent application evidence exists. Wire reports delivered-to-transport and not applied, without a duplicate issue. In a synthetic composition fixture, import each previously qualified child (`camt_binding.rs`, `fix_binding.rs`, `fpml_binding.rs`, `iso20022_binding.rs`, `iso8583_binding.rs`, `mt940_binding.rs`, `ofx_binding.rs`, `qif_binding.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
