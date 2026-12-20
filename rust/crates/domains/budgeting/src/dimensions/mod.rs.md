<!-- Src Dimensions composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src dimensions module surface and declared child composition, including `budget_dimension.rs`, `dimension_combination.rs`, `dimension_filter.rs`, `dimension_hierarchy.rs`, `dimension_mapping.rs`, `dimension_member_reference.rs`, `dimension_registry.rs`, `dimension_validation.rs`. The pinned owner design declares `src/dimensions/mod.rs` at line 486.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Line identity uses stable qualified dimensions, not account label alone. Draft, approved and operative versions are distinct. Exact zero is a permissible planned value and differs from absent or invalid; publish no version before scope and required approvals qualify. Expose declared child interfaces: `budget_dimension.rs`, `custom/`, `dimension_combination.rs`, `dimension_filter.rs`, `dimension_hierarchy.rs`, `dimension_mapping.rs`, `dimension_member_reference.rs`, `dimension_registry.rs`, `dimension_validation.rs`, `standard/`. Importing them does not authorize a mutation. Keep the previously verified interfaces `budget_dimension.rs`, `dimension_combination.rs`, `dimension_filter.rs`, `dimension_hierarchy.rs`, `dimension_mapping.rs`, `dimension_member_reference.rs`, `dimension_registry.rs`, `dimension_validation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified planning requests and approved fiscal/Book references
   ↓
Src Dimensions composition boundary
   ↓
versioned budget definitions and readers
~~~

# Scalability

No semantic limit is imposed on eligible dimensions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidScope`, `ApprovalMissing`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetId`, `LineId`, `Scope`, `Edition`, `Currency`, `Period`, `DimensionKeys`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two lines share an account but use different department IDs. Both remain retrievable and a USD 0.00 line stays explicit after an approved revision. Exercise the composition with the verified neighboring interfaces `budget_dimension.rs`, `dimension_combination.rs`, `dimension_filter.rs`, `dimension_hierarchy.rs`, `dimension_mapping.rs`, `dimension_member_reference.rs`, `dimension_registry.rs`, `dimension_validation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
