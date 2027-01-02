## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is the `book` namespace, whose schemes are a Book's own and change no published one.

<!-- Src Registry Overlays module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named overlays module interfaces, including `book.rs`, `federated.rs`, `local.rs`, `organisation.rs`, `resolution.rs`. The pinned owner design declares `src/registry/overlays/mod.rs` at line 791.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Both scheme and edition are part of canonical classification; aliases cannot overwrite stable identity. Declare explicitly when a concept is ambiguous or unknown. Expose only the applicable mapped interfaces: `book.rs`, `federated.rs`, `local.rs`, `organisation.rs`, `resolution.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `book.rs`, `federated.rs`, `local.rs`, `organisation.rs`, `resolution.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved catalogue scheme and underlying semantic references
   ↓
Src Registry Overlays module boundary
   ↓
classification lookup
~~~

# Scalability

No semantic limit is imposed on eligible registry / overlays module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemeUnknown`, `CodeAmbiguous`, `AliasConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_id`, `code_id`, `edition_ref`, `namespace_id`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two schemes use code 100. Lookup without requested scheme cannot return one silently; both original codes remain available under their scopes. In a synthetic composition fixture, import each previously qualified child (`book.rs`, `federated.rs`, `local.rs`, `organisation.rs`, `resolution.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
