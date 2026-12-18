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
