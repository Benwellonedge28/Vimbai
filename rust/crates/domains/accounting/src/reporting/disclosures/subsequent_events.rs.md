<!-- Accounting subsequent events contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/reporting/disclosures/subsequent_events.rs` responsibility in the Accounting design. Distinguish approved adjusting and nonadjusting treatment using explicit reporting and authorization dates. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization; no external dispatch, physical control, or financial effect.

# Invariants

Distinguish approved adjusting and nonadjusting treatment using explicit reporting and authorization dates. Inputs carry the relevant `StatementKind, CoverageState, LedgerCut, PolicyRevision, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

# Integration

~~~text
Qualified Accounting facts and ledger receipts
   ↓
Accounting subsequent events contract
   ↓
Accounting statement inputs or validated disclosure
~~~

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Unbalanced trial or incomplete evidence; contradictory report cut. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `StatementKind, CoverageState, LedgerCut, PolicyRevision, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

**Proposed; NotRun.** **Reporting / NotRun.** Two trial balances sum to USD 100 debit and USD 100 credit. One omits a balanced USD 20 entry required by the coverage manifest; only the complete view may be marked complete. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for subsequent events from another Book or owner revision. The current subsequent events evidence must not qualify, even with equal values; neither record is rewritten.

## As built, 2027-01-02

Built in `reporting/disclosures/subsequent_events.rs`. Tested by `the_window_and_the_condition_decide`.
