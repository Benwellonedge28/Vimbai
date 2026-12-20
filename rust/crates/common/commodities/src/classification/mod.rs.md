<!-- Src Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `classification.rs`, `classification_graph.rs`, `classification_mapping.rs`, `classification_node.rs`, `classification_system.rs`, `classification_version.rs`, `cross_reference.rs`, `hierarchy.rs`, `membership.rs`. The pinned owner design declares `src/classification/mod.rs` at line 510.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A commodity descriptor does not create a product, possession, price or trade authorization. Exact class identity and scope cannot be replaced by a name match. Expose only the applicable mapped interfaces: `classification.rs`, `classification_graph.rs`, `classification_mapping.rs`, `classification_node.rs`, `classification_system.rs`, `classification_version.rs`, `cross_reference.rs`, `hierarchy.rs`, `membership.rs`, `validation.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `classification.rs`, `classification_graph.rs`, `classification_mapping.rs`, `classification_node.rs`, `classification_system.rs`, `classification_version.rs`, `cross_reference.rs`, `hierarchy.rs`, `membership.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved merchandise metadata and authoritative classification references
   ↓
Src Classification module boundary
   ↓
Catalogue and transaction input qualification
~~~

# Scalability

No semantic limit is imposed on eligible classification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommodityUnknown`, `ClassConflict`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `commodity_id`, `classification_ref`, `edition`, `descriptor_scope`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two commodity grades have the same market nickname: keep separate identities and require an explicit mapping before accepting a product reference. In a synthetic composition fixture, import each previously qualified child (`classification.rs`, `classification_graph.rs`, `classification_mapping.rs`, `classification_node.rs`, `classification_system.rs`, `classification_version.rs`, `cross_reference.rs`, `hierarchy.rs`, `membership.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
