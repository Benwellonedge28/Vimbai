# financial caching

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 98. Documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/cache/CACHE-DESIGN.md#L3189) · Git blob 6464672ac725def6958818cde291a77cab7040d3. [Reconciled master](../../CACHE-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Carry exact currency, amount, owner cut and evidence classification; only canonical qualified value may be labeled current numbers.

## Existing behavior and boundary

The pinned Cache read path marks hits as touched, removes expired entries and reports expired/missing as a miss. Preserve those existing response and Cache-only effects in the legacy profile; labeled stale reads are an independent target capability, not a fallback. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/cache/src/cache.rs#L92).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

A failed financial lookup never yields zero; stale advisory results never authorize a journal or financial approval.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


# Ownership

This file owns financial projection cache semantics.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 42 source observation at 2187ba166dcc (blob cd065438b194d5a5c25697e71c22e3befd3615cf): Financial caching is documented separately from direct ledger ownership.
Proposed protected behavior: Cache authorized edition or snapshot only; do not republish cached estimates as ledger fact or combine currencies implicitly.

Observed pinned source `rust/crates/platform/cache/src/cache.rs:112` (`entry.get("value").cloned(),`): A cache hit returns its stored value and remaining lifetime, not independent source-owner evidence.

Reconciliation rule: Display cached monetary projections with their original currency and source edition, without classifying them as current authoritative balances solely from cache hit status.

# Integration

```text
authorized source evidence and policy cut
   ↓
financial projection cache semantics
   ↓
authorized scoped readers and projections
```

# Scalability

No semantic limit is imposed on eligible datasets, rows or editions. Apply explicit work and privacy budgets.

# Determinism

Pin semantic revision, source cut and sort order; repeated inputs never become new evidence.

# Resource safety

Use bounded Safe Rust work; no remote wait under write locks; log no sensitive row payloads.

# Errors

Distinguish refusal, missing source, incomplete, withheld, unsupported and unknown commit.

# Serialization

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

# Testing

File-specific proposed acceptance (NotRun): Synthetic projection USD 20 edition 4 is present while current owner edition 5 is unknown; display cached USD 20 with edition 4 and unconfirmed currency-specific current balance.

Proposed acceptance IDs AR08, AR12, AR13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
