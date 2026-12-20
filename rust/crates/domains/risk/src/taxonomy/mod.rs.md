<!-- Src Taxonomy module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named taxonomy module interfaces, including `custom_category.rs`, `risk_category.rs`, `risk_classification.rs`, `risk_dimension.rs`, `risk_hierarchy.rs`, `risk_subcategory.rs`, `risk_taxonomy.rs`, `taxonomy_version.rs`. The pinned owner design declares `src/taxonomy/mod.rs` at line 264.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Record identified threats to business objectives as reviewed observations, not confirmed loss or instructions. Proposed limits do not become approved controls without separate effective evidence. Expose the mapped local interfaces: `custom_category.rs`, `risk_category.rs`, `risk_classification.rs`, `risk_dimension.rs`, `risk_hierarchy.rs`, `risk_subcategory.rs`, `risk_taxonomy.rs`, `taxonomy_version.rs`. Importing the module commits nothing and changes no authority. Expose each previously verified child interface only in its declared role: `custom_category.rs`, `risk_category.rs`, `risk_classification.rs`, `risk_dimension.rs`, `risk_hierarchy.rs`, `risk_subcategory.rs`, `risk_taxonomy.rs`, `taxonomy_version.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved risk catalogue and scoped authority
   ↓
Src Taxonomy module boundary
   ↓
risk assessment and review
~~~

# Scalability

No semantic limit is imposed on eligible taxonomy module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RiskScopeMismatch`, `LimitUnapproved`, `ModelUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `risk_id`, `model_edition`, `scope_id`, `appetite_ref`, `limit_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two Books define different approved limits; identical exposure does not borrow the other Book's thresholds or approvals. In a synthetic composition fixture, import each previously qualified child (`custom_category.rs`, `risk_category.rs`, `risk_classification.rs`, `risk_dimension.rs`, `risk_hierarchy.rs`, `risk_subcategory.rs`, `risk_taxonomy.rs`, `taxonomy_version.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
