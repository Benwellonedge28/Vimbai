# RECOVERY

**Proposed / NotRun.** [Named master path, line 208](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/DATA-DESIGN.md#L208); pinned Git blob 3954afae3dfa0ec3d998442f2088493bb88f3233. [Reconciled owner design](DATA-DESIGN.md) and [implementation gates](../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Restore verified checkpoints and retained original operation evidence, protecting unresolved ownership across restart; only clean confirmed private attempts.

## Ownership and preservation

Pinned backup metadata is not archive-byte integrity or proof of restoration. Qualify actual bytes, isolated restore and verified readback independently. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Simulate lost acknowledgment after possible adoption; recovery preserves original ID and does not automatically replace the operation or advance checkpoint.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns Data reconstruction and recovery controls.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 42 source observation at 2187ba166dcc (blob 9977c9fc916afde78d09729e066c0093b9c8d3e4): Recovery documentation sits beside existing backup and warehouse modules.
Proposed protected behavior: Isolated restore validates actual bytes, epoch and source membership before admitting a writer; restore missing coverage as incomplete.

Observed pinned source `rust/crates/domains/data/src/backup.rs:93` (`pub fn backups(`): Backup reader filters existing recorded metadata by service and status.

Reconciliation rule: Stored backup status and independently verified restore result remain distinct; a readback of one only establishes existence of the metadata record.

# Integration

```text
authorized source evidence and policy cut
   ↓
Data reconstruction and recovery controls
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

File-specific proposed acceptance (NotRun): Synthetic backup row B says completed but no corresponding restore evidence is present; management view preserves B and reports restore evidence unknown.

Proposed acceptance IDs AR06, AR09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
