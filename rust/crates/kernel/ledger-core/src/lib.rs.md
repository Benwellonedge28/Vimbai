# lib.rs design contract

**Contract:** TRUST6-110 · **Owner lane:** Ledger Core · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-core/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose pure ledger validation and integrity primitives without claiming commit or idempotency. Preserve existing public exports.

## Boundary and compatibility

Core owns exact journal validation, reversal rules and integrity primitives under the pinned responsibility split. Pure validation is not evidence of a committed writer effect. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

UnqualifiedGuarantee when writer receipt absent. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-110-A1

Balanced fixture passes validation but is not posted without a durable owner receipt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Kernel export and effect boundary

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `cb8a40c66fbf9e23f024b88a51705eb0456ffba2`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Core owns validation and canonical proof, not orchestration or Book persistence.

**Typed input and preconditions:** PublicModule, CallingOwner, ExportedType, FeatureSet.

**Required result:** Keep existing exports; scope optional compile targets and explicit consumer ownership before any change.

**Failure/no-effect boundary:** No route or successful effect inferred by an exported validator; missing Safe Rust evidence holds.

**Acceptance cases (NotRun):**

- B101-05-A: Existing exact validator imports compile on candidate.
- B101-05-B: A correct validated plan with no writer receipt stays unposted.
