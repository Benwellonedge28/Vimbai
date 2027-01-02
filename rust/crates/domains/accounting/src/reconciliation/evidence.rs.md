# Ownership

This file owns the planned `src/reconciliation/evidence.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Persist join evidence with source identity, effective date and comparison reasoning without duplicating private payloads.

The Rust file is not present at the pinned baseline. [Current bank_reconciliation.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/bank_reconciliation.rs): The current matcher requires equal signed amount, visits statement rows in their input order, and keeps the first candidate when the rank ties. Preserve route compatibility while exposing ambiguity in the qualified path.


Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1045; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Persist join evidence with source identity, effective date and comparison reasoning without duplicating private payloads. Inputs carry the relevant `SessionId, SourceCut, LedgerCut, MatchId, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Persist both comparison-member identities and evidence references, not only their values.

# Integration

```text
Independent ledger and external or subsidiary evidence
   ↓
Accounting reconciliation/evidence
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

File-specific acceptance (NotRun): Synthetic join uses bank B1 and ledger L1; replacing either identity while keeping values equal produces distinct join evidence.

Run [ACC105-09](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-09) plus a module-specific test for the following rule: Persist join evidence with source identity, effective date and comparison reasoning without duplicating private payloads. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `reconciliation/evidence.rs`. Tested by `a_match_keeps_its_reason`.
