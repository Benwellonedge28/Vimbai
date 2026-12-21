# INVARIANTS

**Proposed / NotRun.** [Named master path, line 204](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/DATA-DESIGN.md#L204); pinned Git blob 3954afae3dfa0ec3d998442f2088493bb88f3233. [Reconciled owner design](DATA-DESIGN.md) and [implementation gates](../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Separate immutable source lineage, exact transform revision, scope and terminal disposition; designate stable review IDs and retain valid quarantine rather than default values.

## Ownership and preservation

Pinned backup metadata is not archive-byte integrity or proof of restoration. Qualify actual bytes, isolated restore and verified readback independently. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Fixture duplicate source identity with changed content must conflict, and missing required field cannot silently become valid zero; observable target effects remain zero.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns authorized derivation consistency rules.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 42 source observation at 2187ba166dcc (blob 4b3c00cdd3b6c2929d5503e5b3c5de318c3bfaf5): Data invariants are documented separately from compatibility record methods.
Proposed protected behavior: No publication with unresolved conflicting input or partially read cut; safe resumability preserves exact digest and ordered checkpoint.

Observed pinned source `rust/crates/domains/data/src/backup.rs:162` (`pub fn size_claimed(backup_row: &Value) -> u64 {`): Backup source exposes claimed size as read-side metadata derived from a recorded row.

Reconciliation rule: Preserve claimed size separately from an independently inspected artifact measurement; numerical agreement alone cannot establish restorable bytes.

# Integration

```text
authorized source evidence and policy cut
   ↓
authorized derivation consistency rules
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

File-specific proposed acceptance (NotRun): Synthetic backup B claims 100 bytes but no inspected artifact exists; present claimed size and verification unavailable.

Proposed acceptance IDs AR05, AR06, AR07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
