# Ownership

This file owns the planned `src/reconciliation/subledger/payables.rs` responsibility in the [Accounting design](../../../ACCOUNTING-DESIGN.md). Verify supplier bill, adjustment and settlement application totals against creditor-control entries without hiding unmatched suppliers.

The Rust file is not present at the pinned baseline. [Current bank_reconciliation.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/bank_reconciliation.rs): The current matcher requires equal signed amount, visits statement rows in their input order, and keeps the first candidate when the rank ties. Preserve route compatibility while exposing ambiguity in the qualified path.


Exact planned placement: [pinned master](../../../ACCOUNTING-DESIGN.md) at source line 1058; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Verify supplier bill, adjustment and settlement application totals against creditor-control entries without hiding unmatched suppliers. Inputs carry the relevant `SessionId, SourceCut, LedgerCut, MatchId, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Creditor reconciliation retains per-supplier lineage, not only control total.

# Integration

```text
Independent ledger and external or subsidiary evidence
   ↓
Accounting reconciliation/subledger/payables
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

File-specific acceptance (NotRun): Two sources both total USD 30 but supplier assignment differs; return specific supplier discrepancy.

Run [ACC105-09](../../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-09) plus a module-specific test for the following rule: Verify supplier bill, adjustment and settlement application totals against creditor-control entries without hiding unmatched suppliers. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.


## Reconciled prior alias requirements (design only; NotRun)

<!-- Accounting payables contract; planned design only, no implementation claimed. -->

## Ownership

This file owns the payables contract for Accounting `reconciliation/subledger`. The planned target `src/reconciliation/subledger/payables.rs` appears in the pinned master at source line 1058.

## Does not own

This file does not own budget availability, stock, contract authority, banking settlement, cost attribution formulas, access grants or independent proofs of ledger commitment; no external dispatch, physical control, or financial effect.

## Invariants

Preserve qualifying owner identity, currency, period, source linkage and unmatched remainder. No arbitrary first match. Internal settlement status, Bank statement arrival and applied ledger result are independent. Keep payables attached to the named reconciliation / subledger record and its scoped validity; distinguish missing, requested, accepted and independently verified.

## Integration

~~~text
bank, subledger, scoped ledger receipts and qualified counterparties
   ↓
Accounting payables contract
   ↓
Accounting reconciliation and exception review
~~~

## Scalability

No semantic limit is imposed on eligible payables work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

## Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

## Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

## Errors

Return `MatchAmbiguous`, `CurrencyMismatch`, `AdjustmentUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

## Serialization

Version `StatementLineId`, `SourceEntryId`, `Currency`, `Scope`, `SnapshotId`, `MatchStatus`, `AdjustmentRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

## Testing

**Proposed; NotRun.** Two USD 30 statement rows share a reference. Do not match the first automatically, and do not treat an unqualified USD 30 observation as applied or posted. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped payables evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `reconciliation/subledger/payables.rs`. Tested by `an_unmatched_supplier_is_named`.
