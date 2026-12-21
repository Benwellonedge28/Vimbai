# Ownership

This file owns the environmental fixture for Analytics `tests/integration`. Planned target `tests/integration/environmental.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 3790.

Exact planned placement: [pinned master](../../ANALYTICS-DESIGN.md) at source line 3790; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Respect Accounting treatment and exact source amounts. Posting, report acceptance and elapsed time have independent evidence. Do not treat a candidate, provisional or unposted record as a verified actual; do not recompute an authoritative ledger. Use scoped synthetic fixtures for environmental; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

Reconciliation rule: Verify only the supplied toy assessment-record metadata and observation coverage; no physical or environmental operation or judgement.

# Integration

```text
Accounting and Ledger Services qualified datasets
   ↓
environmental
   ↓
read-only financial analysis
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible environmental inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ReceiptMissing`, `AccountingBasisMismatch`, `UnknownCutoff`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `LedgerReceiptRef`, `StatementEdition`, `AccountId`, `SourceVersion`, `Currency`, `Cutoff`, `Qualification`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): A fictional analytics port supplies two document references E1 and E2 but E2's edition is missing; consumer preserves E1 and E2 and marks coverage incomplete.

Apply [H](../../ANALYTICS-ACCEPTANCE-151.md#h) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
