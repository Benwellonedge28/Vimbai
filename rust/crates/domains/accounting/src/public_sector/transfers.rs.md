# Ownership

This file owns the planned `src/public_sector/transfers.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Keep authorization, conditions, posting, release and independently observed settlement as separate evidence.

The Rust file is not present at the pinned baseline.


Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1342; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Keep authorization, conditions, posting, release and independently observed settlement as separate evidence. Inputs carry the relevant `FundId, AuthorityRevision, FiscalPeriod, CommitmentId, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Documented transfer authorization, observed outcome and posted record are separate statuses.

# Integration

```text
Accepted budget authority and eligible events
   ↓
Accounting public_sector/transfers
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

File-specific acceptance (NotRun): A synthetic authorization T exists without settlement or ledger receipt; return authorization only and no applied amount.

Run [ACC105-08](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-08) plus a module-specific test for the following rule: Keep authorization, conditions, posting, release and independently observed settlement as separate evidence. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `public_sector/transfers.rs`. Tested by `an_authorisation_applies_nothing_alone`.
