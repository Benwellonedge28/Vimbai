# Ownership

This file owns the planned `src/measures/accounting_aggregates.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Aggregate qualified rows by declared accounting cut and currency rather than mixing currencies or accounting bases.

The Rust file is not present at the pinned baseline.

Exact planned location: [pinned master](../../ACCOUNTING-DESIGN.md) line 1519; design only, not implementation or execution evidence.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Aggregate qualified rows by declared accounting cut and currency rather than mixing currencies or accounting bases. Inputs carry the relevant `MeasureKind, LedgerCut, PolicyRevision, CoverageState, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Aggregate within one currency and exact accounting cut; mixed cut and currencies remain separate. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
Qualified journal and statement evidence
   ↓
Accounting measures/accounting_aggregates
   ↓
Versioned accounting measure
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Mismatched accounting bases or incomplete inputs. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `MeasureKind, LedgerCut, PolicyRevision, CoverageState, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): USD5 at cut C1 and USD10 at C2 plus EUR8 at C1 yield distinct groups.

Run [ACC105-04](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-04) plus a module-specific test for the following rule: Aggregate qualified rows by declared accounting cut and currency rather than mixing currencies or accounting bases. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `measures/accounting_aggregates.rs`. Tested by `cuts_and_currencies_are_separate_groups`.
