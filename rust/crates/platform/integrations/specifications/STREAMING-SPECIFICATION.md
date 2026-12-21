# STREAMING SPECIFICATION

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 84\. Formal specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L2821) · Git blob 265c310398518e911f337cd548da18ddf0182308. [Reconciled master](../INTEGRATIONS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Use ordered bounded frames, verified prefix cursor and separately qualified terminal outcome.

## Existing behavior and boundary

The pinned GraphQL API source explicitly documents shipped sample data. Preserve the compatible surface in any staged migration but route authoritative results through approved providers and owner evidence; neither sample records nor fallback currency data qualify. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/graphql.rs#L4).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Bare EOF never proves completion; last partial frame cannot advance cursor.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns stream frames, checkpoints and completion.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Observed pinned source `rust/crates/platform/integrations/src/graphql.rs:53` (`pub fn graphql_request(payload: &Value) -> Result<Value, StoreError> {`): The present protocol entry point exposes a request-result value, rather than a demonstrated completed streamed transfer.

Revision 43 source observation at 2187ba166dcc (blob 45ac0405a763a219d29ed924f54421d0fd3139c3): Current spec requires ordered bounded frames and verified prefix; EOF is not completion.
Proposed protected behavior: Specify frame index, byte offset, digest and contiguous durable acknowledgement; no publish until authenticated terminal manifest and readback match.

Reconciliation rule: A streaming observation keeps declared request scope, separately observed sequence coverage and terminal-result evidence distinct; a returned value does not prove stream completion.

# Integration

```text
authorized source evidence and policy cut
   ↓
stream frames, checkpoints and completion
   ↓
authorized scoped readers and projections
```

# Scalability

No semantic limit is imposed on eligible documents, frames or scoped records. Apply explicit decoded-byte, processing and privacy budgets.

# Determinism

Pin semantic revision, source cut and sort order; repeated inputs never become new evidence.

# Resource safety

Use bounded Safe Rust work; no remote wait under write locks; log no sensitive row payloads.

# Errors

Distinguish refusal, missing source, incomplete, withheld, unsupported and unknown commit.

# Serialization

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

# Testing

File-specific proposed acceptance (NotRun): Mock a request expected to produce three segments with only two observations; view lists both segment references and incomplete coverage, terminal result unknown.

Proposed acceptance IDs DX06, DX09, DX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

---

## Revision 43: concrete bounded transfer protocol

**Headers.** Admission pins schema, purpose, authorized source/destination scope, stream ID, source cut, original operation identity and resource policy. Data frame: stream ID, sequence (starts at zero), offset, decoded length, payload digest and opaque payload. Require one monotone contiguous prefix; verify current authorization and bytes before staging each frame. With configured decoded-byte, decompression, concurrency and time budgets, defer or refuse without assuming arbitrary semantic document limits. Use checked arithmetic and a safe parser; do not follow metadata URLs or interpret embedded instructions.

**Checkpoint.** Persist prefix length, accepted frame hashes or authenticated chained prefix digest, and opaque cursor bound to stream, authority, schema and revision. Ack only after the contiguous verified prefix is durable, not merely read. Replay an identical admitted frame returns original authorized ack; same key with different bytes is Conflict, no mutation. For future offset, return expected cursor without allocation of unbounded orphan frames. Resume after current scope validation. Terminal manifest binds exact byte size and total digest, offset range, source revision, and signer or trusted issuer. Verify full readback and manifest before atomically publishing evidence; clean EOF or transport success is never a terminal manifest. Recheck audience and entitlement immediately before release. Missing or expired authorization aborts further disclosure without erasing authorized staged evidence.

**Interoperation.** Keep provider submitted, transport ack, verified content and owner-applied evidence separately typed. Preserve old readers/aliases; protect exact decimals and versioned field presence. A fresh importer must not launch from a legacy success label. Reconcile uncertain external dispatch under original scope and identity, and fail closed when a destination cannot qualify idempotency. DX06, DX09, DX12 and DX15 remain unrun.
