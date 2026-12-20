<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_allocation_reference.rs`, `legacy_department_contract.rs`, `legacy_department_fields.rs`, `legacy_financial_summary_reference.rs`, `legacy_hierarchy_mapping.rs`, `legacy_internal_bill_reference.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 3319.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`compatibility_validation`, `contract_version`, `deprecation`, `legacy_allocation_reference`, `legacy_department_contract`, `legacy_department_fields`, `legacy_financial_summary_reference`, `legacy_hierarchy_mapping`, `legacy_internal_bill_reference`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_allocation_reference.rs`, `legacy_department_contract.rs`, `legacy_department_fields.rs`, `legacy_financial_summary_reference.rs`, `legacy_hierarchy_mapping.rs`, `legacy_internal_bill_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Existing API responses and stored legacy facts
   ↓
Src Compatibility interface composition
   ↓
Compatibility and qualified consumers
~~~

# Scalability

No semantic limit is imposed on valid compatibility records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by source namespace, scoped stable key and effective interval. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stage separate output and never delete the old edition during comparison. Keep manifest and durable checkpoints for rollback.

# Errors

Use typed outcomes for AmbiguousMapping / MissingReference / SemanticMismatch / ActivationBlocked. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `legacy_contract`, `record_ref`, `field_presence`, `source_revision`, `evidence_state`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Compatibility and cutover (NotRun). Two same-named departments have distinct stable IDs in the same Book. Import the same row count and USD total but map a historical allocation receipt to the wrong department. Block target activation; preserve source and re-run against a revised explicit mapping. Confirm old headcount control still returns equal shares where legacy does, and don't present it as measured allocation. For this module, compare closure over `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_allocation_reference.rs`, `legacy_department_contract.rs`, `legacy_department_fields.rs`, `legacy_financial_summary_reference.rs`, `legacy_hierarchy_mapping.rs`, `legacy_internal_bill_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
