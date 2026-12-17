# lib.rs design contract

**Batch 062 implementation handoff reconciliation.** Expose extraction as a capability, not implicit expense or ledger authority; use independently approved processing policy. See [operation contracts](../../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST10-035 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/multimodal/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose modality-specific qualified functions without claiming OCR, financial effect or document approval from source capture.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MultimodalProfileUnsupported yields no invented recognition. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-035-A1

Image receipt does not certify text or issue document. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Unify capture identity across views without assuming processing

[Review scope](../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `cfc8e2c3505b53d22e12e7b84a014b492c9e3cc9`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Multimodal capture authority

**Typed input and preconditions:** BookScope, CaptureId, origin attachment receipt, displayed Inbox/Tasks profile; pinned views share module..

**Required result:** Return one stable capture identity, show metadata versus byte-assisted extraction states explicitly.

**Failure/no-effect boundary:** Network failure or module visibility cannot imply extraction completed.

**Acceptance cases (NotRun):**

- B112-09-A: Inbox and Tasks view resolve one authorized received capture.
- B112-09-B: Offline unavailable keeps state pending instead of reporting completion.
