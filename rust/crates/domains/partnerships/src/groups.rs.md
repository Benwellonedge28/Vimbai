# groups.rs design contract

**Batch 066 implementation handoff reconciliation.** This pinned module owns Book-scoped community savings groups. Do not use its membership as a Company consolidation perimeter, source-data grant or posting authority. See [operation contracts](../../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST9-067 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/groups.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Group stable scoped partner IDs by effective affiliation; group presence does not grant access.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnerGroupScopeMismatch prevents affiliation transfer. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-067-A1

Same display name in two entities remains two distinct membership references. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
