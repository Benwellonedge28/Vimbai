# DATABASE DURABILITY

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 93\. Normative specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/DATABASE-DESIGN.md#L3348) · Git blob 3e60708989f9e4723f9693ecc54dbff2e7c42c10. [Reconciled master](../DATABASE-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Qualified durable receipt identifies provider epoch, operation digest and persisted decision; indefinite response loss resolves original identity

## Existing behavior and boundary

The pinned PostgreSQL compatibility fixture can skip when its database is unconfigured. A skipped fixture cannot qualify this provider, and existing storage profiles must remain distinct. Restoration is a separate data qualification gate. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs#L379).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Readback after ambiguous sync returns evidence insufficient rather than upgrading status.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns durability qualification.

# Does not own

This file does not own business authorization or accounting meaning.

# Invariants

Observed pinned source `rust/crates/adapters/database/src/file.rs:50` (`pub fn snapshot(&self) -> Value {`): The file graph exposes a snapshot value independently of its open operation.

Revision 44 source observation at 2187ba166dcc (blob 2768ea1c06020ae706ed0fea622a4162e3a330a1): A separate formal spec governs durability.
Proposed protected behavior: Prove persisted commit through reopen and owner lookup; distinguish process restart, host fault and media respectively.

Reconciliation rule: Distinguish observed snapshot projection and independently observed durable readback; equal values in memory are not proof of persistence across restart.

# Integration

```text
authorized storage operation or qualification input
   ↓
durability qualification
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

File-specific proposed acceptance (NotRun): Given a mock snapshot with records A and B and absent independently observed reopen result, preserve snapshot inventory and mark durability qualification NotRun.

Proposed acceptance IDs SR02, SR03, SR09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]