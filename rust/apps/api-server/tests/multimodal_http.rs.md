# multimodal_http.rs design contract

**Batch 062 implementation handoff reconciliation.** Retain existing metadata-contract fixtures; separately qualify real byte handling, private access, deterministic review and recovery in synthetic tests. See [operation contracts](../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST10-016 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/multimodal_http.rs). Pinned source sampled (840777a59b5bbf041277f111af3903102b1addf2). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Bind captured media, derived evidence and audience to exact scope and source revision.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MultimodalProviderUnavailable never fabricates OCR success. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-016-A1

New original revision cannot inherit derived assertion from older one. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Verify review-only capture separately from legacy organize behavior

[Review scope](../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `840777a59b5bbf041277f111af3903102b1addf2`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Multimodal/API qualification

**Typed input and preconditions:** Pinned received/corrected states, unread refusal and separate organize fixture with supplied reading..

**Required result:** Keep prior routes. Add explicit review-only profile with durable capture trace but no journal or cash state change.

**Failure/no-effect boundary:** Suggestion, request envelope or unread metadata cannot initialize downstream financial effect.

**Acceptance cases (NotRun):**

- B112-13-A: Confirmed exact input opens review state and independent captured identity only.
- B112-13-B: Unread fixture remains pending; no journal and no implied extraction.
