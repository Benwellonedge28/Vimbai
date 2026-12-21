# capture.rs design contract

**Batch 062 implementation handoff reconciliation.** Preserve current capture labels and distinctions; qualify actual bytes, field-level provenance and review independently before handing off a candidate. See [operation contracts](../../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST10-034 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/multimodal/src/capture.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Stage authorized exact media original and capture evidence, separate derivatives from Documents adoption.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CaptureInterrupted leaves no published original reference or derivative. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-034-A1

Interrupt capture before publication; two Book scopes remain distinct for equal bytes. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Bind human review to exact field and evidence revision

[Review scope](../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `b61d508d8d808a5f13c7795c9e875deb33b773d1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Multimodal owns provisional capture, Accounting separate

**Typed input and preconditions:** CaptureId, BookScope, FieldRevision, ExactAmount/Currency, evidence digest and authorized reviewer; pinned typed states and correction record separate..

**Required result:** Append human correction preserving raw prior value; reviewed capture does not mutate accounting under this operation.

**Failure/no-effect boundary:** Stale correction or unsupported evidence leaves existing revision unchanged; no auto overwrite on new extraction.

**Acceptance cases (NotRun):**

- B112-10-A: Confirm USD12.50 against scoped original field evidence, retain raw value and correction.
- B112-10-B: Stale revision fails and creates no second correction or financial event.


## Versioned extraction correction and review handoff

### Ownership

This file owns original and corrected observations and their immutable source links.

### Does not own

This file does not own authorizing Accounting, posting, or substituting extraction for evidence.

### Invariants

Legacy submit_correction stores a correction then marks user_corrected; organize_capture reads draft suggestions and accepts a linked ID. Qualified correction preserves original observation, source span and exact prior revision. A changed amount invalidates old approval; keep reviewed proposal separate from owner posting and recover a lost owner result by original operation.

### Integration

~~~text
Capture source edition and authorized correction
   ↓
Versioned extraction correction and review handoff
   ↓
Review draft and subsequent Accounting acceptance
~~~

### Scalability

Page observations with frozen source and Unicode/span coordinate basis; incomplete evidence stays draft.

### Determinism

Pin capture/evidence revision and author decision, and preserve exact original amount rather than replacing it.

### Resource safety

Recheck current access to report snippets or attachments, keep unnecessary source content out of logs.

### Errors

EvidenceRevisionChanged, CorrectionLinkMissing, OwnerReceiptUnverified.

### Serialization

Capture/span/version and correction IDs, exact amount/currency, original operation and separately qualified owner link.

### Testing

**Proposed; NotRun.** Correct USD 150 to USD 105. Prior USD 150 observation and approval remain historical; new review yields draft and cannot reuse old authorization to post.
