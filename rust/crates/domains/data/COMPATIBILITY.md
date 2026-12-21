# COMPATIBILITY

**Proposed / NotRun.** [Named master path, line 207](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/DATA-DESIGN.md#L207); pinned Git blob 3954afae3dfa0ec3d998442f2088493bb88f3233. [Reconciled owner design](DATA-DESIGN.md) and [implementation gates](../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Require exact representational round trip, lineage and mandatory metadata before accepting an interchange format/version; not approval to write.

## Ownership and preservation

Pinned backup metadata is not archive-byte integrity or proof of restoration. Qualify actual bytes, isolated restore and verified readback independently. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Compare exact typed input and adapter dropping a required field or scale; only qualified representation may proceed to independent owner review.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns Data endpoint and metadata parity.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 42 source observation at 2187ba166dcc (blob 8357921d1ed09968a4d4def91dbc6629c1e76510): Existing Data module outputs preserve legacy service behavior.
Proposed protected behavior: Keep record-only history and IDs; never upgrade a simulated completion or placeholder empty output to a verified empty data set.

Observed pinned source `rust/crates/domains/data/src/warehouse.rs:107` (`pub fn run_query(`): Warehouse run query persists a query descriptor and an empty results array without aggregating business rows.

Reconciliation rule: Legacy empty result remains distinct from a completed aggregation that produced no rows; preserve result-kind metadata across compatibility adapters.

# Integration

```text
authorized source evidence and policy cut
   ↓
Data endpoint and metadata parity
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

File-specific proposed acceptance (NotRun): Synthetic descriptor Q has empty results and no execution evidence; distinguish it from completed query Q2 returning no rows.

Proposed acceptance IDs AR05, AR06, AR08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
