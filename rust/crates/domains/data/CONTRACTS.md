# CONTRACTS

**Proposed / NotRun.** [Named master path, line 205](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/DATA-DESIGN.md#L205); pinned Git blob 3954afae3dfa0ec3d998442f2088493bb88f3233. [Reconciled owner design](DATA-DESIGN.md) and [implementation gates](../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Freeze named source/target descriptor, version, authorized mapping, resource envelope and typed output expectations before pipeline handoff; distinguish candidate, rejected and authoritatively published outcomes.

## Ownership and preservation

Pinned backup metadata is not archive-byte integrity or proof of restoration. Qualify actual bytes, isolated restore and verified readback independently. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Valid input with wrong destination descriptor refuses before publication; exact-scope complete input can submit one private candidate only.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns Data cross-component contract catalogue.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 42 source observation at 2187ba166dcc (blob a78b34f12b369576d4bb4fd2d73d3e182c92b607): The repository carries separate contract, invariant and recovery specifications.
Proposed protected behavior: Add typed input/output ports for source snapshot, staging receipt, completeness proof and final promotion; never bypass owners through generic Data records.

Observed pinned source `rust/crates/domains/data/src/lib.rs:13` (`pub mod pipelines;`): The data library exports backup, pipelines and warehouse as three separate modules.

Reconciliation rule: A retained pipeline descriptor, query descriptor and backup record need different evidence kinds; none can stand in for actual completion of another operation.

# Integration

```text
authorized source evidence and policy cut
   ↓
Data cross-component contract catalogue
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

File-specific proposed acceptance (NotRun): Synthetic records P, Q and B share a display label Run1; preserve distinct record types and require appropriate completion evidence for each.

Proposed acceptance IDs AR05, AR06, AR07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
