## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A scheme edition's description.

<!-- Src Schemes interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `authority.rs`, `capabilities.rs`, `code_structure.rs`, `coverage.rs`, `definition.rs`, `jurisdiction_scope.rs`, `revision.rs`, `scheme.rs`, `scheme_family.rs`, `scheme_scope.rs`, `scheme_status.rs`. The pinned owner design declares `src/schemes/mod.rs` at line 400.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Both scheme and edition are part of canonical classification; aliases cannot overwrite stable identity. Declare explicitly when a concept is ambiguous or unknown. Expose only the applicable mapped interfaces: `authority.rs`, `capabilities.rs`, `code_structure.rs`, `coverage.rs`, `definition.rs`, `jurisdiction_scope.rs`, `revision.rs`, `scheme.rs`, `scheme_family.rs`, `scheme_scope.rs`, `scheme_status.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `authority.rs`, `capabilities.rs`, `code_structure.rs`, `coverage.rs`, `definition.rs`, `jurisdiction_scope.rs`, `revision.rs`, `scheme.rs`, `scheme_family.rs`, `scheme_scope.rs`, `scheme_status.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved catalogue scheme and underlying semantic references
   ↓
Src Schemes interface composition
   ↓
classification lookup
~~~

# Scalability

No semantic limit is imposed on eligible schemes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemeUnknown`, `CodeAmbiguous`, `AliasConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_id`, `code_id`, `edition_ref`, `namespace_id`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two schemes use code 100. Lookup without requested scheme cannot return one silently; both original codes remain available under their scopes. For this module, compare closure over `authority.rs`, `capabilities.rs`, `code_structure.rs`, `coverage.rs`, `definition.rs`, `jurisdiction_scope.rs`, `revision.rs`, `scheme.rs`, `scheme_family.rs`, `scheme_scope.rs`, `scheme_status.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
