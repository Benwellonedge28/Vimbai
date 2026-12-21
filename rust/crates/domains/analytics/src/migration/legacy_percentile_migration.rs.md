<!-- Analytics legacy percentile migration contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy percentile migration contract for Analytics `migration`. Planned target `src/migration/legacy_percentile_migration.rs` appears in the pinned master at source line 3330.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Legacy readers preserve published responses and records until explicit cutover. Label bounded or unqualified values without upgrading them. Verifying counts or totals cannot replace qualified identity reconciliation. Legacy percentile migration uses compatible unit/period/denominator evidence and a declared sign or direction convention. Incomplete input cannot become a numeric conclusion.

# Integration

~~~text
current API snapshots and qualified source records
   ↓
Analytics legacy percentile migration contract
   ↓
migration reviewers and compatibility clients
~~~

# Scalability

No semantic limit is imposed on eligible legacy percentile migration inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `MigrationBlocked`, `LegacyAmbiguous`, `MeaningChanged`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `LegacyId`, `Scope`, `LegacyPayload`, `MappingVersion`, `QualifiedStatus`, `ReviewRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** Preserve the old 150-style benchmark number for replay, but map it to a performance index only when basis evidence supports that interpretation. Mismatched source links block migration even with equal totals. Verify the legacy percentile migration result tracks its own scoped evidence; an unavailable owner result stays unresolved.
