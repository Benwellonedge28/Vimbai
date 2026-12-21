# Petty Cash

**Component:** treasury. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/TREASURY-DESIGN.md#L1225), pinned Git blob 01d7d8a63e57342b4b0e9811d26d98b80eb267f7. [Reconciled master](../TREASURY-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Version scoped fund/voucher terms, source evidence, exact currency and authorization scope. No disbursement from record creation.

## Authority and qualified outcomes

Treasury observes positions and models alternatives. No custody, deal execution, payment initiation, financial posting or legal determination. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Treasury T1: one exact scoped cash observation and one named dated scenario at the same currency/cut. Show claimed spend, approval and observed/recognized effect separately; equivalent replay cannot post a new amount. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


# Ownership

This file owns petty cash evidence and reconciliation.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 56 source observation at 2187ba166dcc (blob 90326bfd7eccf0ee6c84d8e0b4f66d66c93c11b0): The design addresses petty cash separately from owned bank positions.
Proposed qualified behavior: Voucher ties to user-held cash and approved local record; independently review count difference and never infer external transfers.

Observed pinned source `rust/crates/domains/treasury/src/petty_cash.rs:629` (`pub fn fund_report(`): Fund report groups recorded transaction rows by category after optional date filtering.

Reconciliation rule: Fund report must state source period and retain each contributing record identity; a total is not independent confirmation of cash custody.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
petty cash evidence and reconciliation
   ↓
qualified reconciliation and treasury consumers
```

# Scalability

No semantic limit is imposed on qualified accounts, source lines or historical revisions. Apply explicit budgets and never silently truncate.

# Determinism

Pin approved revisions, units, method and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

# Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

# Testing

File-specific proposed acceptance (NotRun): Synthetic category has two source rows within the requested interval and one outside; report lists only two and does not claim verified drawer balance.

Proposed acceptance IDs LQX03, LQX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
