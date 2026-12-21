<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `cutover.rs`, `historical_preservation.rs`, `identifier_mapping.rs`, `legacy_checksum_migration.rs`, `legacy_compliance_migration.rs`, `legacy_confidence_migration.rs`, `legacy_engagement_migration.rs`, `legacy_event_migration.rs`, `legacy_finding_migration.rs`, `legacy_lineage_migration.rs`, `legacy_sample_migration.rs`, `legacy_sequence_migration.rs`, `legacy_version_migration.rs`, `migration_evidence.rs`, `migration_plan.rs`, `reconciliation.rs`, `rollback.rs`, `source_inventory.rs`. The pinned owner design declares `src/migration/mod.rs` at line 3848.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Retain original legacy rows and public behavior until qualified consumers have a versioned migration. Archived display defects remain labelled historic; they cannot be advertised as correct new results. Expose only the mapped child interfaces from this root: `cutover.rs`, `historical_preservation.rs`, `identifier_mapping.rs`, `legacy_checksum_migration.rs`, `legacy_compliance_migration.rs`, `legacy_confidence_migration.rs`, `legacy_engagement_migration.rs`, `legacy_event_migration.rs`, `legacy_finding_migration.rs`, `legacy_lineage_migration.rs`, `legacy_sample_migration.rs`, `legacy_sequence_migration.rs`, `legacy_version_migration.rs`, `migration_evidence.rs`, `migration_plan.rs`, `reconciliation.rs`, `rollback.rs`, `source_inventory.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `cutover.rs`, `historical_preservation.rs`, `identifier_mapping.rs`, `legacy_checksum_migration.rs`, `legacy_compliance_migration.rs`, `legacy_confidence_migration.rs`, `legacy_engagement_migration.rs`, `legacy_event_migration.rs`, `legacy_finding_migration.rs`, `legacy_lineage_migration.rs`, `legacy_sample_migration.rs`, `legacy_sequence_migration.rs`, `legacy_version_migration.rs`, `migration_evidence.rs`, `migration_plan.rs`, `reconciliation.rs`, `rollback.rs`, `source_inventory.rs`. Importing the group dispatches no work.

# Integration

~~~text
existing interfaces and preserved snapshots
   ↓
Src Migration module boundary
   ↓
compatibility and cutover owners
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `MigrationBlocked`, `LegacyAmbiguous`, `ScopeMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `LegacyId`, `Scope`, `AdapterEdition`, `SourceRevision`, `MappingRef`, `Outcome`, `CompatibilityLabel`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. A stored historic string says 9500% while the original confidence input was 95%. Demonstrate legacy replay unchanged and separately produce 95% from qualified input in the new route. Unknown inputs never receive guessed confidence. In a synthetic composition fixture, import each previously qualified child (`cutover.rs`, `historical_preservation.rs`, `identifier_mapping.rs`, `legacy_checksum_migration.rs`, `legacy_compliance_migration.rs`, `legacy_confidence_migration.rs`, `legacy_engagement_migration.rs`, `legacy_event_migration.rs`, `legacy_finding_migration.rs`, `legacy_lineage_migration.rs`, `legacy_sample_migration.rs`, `legacy_sequence_migration.rs`, `legacy_version_migration.rs`, `migration_evidence.rs`, `migration_plan.rs`, `reconciliation.rs`, `rollback.rs`, `source_inventory.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
