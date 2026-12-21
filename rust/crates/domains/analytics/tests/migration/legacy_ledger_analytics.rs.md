# Ownership

This file owns the legacy ledger analytics fixture for Analytics `tests/migration`. Planned target `tests/migration/legacy_ledger_analytics.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at pinned source line 3826.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Legacy readers preserve published responses and records until explicit cutover. Label bounded or unqualified values without upgrading them. Verifying counts or totals cannot replace qualified identity reconciliation. Use scoped synthetic fixtures for legacy ledger analytics; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

Legacy analytics outputs remain readable but cannot be silently requalified as current ledger-owner evidence when receipt or watermark is absent.

# Integration

```text
current API snapshots and qualified source records
   ↓
legacy ledger analytics
   ↓
migration reviewers and compatibility clients
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible legacy ledger analytics inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `MigrationBlocked`, `LegacyAmbiguous`, `MeaningChanged`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `LegacyId`, `Scope`, `LegacyPayload`, `MappingVersion`, `QualifiedStatus`, `ReviewRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): Read historical USD100 total with no original owner receipt, preserving value and legacy status; equal current USD100 total goes through independent current provenance.

Original acceptance context: Apply [S](../../ANALYTICS-ACCEPTANCE-151.md#s) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
