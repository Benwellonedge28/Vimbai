<!-- Src Categories interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `agriculture/mod.rs`, `custom/mod.rs`, `energy/mod.rs`, `environmental/mod.rs`, `forestry/mod.rs`, `livestock/mod.rs`, `marine/mod.rs`, `metals/mod.rs`, `minerals/mod.rs`, `recycled/mod.rs`, `water/mod.rs`. The pinned owner design declares `src/categories/mod.rs` at line 523.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A commodity descriptor does not create a product, possession, price or trade authorization. Exact class identity and scope cannot be replaced by a name match. Expose only the applicable mapped interfaces: `agriculture/`, `custom/`, `energy/`, `environmental/`, `forestry/`, `industrial/`, `livestock/`, `marine/`, `metals/`, `minerals/`, `recycled/`, `water/`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `agriculture/mod.rs`, `custom/mod.rs`, `energy/mod.rs`, `environmental/mod.rs`, `forestry/mod.rs`, `livestock/mod.rs`, `marine/mod.rs`, `metals/mod.rs`, `minerals/mod.rs`, `recycled/mod.rs`, `water/mod.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved merchandise metadata and authoritative classification references
   ↓
Src Categories interface composition
   ↓
Catalogue and transaction input qualification
~~~

# Scalability

No semantic limit is imposed on eligible categories module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommodityUnknown`, `ClassConflict`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `commodity_id`, `classification_ref`, `edition`, `descriptor_scope`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two commodity grades have the same market nickname: keep separate identities and require an explicit mapping before accepting a product reference. For this module, compare closure over `agriculture/mod.rs`, `custom/mod.rs`, `energy/mod.rs`, `environmental/mod.rs`, `forestry/mod.rs`, `livestock/mod.rs`, `marine/mod.rs`, `metals/mod.rs`, `minerals/mod.rs`, `recycled/mod.rs`, `water/mod.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
