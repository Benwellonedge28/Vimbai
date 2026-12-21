# DATABASE RESTORATION

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 93\. Normative specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/DATABASE-DESIGN.md#L3360) · Git blob 3e60708989f9e4723f9693ecc54dbff2e7c42c10. [Reconciled master](../DATABASE-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Restore verifies exact requested target, artifact chain, key availability and independent pre-activation read

## Existing behavior and boundary

The pinned PostgreSQL compatibility fixture can skip when its database is unconfigured. A skipped fixture cannot qualify this provider, and existing storage profiles must remain distinct. Restoration is a separate data qualification gate. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs#L379).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

An intact backup at later cut cannot substitute for an explicitly requested earlier cut.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns isolated restore activation.

# Does not own

This file does not own business authorization or accounting meaning.

# Invariants

Observed pinned source `rust/crates/adapters/database/src/dump.rs:533` (`pub fn differences(&self, other: &Self) -> Vec<String> {`): Dump metadata includes a function comparing two represented snapshots.

Revision 44 source observation at 2187ba166dcc (blob fd693e5d7a3e003e845d08d94785eabfef78fa11): A separate formal spec governs restoration.
Proposed protected behavior: Validate immutable manifest and actual bytes before isolated readback; live switch requires a new authorized writer fence.

Reconciliation rule: Preserve snapshot identities and observed comparison differences separately from any real restoration outcome; equal metadata alone is not activation or availability proof.

# Integration

```text
authorized storage operation or qualification input
   ↓
isolated restore activation
   ↓
scoped evidence consumers
```

# Scalability

No semantic limit is imposed on eligible records or revisions; apply explicit bounded work and storage budgets.

# Determinism

Pin snapshot, schema and evidence revision and canonical ordering.

# Resource safety

Use bounded Safe Rust; drop locks before external I/O.

# Errors

Distinguish refused, incomplete, unsupported, stale and unknown committed outcome.

# Serialization

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence.

# Testing

File-specific proposed acceptance (NotRun): Compare two mocked snapshot records with equal displayed counts but distinct entry IDs; report comparison status separately from real restore and activation NotRun.

Proposed acceptance IDs SR07, SR08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]