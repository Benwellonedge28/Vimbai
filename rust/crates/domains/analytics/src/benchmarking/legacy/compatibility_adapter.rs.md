<!-- Analytics compatibility adapter; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility adapter contract for Analytics `benchmarking/legacy`. Planned target `src/benchmarking/legacy/compatibility_adapter.rs` appears in the pinned master at source line 1136.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Legacy readers preserve published responses and records until explicit cutover. Label bounded or unqualified values without upgrading them. Verifying counts or totals cannot replace qualified identity reconciliation. Compatibility adapter retains original identifiers and wire values with provenance; ambiguous or lossy normalization blocks the qualified path.

# Integration

~~~text
current API snapshots and qualified source records
   ↓
Analytics compatibility adapter
   ↓
migration reviewers and compatibility clients
~~~

# Scalability

No semantic limit is imposed on eligible compatibility adapter inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `MigrationBlocked`, `LegacyAmbiguous`, `MeaningChanged`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `LegacyId`, `Scope`, `LegacyPayload`, `MappingVersion`, `QualifiedStatus`, `ReviewRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** Preserve the old 150-style benchmark number for replay, but map it to a performance index only when basis evidence supports that interpretation. Mismatched source links block migration even with equal totals. Separately verify this compatibility adapter read model reports unavailable rather than making an unqualified owner result appear complete.
