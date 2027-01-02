## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The answer to what something is classified as.

<!-- Src Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `classification_context.rs`, `classification_reference.rs`, `classification_request.rs`, `classification_result.rs`, `classification_set.rs`, `classification_status.rs`, `multiple.rs`, `primary.rs`, `secondary.rs`, `unclassified.rs`, `unknown.rs`. The pinned owner design declares `src/classification/mod.rs` at line 499.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Both scheme and edition are part of canonical classification; aliases cannot overwrite stable identity. Declare explicitly when a concept is ambiguous or unknown. Expose only the applicable mapped interfaces: `classification_context.rs`, `classification_reference.rs`, `classification_request.rs`, `classification_result.rs`, `classification_set.rs`, `classification_status.rs`, `multiple.rs`, `primary.rs`, `secondary.rs`, `unclassified.rs`, `unknown.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `classification_context.rs`, `classification_reference.rs`, `classification_request.rs`, `classification_result.rs`, `classification_set.rs`, `classification_status.rs`, `multiple.rs`, `primary.rs`, `secondary.rs`, `unclassified.rs`, `unknown.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved catalogue scheme and underlying semantic references
   ↓
Src Classification module boundary
   ↓
classification lookup
~~~

# Scalability

No semantic limit is imposed on eligible classification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemeUnknown`, `CodeAmbiguous`, `AliasConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_id`, `code_id`, `edition_ref`, `namespace_id`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two schemes use code 100. Lookup without requested scheme cannot return one silently; both original codes remain available under their scopes. In a synthetic composition fixture, import each previously qualified child (`classification_context.rs`, `classification_reference.rs`, `classification_request.rs`, `classification_result.rs`, `classification_set.rs`, `classification_status.rs`, `multiple.rs`, `primary.rs`, `secondary.rs`, `unclassified.rs`, `unknown.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
