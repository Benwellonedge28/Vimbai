## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: each scheme carries its source in `schemes/scheme.rs`, and a Book's rows say who said it and when.

<!-- Src Provenance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `evidence.rs`, `licensing.rs`, `publication.rs`, `source_authority.rs`, `source_history.rs`, `source_reference.rs`, `verification_status.rs`. The pinned owner design declares `src/provenance/mod.rs` at line 815.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Schema validity and genuine owner evidence are distinct; retain unresolved inputs and refuse false zero or pass. Expose only the applicable mapped interfaces: `evidence.rs`, `licensing.rs`, `publication.rs`, `source_authority.rs`, `source_history.rs`, `source_reference.rs`, `verification_status.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `evidence.rs`, `licensing.rs`, `publication.rs`, `source_authority.rs`, `source_history.rs`, `source_reference.rs`, `verification_status.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
reviewed code source evidence and isolated fixtures
   ↓
Src Provenance interface composition
   ↓
verification and authorized diagnostics
~~~

# Scalability

No semantic limit is imposed on eligible provenance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnverified`, `NotRun`, `InputMalformed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_ref`, `scope_ref`, `input_revision`, `verification_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A valid formatted code belongs to an unverified source edition. Preserve evidence reference but refuse classification qualification. For this module, compare closure over `evidence.rs`, `licensing.rs`, `publication.rs`, `source_authority.rs`, `source_history.rs`, `source_reference.rs`, `verification_status.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
