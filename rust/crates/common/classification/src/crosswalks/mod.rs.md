## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Following mappings from one edition into another.

<!-- Src Crosswalks interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `correspondence_table.rs`, `coverage.rs`, `crosswalk.rs`, `crosswalk_definition.rs`, `crosswalk_query.rs`, `source_revision.rs`, `target_revision.rs`, `verification.rs`. The pinned owner design declares `src/crosswalks/mod.rs` at line 575.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

One-to-many or inexact mappings require explicit relationship and completeness. Hierarchy stages cannot double-count a member or make an inferred classification authoritative. Expose only the applicable mapped interfaces: `correspondence_table.rs`, `coverage.rs`, `crosswalk.rs`, `crosswalk_definition.rs`, `crosswalk_query.rs`, `source_revision.rs`, `target_revision.rs`, `verification.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `correspondence_table.rs`, `coverage.rs`, `crosswalk.rs`, `crosswalk_definition.rs`, `crosswalk_query.rs`, `source_revision.rs`, `target_revision.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified source categories and approved crosswalk
   ↓
Src Crosswalks interface composition
   ↓
classification consumers and review
~~~

# Scalability

No semantic limit is imposed on eligible crosswalks module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingIncomplete`, `CycleDetected`, `NonEquivalent`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_code`, `target_code`, `mapping_revision`, `relationship_kind`, `coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. One source maps to two targets without allocation weights. Keep an unresolved mapping and do not duplicate its amount in target rollups. For this module, compare closure over `correspondence_table.rs`, `coverage.rs`, `crosswalk.rs`, `crosswalk_definition.rs`, `crosswalk_query.rs`, `source_revision.rs`, `target_revision.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
