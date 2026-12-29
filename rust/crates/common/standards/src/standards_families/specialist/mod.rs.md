## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user names a standard and edition on a report, and needs none of this; requirements, conformance and amendments wait for a standard whose requirements may be held, which waits on permission from its publisher.

<!-- Src Standards Families Specialist composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src standards families specialist module surface and declared child composition, including `classification_references.rs`, `commodity_references.rs`, `currency_references.rs`, `jurisdiction_references.rs`, `measurement_references.rs`. The pinned owner design declares `src/standards_families/specialist/mod.rs` at line 752.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

A reference identifies a publication and edition; name similarity or catalogue presence is not authority or adoption. Keep absent and ambiguous IDs distinct. Expose only the applicable mapped interfaces: `classification_references.rs`, `commodity_references.rs`, `currency_references.rs`, `jurisdiction_references.rs`, `measurement_references.rs`. Importing a module does not adopt a rule or change canonical records. Keep the previously verified interfaces `classification_references.rs`, `commodity_references.rs`, `currency_references.rs`, `jurisdiction_references.rs`, `measurement_references.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
verified publisher identity and controlled catalogue records
   ↓
Src Standards Families Specialist composition boundary
   ↓
standards catalogue and common consumers
~~~

# Scalability

No semantic limit is imposed on eligible standards families / specialist module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityUnverified`, `UnknownEdition`, `AmbiguousReference`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `authority_ref`, `standard_id`, `edition_ref`, `semantic_owner`, `reference_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two different publishers use the same title. Queries without an authority return ambiguity rather than selecting the first result. Exercise the composition with the verified neighboring interfaces `classification_references.rs`, `commodity_references.rs`, `currency_references.rs`, `jurisdiction_references.rs`, `measurement_references.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
