# Ownership

This file owns the planned `src/ageing/configuration.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Version positive increasing bucket boundaries and define explicit terminal bucket and undated disposition.

The Rust file is not present at the pinned baseline. [Current aged_payables.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/aged_payables.rs): The route requests up to 5,000 bill and disbursement records each and uses the newest readable bill or payment date when no cutoff was supplied.

Exact planned location: [pinned master](../../ACCOUNTING-DESIGN.md) line 1018; design only, not implementation or execution evidence.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Version positive increasing bucket boundaries and define explicit terminal bucket and undated disposition. Inputs carry the relevant `ItemId, DueDate, AsOf, BucketPolicyRevision, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Preserve versioned increasing boundaries, terminal and undated classifications; invalid overlap remains unqualified. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
Trade open-item feed
   ↓
Accounting ageing/configuration
   ↓
AgeingView
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Unqualified due date or inconsistent cutoff. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `ItemId, DueDate, AsOf, BucketPolicyRevision, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Boundaries 10,10 are rejected; valid 10,20 sends age 25 to terminal and unavailable date to undated.

Run [ACC105-01](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-01) plus a module-specific test for the following rule: Version positive increasing bucket boundaries and define explicit terminal bucket and undated disposition. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `ageing/configuration.rs`. Tested by `repeated_boundaries_are_refused`.
