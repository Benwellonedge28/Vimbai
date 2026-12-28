# registry/federation/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No register is run by others. A list of others would come in as a file, see `updates/update_package.rs`, and would need the signature that is still open.

<!-- Src Registry Federation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named federation module interfaces, including `conflict.rs`, `namespace_authority.rs`, `reconciliation.rs`, `registry_identity.rs`, `registry_reference.rs`. The pinned owner design declares `src/registry/federation/mod.rs` at line 323.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. Expose only the applicable mapped interfaces: `conflict.rs`, `namespace_authority.rs`, `reconciliation.rs`, `registry_identity.rs`, `registry_reference.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `conflict.rs`, `namespace_authority.rs`, `reconciliation.rs`, `registry_identity.rs`, `registry_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Src Registry Federation module boundary
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible registry / federation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred. In a synthetic composition fixture, import each previously qualified child (`conflict.rs`, `namespace_authority.rs`, `reconciliation.rs`, `registry_identity.rs`, `registry_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
