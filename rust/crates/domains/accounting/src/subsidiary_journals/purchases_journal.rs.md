# Ownership

This file owns the planned `src/subsidiary_journals/purchases_journal.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Recognize supported purchases from accepted economic evidence and avoid duplicate liabilities on supplier retransmit.

The Rust file is not present at the pinned baseline.

Exact planned location: [pinned master](../../ACCOUNTING-DESIGN.md) line 661; design only, not implementation or execution evidence.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Recognize supported purchases from accepted economic evidence and avoid duplicate liabilities on supplier retransmit. Inputs carry the relevant `JournalPurpose, SourceId, EffectId, BookScope, Lines` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Accepted purchase identity is distinct from invoice retransmission and owner receipt. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
Approved economic facts
   ↓
Accounting subsidiary_journals/purchases_journal
   ↓
Ledger Services journal intent or confirmed outcome
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Unbalanced lines, wrong scope or divergent replay. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `JournalPurpose, SourceId, EffectId, BookScope, Lines` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Two copies of same supplier reference and qualified accepted item produce one observation with provenance, not two liabilities.

Run [ACC105-12](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-12) plus a module-specific test for the following rule: Recognize supported purchases from accepted economic evidence and avoid duplicate liabilities on supplier retransmit. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `subsidiary_journals/purchases_journal.rs`. Tested by `a_retransmitted_bill_is_not_a_second_liability`.
