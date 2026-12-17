# cutover.rs design contract

**Contract:** TRUST9-029 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/store-move/tests/cutover.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify exact fence and owner transition under approved source/target cut.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StoreMoveStaleApproval refuses promotion. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-029-A1

Change target owner before barrier and assert no activated writer. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Test cutover guard at commit rather than estimate

[Review scope](../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8a7a3a6c53053ec005b0bdc4420ffec4ad8303e1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Migration coordinator and deployment qualification suite.

**Typed input and preconditions:** One staged target, authorized source cut, independently committed competing reservation and fake router..

**Required result:** Preserve existing plan, occupied target, receipt and Neo4j source-only product coverage. New fixtures must assert actual destination and route evidence, not just stdout.

**Failure/no-effect boundary:** Textual faithful verdict never proves route switched, nor does an occupied-target refusal prove zero writes on a different run.

**Acceptance cases (NotRun):**

- B105-03-A: Perform read-only qualified plan with known endpoint IDs; compare target contents and route before and after.
- B105-03-B: Target changes after plan: activation fenced; route continues to source and staged data not served.
