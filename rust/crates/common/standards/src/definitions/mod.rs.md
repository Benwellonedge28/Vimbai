## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A standard apart from its editions.

<!-- Src Definitions module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named definitions module interfaces, including `abstract_metadata.rs`, `designation.rs`, `document_reference.rs`, `exclusions.rs`, `normative_status.rs`, `publication_status.rs`, `purpose.rs`, `scope.rs`, `standard.rs`, `standard_reference.rs`, `standard_type.rs`, `title.rs`. The pinned owner design declares `src/definitions/mod.rs` at line 416.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A reference identifies a publication and edition; name similarity or catalogue presence is not authority or adoption. Keep absent and ambiguous IDs distinct. Expose only the applicable mapped interfaces: `abstract_metadata.rs`, `designation.rs`, `document_reference.rs`, `exclusions.rs`, `normative_status.rs`, `publication_status.rs`, `purpose.rs`, `scope.rs`, `standard.rs`, `standard_reference.rs`, `standard_type.rs`, `title.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `abstract_metadata.rs`, `designation.rs`, `document_reference.rs`, `exclusions.rs`, `normative_status.rs`, `publication_status.rs`, `purpose.rs`, `scope.rs`, `standard.rs`, `standard_reference.rs`, `standard_type.rs`, `title.rs`. Importing the group dispatches no work.

# Integration

~~~text
verified publisher identity and controlled catalogue records
   ↓
Src Definitions module boundary
   ↓
standards catalogue and common consumers
~~~

# Scalability

No semantic limit is imposed on eligible definitions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityUnverified`, `UnknownEdition`, `AmbiguousReference`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `authority_ref`, `standard_id`, `edition_ref`, `semantic_owner`, `reference_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two different publishers use the same title. Queries without an authority return ambiguity rather than selecting the first result. In a synthetic composition fixture, import each previously qualified child (`abstract_metadata.rs`, `designation.rs`, `document_reference.rs`, `exclusions.rs`, `normative_status.rs`, `publication_status.rs`, `purpose.rs`, `scope.rs`, `standard.rs`, `standard_reference.rs`, `standard_type.rs`, `title.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
