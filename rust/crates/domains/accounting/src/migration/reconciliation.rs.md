# Ownership

This file owns the planned `src/migration/reconciliation.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Compare old and candidate balances plus independent source-to-target joins; quarantine collisions and orphan references.

The Rust file is not present at the pinned baseline.


Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1467; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Compare old and candidate balances plus independent source-to-target joins; quarantine collisions and orphan references. Inputs carry the relevant `SourceId, TargetId, MappingRevision, ManifestRef, LedgerCut` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Aggregate equality alone does not establish complete migrated lineage.

# Integration

```text
Accepted legacy export and candidate store
   ↓
Accounting migration/reconciliation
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

File-specific acceptance (NotRun): Two sets sum to USD 20 but one source row has different ID; return lineage discrepancy.

Run [ACC105-05](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-05) plus a module-specific test for the following rule: Compare old and candidate balances plus independent source-to-target joins; quarantine collisions and orphan references. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `migration/reconciliation.rs`. Tested by `matching_totals_can_hide_lineage_differences`.
