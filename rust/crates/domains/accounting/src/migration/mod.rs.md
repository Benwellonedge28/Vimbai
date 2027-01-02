# Ownership

This file owns the planned `src/migration/mod.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Stage and verify import without changing active reporting or posting before an approved promotion.

The Rust file is not present at the pinned baseline.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1462; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Stage and verify import without changing active reporting or posting before an approved promotion. Inputs carry the relevant `SourceId, TargetId, MappingRevision, ManifestRef, LedgerCut` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Migration view retains original and target identities, historical cut and independently observed mapping coverage. Direct child contracts: `accounting_mapping.rs`, `cutover.rs`, `historical_balances.rs`, `historical_transactions.rs`, `opening_position.rs`, `reconciliation.rs`, `verification.rs`.

# Integration

```text
Accepted legacy export and candidate store
   ↓
Accounting migration/mod
   ↓
Reconciled opening position or cutover decision
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Orphan link, ID collision or unverified activation. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `SourceId, TargetId, MappingRevision, ManifestRef, LedgerCut` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Source records A,B expected but staged view includes A only; report missing B and incomplete migration evidence.

Run [ACC105-05](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-05) plus a module-specific test for the following rule: Stage and verify import without changing active reporting or posting before an approved promotion. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `migration.rs`.
