# Ownership

This file owns the planned `src/subsidiary_journals/journal_classification.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Choose posting purpose by approved rule version while preserving legacy observable source labels.

The Rust file is not present at the pinned baseline.

Exact planned location: [pinned master](../../ACCOUNTING-DESIGN.md) line 666; design only, not implementation or execution evidence.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Choose posting purpose by approved rule version while preserving legacy observable source labels. Inputs carry the relevant `JournalPurpose, SourceId, EffectId, BookScope, Lines` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Preserve supplied classification edition and source label separately. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
Approved economic facts
   ↓
Accounting subsidiary_journals/journal_classification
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

File-specific proposed acceptance (NotRun): Label Sale maps differently under editions E1 and E2; retain observed classification version, not overwrite.

Run [ACC105-12](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-12) plus a module-specific test for the following rule: Choose posting purpose by approved rule version while preserving legacy observable source labels. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `subsidiary_journals/journal_classification.rs`. Tested by `each_edition_keeps_its_own_classification`.
