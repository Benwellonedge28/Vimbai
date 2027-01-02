## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: classifying along several dimensions at once waits for a first user.

<!-- Src Dimensions composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src dimensions module surface and declared child composition, including `cardinality.rs`, `compatibility.rs`, `composite_classification.rs`, `dimension.rs`, `dimension_definition.rs`, `dimension_value.rs`, `facet.rs`, `validation.rs`. The pinned owner design declares `src/dimensions/mod.rs` at line 488.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Both scheme and edition are part of canonical classification; aliases cannot overwrite stable identity. Declare explicitly when a concept is ambiguous or unknown. Expose only the applicable mapped interfaces: `cardinality.rs`, `compatibility.rs`, `composite_classification.rs`, `dimension.rs`, `dimension_definition.rs`, `dimension_value.rs`, `facet.rs`, `validation.rs`. Importing a module does not adopt a rule or change canonical records. Keep the previously verified interfaces `cardinality.rs`, `compatibility.rs`, `composite_classification.rs`, `dimension.rs`, `dimension_definition.rs`, `dimension_value.rs`, `facet.rs`, `validation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved catalogue scheme and underlying semantic references
   ↓
Src Dimensions composition boundary
   ↓
classification lookup
~~~

# Scalability

No semantic limit is imposed on eligible dimensions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemeUnknown`, `CodeAmbiguous`, `AliasConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_id`, `code_id`, `edition_ref`, `namespace_id`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two schemes use code 100. Lookup without requested scheme cannot return one silently; both original codes remain available under their scopes. Exercise the composition with the verified neighboring interfaces `cardinality.rs`, `compatibility.rs`, `composite_classification.rs`, `dimension.rs`, `dimension_definition.rs`, `dimension_value.rs`, `facet.rs`, `validation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
