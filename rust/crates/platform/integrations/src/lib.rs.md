# lib.rs design contract

**Contract:** TRUST6-125 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/integrations/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Publish qualified adapter interfaces only, keep custody and effect boundaries external.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AdapterNotRegistered returns unavailable. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-125-A1

Disabled adapter results in no provider call or fabricated data. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Do not advertise a provider connector from module presence

[Review scope](../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `719ae4743ec803f194b6a4dd03fa633247964453`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Integrations capability registry

**Typed input and preconditions:** Pinned exports GraphQL and forbids unsafe; capability version and provider policy require independent implementation proof..

**Required result:** Describe GraphQL façade separately from qualified external import and pin independent capability status.

**Failure/no-effect boundary:** Unsupported import capability queues or sends nothing.

**Acceptance cases (NotRun):**

- B112-15-A: GraphQL remains accessible under its documented projection interface.
- B112-15-B: Unregistered provider import returns UnsupportedCapability without dispatch.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/platform/integrations/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/integrations/src/lib.rs). Start at the pinned review anchor **mod graphql**, line 7; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/integrations/src/lib.rs:7` (`pub mod graphql;`): The current integration root exposes the GraphQL compatibility module as its named source module.

Revision 65 source observation at 2187ba166dcc (blob 719ae4743ec803f194b6a4dd03fa633247964453): Pinned implementation exposes GraphQL as its named module.

Proposed qualified behavior: Keep compatibility exposed without granting permissions; new connector routes are versioned, read-only by default per profile, and need independent owner proof for writes.

Revision 64 source observation at 2187ba166dcc (blob 719ae4743ec803f194b6a4dd03fa633247964453): Pinned platform Integrations exposes provider-facing compatibility modules and interfaces.

Proposed qualified behavior: Do not infer disclosure permission from a connection or recognition result; guard scoped audience, purpose, exact document refs and source identity before calls.

Revision 43 source observation at 2187ba166dcc (blob 719ae4743ec803f194b6a4dd03fa633247964453): The crate exports the GraphQL compatibility module.

Proposed protected behavior: Do not announce other provider capabilities until qualified; typed success separates simulated and actual source facts.

Revision 20, source observation at 2187ba166dcc (Git blob 719ae4743ec803f194b6a4dd03fa633247964453): The pinned crate exposes graphql; the protected connector inventory is not demonstrated by that module.

Proposed protected behavior: Future connectors supply scoped observations through registered, versioned capabilities. Reject unsupported provider functions rather than silently calling sample or remote alternatives. Keep adapters non-custodial and prohibit them from creating financial ownership or standing authorization.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Keep compatibility response provenance distinct from independently confirmed connector capabilities; a module export is not integration availability evidence.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/platform/integrations/src/lib.rs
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

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

Encode scoped document/page, exact quantities and provenance, independent evidence kind, exact source version and owner receipt.

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

Protected representation: Include provider account binding and profile version in the immutable source envelope. Store provider credentials outside evidence payloads.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Synthetic catalog lists GraphQL module but no provider capability receipt; label compatibility interface present while external provider availability unknown.

Proposed acceptance IDs ECX08, ECX09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DOX03, DOX08, DOX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DX07, DX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IE04, IE12, IE13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1682 · rust/crates/platform/integrations/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/integrations/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/integrations/src/lib.rs.md)

Source Git blob: 719ae4743ec803f194b6a4dd03fa633247964453. Companion SHA-256: 23a13abfc93accc29a9919f970b1175871a2e03777b213152f4151d6bdbd4130.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/integrations/Cargo.toml): vimbai_service_integrations. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod graphql, L7](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/integrations/src/lib.rs#L7)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
