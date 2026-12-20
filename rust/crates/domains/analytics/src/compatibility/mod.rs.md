<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility_adapter.rs`, `compatibility_report.rs`, `deprecation.rs`, `legacy_benchmark_request.rs`, `legacy_benchmark_response.rs`, `legacy_ratio_request.rs`, `legacy_ratio_response.rs`, `legacy_scorecard_response.rs`, `schema_compatibility.rs`, `version_negotiation.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 3368.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Legacy readers preserve published responses and records until explicit cutover. Label bounded or unqualified values without upgrading them. Verifying counts or totals cannot replace qualified identity reconciliation. Expose these mapped children: `compatibility_adapter.rs`, `compatibility_report.rs`, `deprecation.rs`, `legacy_benchmark_request.rs`, `legacy_benchmark_response.rs`, `legacy_ratio_request.rs`, `legacy_ratio_response.rs`, `legacy_scorecard_response.rs`, `schema_compatibility.rs`, `version_negotiation.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `compatibility_adapter.rs`, `compatibility_report.rs`, `deprecation.rs`, `legacy_benchmark_request.rs`, `legacy_benchmark_response.rs`, `legacy_ratio_request.rs`, `legacy_ratio_response.rs`, `legacy_scorecard_response.rs`, `schema_compatibility.rs`, `version_negotiation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
current API snapshots and qualified source records
   ↓
Src Compatibility interface composition
   ↓
migration reviewers and compatibility clients
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `MigrationBlocked`, `LegacyAmbiguous`, `MeaningChanged`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `LegacyId`, `Scope`, `LegacyPayload`, `MappingVersion`, `QualifiedStatus`, `ReviewRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Preserve the old 150-style benchmark number for replay, but map it to a performance index only when basis evidence supports that interpretation. Mismatched source links block migration even with equal totals. For this module, compare closure over `compatibility_adapter.rs`, `compatibility_report.rs`, `deprecation.rs`, `legacy_benchmark_request.rs`, `legacy_benchmark_response.rs`, `legacy_ratio_request.rs`, `legacy_ratio_response.rs`, `legacy_scorecard_response.rs`, `schema_compatibility.rs`, `version_negotiation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
