<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `duplicate_resolution.rs`, `external_register_import.rs`, `fraction_conversion.rs`, `historical_import.rs`, `legacy_group_ownership.rs`, `legacy_partnerships.rs`, `legacy_share_classes.rs`, `legacy_share_events.rs`, `legacy_share_registry.rs`, `migration_validation.rs`. The pinned owner design declares `src/migration/mod.rs` at line 823.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `duplicate_resolution`, `external_register_import`, `fraction_conversion`, `historical_import`, `legacy_group_ownership`, `legacy_partnerships`, `legacy_share_classes`, `legacy_share_events`, `legacy_share_registry`, `migration_validation`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Expose each previously verified child interface only in its declared role: `duplicate_resolution.rs`, `external_register_import.rs`, `fraction_conversion.rs`, `historical_import.rs`, `legacy_group_ownership.rs`, `legacy_partnerships.rs`, `legacy_share_classes.rs`, `legacy_share_events.rs`, `legacy_share_registry.rs`, `migration_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
Legacy Equity, Partnerships and Group Accounting
   ↓
Src Migration module boundary
   ↓
Ownership cutover gate
~~~

# Scalability

No semantic limit is imposed on eligible migration records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned source edition, stable mapping key and deterministic fixture sequence. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stage upgrades in isolation and keep original source intact. Use safe Rust, bounded fixtures and reproducible running budgets.

# Errors

Use typed MappingAmbiguous / ReceiptMismatch / ActivationBlocked / NotRun outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `legacy_ref`, `target_ref`, `mapping_rev`, `source_edition`, `disposition`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Migration mismatch and measured scalability (NotRun). Import same counts and quantities with one legacy class mapped to wrong stable issuer; block activation. Preserve legacy responses and immutable historical source. For projected scale, record seed, dataset and configuration, compare correctness against small reference and vary breadth/depth plus restriction mix before interpreting benchmarks. In a synthetic composition fixture, import each previously qualified child (`duplicate_resolution.rs`, `external_register_import.rs`, `fraction_conversion.rs`, `historical_import.rs`, `legacy_group_ownership.rs`, `legacy_partnerships.rs`, `legacy_share_classes.rs`, `legacy_share_events.rs`, `legacy_share_registry.rs`, `migration_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
