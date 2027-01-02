# Ownership

This file owns the planned `src/public_sector/reporting.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Reconcile budget versus actual from nominated cuts and disclose basis differences rather than overwrite either position.

The Rust file is not present at the pinned baseline.


Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1344; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Reconcile budget versus actual from nominated cuts and disclose basis differences rather than overwrite either position. Inputs carry the relevant `FundId, AuthorityRevision, FiscalPeriod, CommitmentId, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Budget-versus-actual comparison requires explicit compatible cut and measurement basis.

# Integration

```text
Accepted budget authority and eligible events
   ↓
Accounting public_sector/reporting
   ↓
Budgetary evidence or approved accounting treatment
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Uncovered authority or unreconciled financial / budget cut. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `FundId, AuthorityRevision, FiscalPeriod, CommitmentId, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific acceptance (NotRun): A budget source v1 and actual source v2 with unmatched period definitions show comparison incomplete rather than a computed variance.

Run [ACC105-08](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-08) plus a module-specific test for the following rule: Reconcile budget versus actual from nominated cuts and disclose basis differences rather than overwrite either position. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `public_sector/reporting.rs`. Tested by `mismatched_periods_give_no_variance`.
