<!-- Src Natural Resources module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named natural resources module interfaces, including `exploration_assets.rs`, `mineral_assets.rs`, `oil_and_gas.rs`, `resource_interests.rs`, `restoration_reference.rs`, `timber.rs`. The pinned owner design declares `src/natural_resources/mod.rs` at line 551.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep computed schedule distinct from authoritative accounting or book closure. Preserve exact amount and basis lineage, residual rules and superseding revisions. Expose the mapped local interfaces: `exploration_assets.rs`, `mineral_assets.rs`, `oil_and_gas.rs`, `resource_interests.rs`, `restoration_reference.rs`, `timber.rs`. Importing the module commits nothing and changes no authority. Expose each previously verified child interface only in its declared role: `exploration_assets.rs`, `mineral_assets.rs`, `oil_and_gas.rs`, `resource_interests.rs`, `restoration_reference.rs`, `timber.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified cost and versioned measurement inputs
   ↓
Src Natural Resources module boundary
   ↓
asset measurement and Accounting review
~~~

# Scalability

No semantic limit is imposed on eligible natural resources module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BasisUnqualified`, `PeriodMismatch`, `ValuationMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `measurement_edition`, `period_id`, `carrying_basis`, `exact_money`, `method_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD1,000 cost and USD100 residual reach the scheduled USD100 value without retiring the asset or posting anything until separately authorized. In a synthetic composition fixture, import each previously qualified child (`exploration_assets.rs`, `mineral_assets.rs`, `oil_and_gas.rs`, `resource_interests.rs`, `restoration_reference.rs`, `timber.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
