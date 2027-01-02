<!-- Accounting trading account contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/reporting/statements/trading_account/mod.rs` responsibility in the Accounting design. Publish approved trading view states without allowing a trading statement to originate stock or cash records. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization; no external dispatch, physical control, or financial effect.

# Invariants

Publish approved trading view states without allowing a trading statement to originate stock or cash records. Inputs carry the relevant `StatementKind, CoverageState, LedgerCut, PolicyRevision, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

# Integration

~~~text
Qualified Accounting facts and ledger receipts
   ↓
Accounting trading account contract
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

**Proposed; NotRun.** **Reporting / NotRun.** Two trial balances sum to USD 100 debit and USD 100 credit. One omits a balanced USD 20 entry required by the coverage manifest; only the complete view may be marked complete. Separate synthetic fixture: Sales USD85 and other expenses USD10 are verified but inventory issue cost is unavailable; no USD75 gross or net trading result can qualify.

## As built, 2027-01-02

Built in `reporting/statements/trading_account.rs`.
