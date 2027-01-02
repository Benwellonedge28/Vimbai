# Ownership

This file owns the planned `src/suspense/recognition.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Use authorized suspense account and qualifying unresolved amount; uncertain amount without accounting basis does not create a posting.

The Rust file is not present at the pinned baseline. [Current suspense.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/suspense.rs): The current clear route checks period and target account, then posts a pair of lines. Its default reference uses date, account and amount; qualified clearance also needs the underlying unresolved item identity.

Exact planned location: [pinned master](../../ACCOUNTING-DESIGN.md) line 1454; design only, not implementation or execution evidence.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Use authorized suspense account and qualifying unresolved amount; uncertain amount without accounting basis does not create a posting. Inputs carry the relevant `InvestigationId, EffectId, AccountId, ApprovalRevision, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Unknown amount is not a verified unresolved amount; distinguish supplied account reference and qualification. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
Verified unresolved balance and linked clearance approval
   ↓
Accounting suspense/recognition
   ↓
Suspense position or accounting intent
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Unknown original residual, excessive clearing or stale approval. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `InvestigationId, EffectId, AccountId, ApprovalRevision, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): One case has unknown value, one USD10 observed unresolved; neither claims posting without receipt.

Run [ACC105-13](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-13) plus a module-specific test for the following rule: Use authorized suspense account and qualifying unresolved amount; uncertain amount without accounting basis does not create a posting. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `suspense/recognition.rs`. Tested by `an_unknown_amount_is_not_posted`.
