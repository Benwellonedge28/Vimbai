# DATABASE IDEMPOTENCY

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 93\. Normative specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/DATABASE-DESIGN.md#L3347) · Git blob 3e60708989f9e4723f9693ecc54dbff2e7c42c10. [Reconciled master](../DATABASE-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Window and scope are part of operation identity; compare original canonical effect digest before resolution

## Existing behavior and boundary

The pinned PostgreSQL compatibility fixture can skip when its database is unconfigured. A skipped fixture cannot qualify this provider, and existing storage profiles must remain distinct. Restoration is a separate data qualification gate. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs#L379).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Expired identity with pruned detail refuses resubmission rather than applying again.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Candidate 121: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/adapters/database/specifications/DATABASE-IDEMPOTENCY.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/specifications/DATABASE-IDEMPOTENCY.md#L8). The pinned idempotency specification distinguishes original identity and canonical digest. Its provider qualification remains NotRun, and expiry of transport metadata is not proof of a missing durable receipt.

Reconciliation rule: A read-only original-operation evidence lookup compares scope, operation identity and original canonical digest before returning a qualified persisted receipt; an expired claim or unavailable detail never creates a new effect identity. Preserve proposed SR09 in PROFILE-ACCEPTANCE.md, NotRun.

File-specific proposed acceptance (NotRun): Use inert fixture scope A, original key K1 and digest H1 with receipt R1, then an expired delivery claim. Matching lookup retains R1; mismatched digest yields conflict and missing receipt stays unresolved, with no new owner effect or mutation.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns durable original-key replay.

## Does not own

This file does not own business authorization or accounting meaning.

## Invariants

Revision 44 source observation at 2187ba166dcc (blob 91491ddc99fa6dce81dd6e762fd8fbb4dd80f274): A separate formal spec governs idempotency.
Proposed protected behavior: Persist scope, effect key, digest and receipt atomically; expiry of transport claim may not permit duplicate durable effects.

## Integration

```text
authorized storage operation or qualification input
   ↓
durable original-key replay
   ↓
scoped evidence consumers
```

## Scalability

No semantic limit is imposed on eligible records or revisions; apply explicit bounded work and storage budgets.

## Determinism

Pin snapshot, schema and evidence revision and canonical ordering.

## Resource safety

Use bounded Safe Rust; drop locks before external I/O.

## Errors

Distinguish refused, incomplete, unsupported, stale and unknown committed outcome.

## Serialization

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence.

## Testing

Proposed acceptance IDs SR04, SR09, SR11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
