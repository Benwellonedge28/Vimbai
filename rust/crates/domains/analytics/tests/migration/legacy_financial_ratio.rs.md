<!-- Legacy Financial Ratio; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy financial ratio fixture for Analytics `tests/migration`. Planned target `tests/migration/legacy_financial_ratio.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 3823. The pinned owner design declares `tests/migration/legacy_financial_ratio.rs` at line 3823.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Legacy readers preserve published responses and records until explicit cutover. Label bounded or unqualified values without upgrading them. Verifying counts or totals cannot replace qualified identity reconciliation. Use scoped synthetic fixtures for legacy financial ratio; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

# Integration

~~~text
current API snapshots and qualified source records
   ↓
Legacy Financial Ratio
   ↓
migration reviewers and compatibility clients
~~~

# Scalability

No semantic limit is imposed on eligible legacy financial ratio inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `MigrationBlocked`, `LegacyAmbiguous`, `MeaningChanged`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `LegacyId`, `Scope`, `LegacyPayload`, `MappingVersion`, `QualifiedStatus`, `ReviewRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Preserve the old 150-style benchmark number for replay, but map it to a performance index only when basis evidence supports that interpretation. Mismatched source links block migration even with equal totals. At the legacy financial ratio boundary, verify that use scoped synthetic fixtures for legacy financial ratio; record authorized query, complete baseline, exact expected value and a negative case. Record unfinished coverage separately.
