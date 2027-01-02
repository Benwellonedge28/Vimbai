# Ownership

This file owns the planned `src/reconciliation/intercompany/differences.rs` responsibility in the [Accounting design](../../../ACCOUNTING-DESIGN.md). Classify FX, cutoff, scope and quantity differences separately; no automatic correction to either member ledger.

The Rust file is not present at the pinned baseline. [Current bank_reconciliation.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/bank_reconciliation.rs): The current matcher requires equal signed amount, visits statement rows in their input order, and keeps the first candidate when the rank ties. Preserve route compatibility while exposing ambiguity in the qualified path.


Exact planned placement: [pinned master](../../../ACCOUNTING-DESIGN.md) at source line 1066; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Classify FX, cutoff, scope and quantity differences separately; no automatic correction to either member ledger. Inputs carry the relevant `SessionId, SourceCut, LedgerCut, MatchId, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Difference classification retains basis and cutoff mismatch separately from amount mismatch.

# Integration

```text
Independent ledger and external or subsidiary evidence
   ↓
Accounting reconciliation/intercompany/differences
   ↓
Scoped match result and approval candidate
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Tied candidate, uncovered population or stale approval. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `SessionId, SourceCut, LedgerCut, MatchId, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific acceptance (NotRun): Two member records have matching nominal amount but distinct cutoff; report cutoff difference instead of zero reconciliation.

Run [ACC105-09](../../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-09) plus a module-specific test for the following rule: Classify FX, cutoff, scope and quantity differences separately; no automatic correction to either member ledger. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `reconciliation/intercompany/differences.rs`. Tested by `differences_are_classed`.
