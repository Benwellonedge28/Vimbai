# historical/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares `historical_lookup` and `timeline`. It holds no logic.

<!-- Src Historical module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named historical module interfaces, including `code_reuse.rs`, `historical_authority.rs`, `historical_definition.rs`, `historical_identifier.rs`, `historical_lookup.rs`, `historical_precision.rs`, `historical_territory.rs`, `predecessor.rs`, `successor.rs`, `timeline.rs`. The pinned owner design declares `src/historical/mod.rs` at line 398.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Currency changeover needs an approved ratio, date and scope. Keep original exact amounts in their original currency; a display name change is not a conversion. Expose only the applicable mapped interfaces: `code_reuse.rs`, `historical_authority.rs`, `historical_definition.rs`, `historical_identifier.rs`, `historical_lookup.rs`, `historical_precision.rs`, `historical_territory.rs`, `predecessor.rs`, `successor.rs`, `timeline.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `code_reuse.rs`, `historical_authority.rs`, `historical_definition.rs`, `historical_identifier.rs`, `historical_lookup.rs`, `historical_precision.rs`, `historical_territory.rs`, `predecessor.rs`, `successor.rs`, `timeline.rs`. Importing the group dispatches no work.

# Integration

~~~text
versioned currency records and independently sourced changeover policy
   ↓
Src Historical module boundary
   ↓
migration and historical reporting
~~~

# Scalability

No semantic limit is imposed on eligible historical module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RatioMissing`, `CutoffMismatch`, `ChangeoverUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `ratio_ref`, `effective_at`, `mapping_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An old currency and replacement share a name but no approved mapping. Keep original value legible and block conversion instead of assuming a 1:1 ratio. In a synthetic composition fixture, import each previously qualified child (`code_reuse.rs`, `historical_authority.rs`, `historical_definition.rs`, `historical_identifier.rs`, `historical_lookup.rs`, `historical_precision.rs`, `historical_territory.rs`, `predecessor.rs`, `successor.rs`, `timeline.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
