# interoperability/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files of this folder. It holds no logic.

<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `canonical_schema.rs`, `csv.rs`, `export.rs`, `external_mapping.rs`, `import.rs`, `json.rs`, `schema_version.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 550.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Currency changeover needs an approved ratio, date and scope. Keep original exact amounts in their original currency; a display name change is not a conversion. Expose only the applicable mapped interfaces: `canonical_schema.rs`, `csv.rs`, `export.rs`, `external_mapping.rs`, `import.rs`, `json.rs`, `schema_version.rs`, `validation.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `canonical_schema.rs`, `csv.rs`, `export.rs`, `external_mapping.rs`, `import.rs`, `json.rs`, `schema_version.rs`. Importing the group dispatches no work.

# Integration

~~~text
versioned currency records and independently sourced changeover policy
   ↓
Src Interoperability module boundary
   ↓
migration and historical reporting
~~~

# Scalability

No semantic limit is imposed on eligible interoperability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RatioMissing`, `CutoffMismatch`, `ChangeoverUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `ratio_ref`, `effective_at`, `mapping_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An old currency and replacement share a name but no approved mapping. Keep original value legible and block conversion instead of assuming a 1:1 ratio. In a synthetic composition fixture, import each previously qualified child (`canonical_schema.rs`, `csv.rs`, `export.rs`, `external_mapping.rs`, `import.rs`, `json.rs`, `schema_version.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
