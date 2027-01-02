# Ownership

This file owns the planned `src/public_sector/mod.rs` responsibility in the [Accounting design](../../ACCOUNTING-DESIGN.md). Compose configured public-sector accounting with approved framework context without inventing statutory requirements.

The Rust file is not present at the pinned baseline.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1336; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Compose configured public-sector accounting with approved framework context without inventing statutory requirements. Inputs carry the relevant `FundId, AuthorityRevision, FiscalPeriod, CommitmentId, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Public-sector view keeps appropriation, actual recorded expense and independent application evidence separate. Direct child contracts: `appropriations.rs`, `budgetary_accounting.rs`, `commitments.rs`, `encumbrances.rs`, `non_exchange_revenue.rs`, `public_assets.rs`, `reporting.rs`, `transfers.rs`.

# Integration

```text
Accepted budget authority and eligible events
   ↓
Accounting public_sector/mod
   ↓
Budgetary evidence or approved accounting treatment
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Uncovered authority or unreconciled financial / budget cut. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `FundId, AuthorityRevision, FiscalPeriod, CommitmentId, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Fixture appropriation 100 and actual recorded 20 without distribution evidence; preserve separate amounts and outcome unknown.

Run [ACC105-08](../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-08) plus a module-specific test for the following rule: Compose configured public-sector accounting with approved framework context without inventing statutory requirements. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `public_sector.rs`.
