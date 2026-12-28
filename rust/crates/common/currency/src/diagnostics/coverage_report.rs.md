# diagnostics/coverage_report.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

For the ordinary money in use on a day: how many there are, and which have no place, issuer, sign or notes on record.

| Rule | Where it is tested |
| --- | --- |
| What is missing is named, and money that ended is not missed | `what_is_missing_is_named` |

Answered at `GET /currencies/register`.

<!-- Currency coverage report contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the coverage report contract for Currency `diagnostics`. The planned target `src/diagnostics/coverage_report.rs` appears in the pinned master at source line 587.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Verify semantic identity and numeric kind as well as syntax. Treat missing quote, explicitly zero input and unsupported code separately without claiming a new result. For coverage report, bound the diagnostics record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
direct source observations and isolated fixtures
   ↓
Currency coverage report contract
   ↓
scoped verification and reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible coverage report work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCurrency`, `EvidenceIncomplete`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_code`, `canonical_id`, `evidence_ref`, `verification_kind`, `source_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Verify that unknown code cannot be posted with the compatibility display scale and a known zero amount stays exact without inventing an FX rate. Verify the coverage report result tracks its own scoped evidence; an unavailable owner result stays unresolved.
