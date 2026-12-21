# PERFORMANCE

**Proposed / NotRun.** [Named master path, line 209](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/DATA-DESIGN.md#L209); pinned Git blob 3954afae3dfa0ec3d998442f2088493bb88f3233. [Reconciled owner design](DATA-DESIGN.md) and [implementation gates](../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Bound read work, memory, spill and output/retention under a named configured envelope without altering exact result semantics.

## Ownership and preservation

Pinned backup metadata is not archive-byte integrity or proof of restoration. Qualify actual bytes, isolated restore and verified readback independently. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Budget one fewer record than required; return bounded refusal rather than publishing a plausible clipped result or false successful backup.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns bounded scan and publish work.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 42 source observation at 2187ba166dcc (blob 23291fc94d67b75fdff5e5b622c6db6aff767065): Legacy warehouse describes tables and counts rather than its own actual facts.
Proposed protected behavior: Reserved CPU/storage/rows budgets must yield an explicit continuation; never mislabel partial scans complete to meet an SLA.

Observed pinned source `rust/crates/domains/data/src/pipelines.rs:84` (`pub fn pipelines(`): Pipeline listing requests 500 rows and selects matching status in the returned collection.

Reconciliation rule: A partial list of pipeline descriptors must expose coverage and continuation, not a semantic limit on the number of stored pipelines.

# Integration

```text
authorized source evidence and policy cut
   ↓
bounded scan and publish work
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

File-specific proposed acceptance (NotRun): Synthetic store has 505 descriptors with common status; two pages cover 500 and 5 distinct IDs with first-page coverage partial.

Proposed acceptance IDs AR05, AR07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
