# diagnostics/integrity_status.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. `GET /currencies/register` tells the number and the identity of the list in use; number 0 is the built-in one.

<!-- Currency integrity status contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the integrity status contract for Currency `diagnostics`. The planned target `src/diagnostics/integrity_status.rs` appears in the pinned master at source line 588.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Verify semantic identity and numeric kind as well as syntax. Treat missing quote, explicitly zero input and unsupported code separately without claiming a new result. For integrity status, keep independent source evidence, lineage and verification status. Valid syntax, supplier claims and partial matches never mark acceptance by themselves.

# Integration

~~~text
direct source observations and isolated fixtures
   ↓
Currency integrity status contract
   ↓
scoped verification and reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible integrity status work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCurrency`, `EvidenceIncomplete`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_code`, `canonical_id`, `evidence_ref`, `verification_kind`, `source_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Verify that unknown code cannot be posted with the compatibility display scale and a known zero amount stays exact without inventing an FX rate. Verify the integrity status result tracks its own scoped evidence; an unavailable owner result stays unresolved.
