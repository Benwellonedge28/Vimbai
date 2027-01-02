# Ownership

This file owns the planned `src/payables/settlements.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Record admitted payment evidence and subsequent application as distinct; unknown bank finality remains pending without resubmission.

The Rust file is not present at the pinned baseline. [Current aged_payables.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/aged_payables.rs): The age view obtains open bills through the same open_bills routine used for facts and excludes void bills from its dated rows.


Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1008; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Record admitted payment evidence and subsequent application as distinct; unknown bank finality remains pending without resubmission. Inputs carry the relevant `SupplierId, BillId, AllocationId, EffectiveDate, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Settlement observations do not imply applied creditor-control records.

# Integration

```text
Accepted bills and settlement observations
   ↓
Accounting payables/settlements
   ↓
Supplier open item or payable intent
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Unapplied or ambiguous settlement; over-allocation. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `SupplierId, BillId, AllocationId, EffectiveDate, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific acceptance (NotRun): A synthetic bank observation USD 10 has no supplier allocation; keep payable unchanged and observation unapplied.

Run [ACC105-06](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-06) plus a module-specific test for the following rule: Record admitted payment evidence and subsequent application as distinct; unknown bank finality remains pending without resubmission. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `payables/settlements.rs`. Tested by `unknown_finality_stays_pending`.
