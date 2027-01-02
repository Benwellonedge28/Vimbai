# Ownership

This file owns the planned `src/measures/gross_profit.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Use qualified recognized revenue and comparable cost of sales; missing cost coverage makes the subtotal incomplete, not equal to revenue.

The Rust file is not present at the pinned baseline.

Exact planned location: [pinned master](../../ACCOUNTING-DESIGN.md) line 1520; design only, not implementation or execution evidence.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Use qualified recognized revenue and comparable cost of sales; missing cost coverage makes the subtotal incomplete, not equal to revenue. Inputs carry the relevant `MeasureKind, LedgerCut, PolicyRevision, CoverageState, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Missing cost evidence yields incomplete subtotal, not revenue treated as profit. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
Qualified journal and statement evidence
   ↓
Accounting measures/gross_profit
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

File-specific proposed acceptance (NotRun): Revenue USD100 with no cost coverage stays incomplete; separate verified USD60 cost permits USD40 subtotal.

Run [ACC105-04](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-04) plus a module-specific test for the following rule: Use qualified recognized revenue and comparable cost of sales; missing cost coverage makes the subtotal incomplete, not equal to revenue. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `measures/gross_profit.rs`. Tested by `no_cost_is_incomplete`.
