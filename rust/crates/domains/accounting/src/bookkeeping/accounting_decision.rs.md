# Ownership

This file owns the planned `src/bookkeeping/accounting_decision.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Identify posting, nonposting, deferred or rejected disposition and preserve the explaining policy decision ID.

The Rust file is not present at the pinned baseline. [Current bookkeeping.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/bookkeeping.rs): Existing Book-scoped routes include petty cash, bank reconciliation, statement of affairs, capital calculations, control accounts, receipts and payments, single-entry conversion, and profit estimation.

Exact planned location: [pinned master](../../ACCOUNTING-DESIGN.md) line 620; design only, not implementation or execution evidence.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Identify posting, nonposting, deferred or rejected disposition and preserve the explaining policy decision ID. Inputs carry the relevant `SourceEventId, FactRevision, BookScope, EffectId, ApprovalRef` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Distinct disposition states retain explaining policy edition and original effect reference. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
Qualified source event and approval
   ↓
Accounting bookkeeping/accounting_decision
   ↓
Accounting intent or operation outcome
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Stale approval, unresolved submit or ambiguous source. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `SourceEventId, FactRevision, BookScope, EffectId, ApprovalRef` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Two decisions nonposting and deferred for same amount remain distinguishable; no committed result.

Run [ACC105-02](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-02) plus a module-specific test for the following rule: Identify posting, nonposting, deferred or rejected disposition and preserve the explaining policy decision ID. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `bookkeeping/accounting_decision.rs`. Tested by `every_decision_is_explained`.
