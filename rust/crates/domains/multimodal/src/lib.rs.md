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


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/domains/multimodal/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/multimodal/src/lib.rs). Start at the pinned review anchor **mod capture**, line 10; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/domains/multimodal/src/lib.rs:10` (`pub mod capture;`): The multimodal crate declares one capture module that owns its public record surface.

Revision 64 source observation at 2187ba166dcc (blob cfc8e2c3505b53d22e12e7b84a014b492c9e3cc9): Current crate exposes a separate capture module and named broader future scope.

Proposed qualified behavior: Protect qualification through typed ingress, reviewed draft result and provider mediation rather than extending a legacy endpoint's authority.

Revision 43 source observation at 2187ba166dcc (blob cfc8e2c3505b53d22e12e7b84a014b492c9e3cc9): The crate exposes the capture module rather than a compiled extractor.

Proposed protected behavior: Expose capability status separately from received; a missing extractor is NotRun, not fabricated reading.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Keep capture summary, reviewed correction and independently observed extraction outputs separate in facade diagnostics; a module declaration does not establish processing completion.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/domains/multimodal/src/lib.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Encode scoped document/page, exact quantities and provenance, independent evidence kind, exact source version and owner receipt.

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Use mock results with capture receipt present and review absent; owner facade reports recorded capture with review unresolved and no downstream effect.

Proposed acceptance IDs DOX03, DOX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DX02, DX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1036 · rust/crates/domains/multimodal/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/multimodal/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/multimodal/src/lib.rs.md)

Source Git blob: cfc8e2c3505b53d22e12e7b84a014b492c9e3cc9. Companion SHA-256: 21250cc0ffac4e44764487139ca91e8500968a8cc4e1cbe2b82523bbe7bff1d4.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/multimodal/Cargo.toml): vimbai_service_multimodal. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod capture, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/multimodal/src/lib.rs#L10)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
