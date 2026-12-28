# provenance/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares `source_reference`. It holds no logic.

<!-- Src Provenance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `evidence.rs`, `field_provenance.rs`, `licensing.rs`, `publication.rs`, `source_authority.rs`, `source_history.rs`, `source_id.rs`, `source_reference.rs`, `verification_status.rs`. The pinned owner design declares `src/provenance/mod.rs` at line 528.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Verify semantic identity and numeric kind as well as syntax. Treat missing quote, explicitly zero input and unsupported code separately without claiming a new result. Expose only the applicable mapped interfaces: `evidence.rs`, `field_provenance.rs`, `licensing.rs`, `publication.rs`, `source_authority.rs`, `source_history.rs`, `source_id.rs`, `source_reference.rs`, `verification_status.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `evidence.rs`, `field_provenance.rs`, `licensing.rs`, `publication.rs`, `source_authority.rs`, `source_history.rs`, `source_id.rs`, `source_reference.rs`, `verification_status.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
direct source observations and isolated fixtures
   ↓
Src Provenance interface composition
   ↓
scoped verification and reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible provenance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCurrency`, `EvidenceIncomplete`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_code`, `canonical_id`, `evidence_ref`, `verification_kind`, `source_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Verify that unknown code cannot be posted with the compatibility display scale and a known zero amount stays exact without inventing an FX rate. For this module, compare closure over `evidence.rs`, `field_provenance.rs`, `licensing.rs`, `publication.rs`, `source_authority.rs`, `source_history.rs`, `source_id.rs`, `source_reference.rs`, `verification_status.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
