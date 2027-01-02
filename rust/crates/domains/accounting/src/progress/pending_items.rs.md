# Ownership

This file owns the planned `src/progress/pending_items.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Distinguish missing records, pending approval, submission ambiguity and mismatches with specific next action.

The Rust file is not present at the pinned baseline.

Exact planned location: [pinned master](../../ACCOUNTING-DESIGN.md) line 1510; design only, not implementation or execution evidence.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Distinguish missing records, pending approval, submission ambiguity and mismatches with specific next action. Inputs carry the relevant `BookScope, WorkItemId, EvidenceCut, Stage, BlockerCode` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Different unresolved evidence categories have distinct record references and preserve state history. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
Accounting workflow and verified evidence tracker
   ↓
Accounting progress/pending_items
   ↓
Progress or reporting readiness projection
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Unknown result or stale evidence cut. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `BookScope, WorkItemId, EvidenceCut, Stage, BlockerCode` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): A missing fact, B pending review, C unknown owner outcome yield three distinct rows.

Run [ACC105-07](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-07) plus a module-specific test for the following rule: Distinguish missing records, pending approval, submission ambiguity and mismatches with specific next action. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `progress/pending_items.rs`. Tested by `each_kind_has_its_own_next_step`.
