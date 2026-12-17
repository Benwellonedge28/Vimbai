# warehouse.rs design contract

**Contract:** TRUST9-047 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/warehouse.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Maintain derived versioned analytical projection with provenance and authorized scope; no writer authority over original journals.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WarehouseProjectionIncomplete cannot return certified full dataset. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-047-A1

Missing partition yields explicit coverage gap without rewriting original ledger. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Keep projection rebuild scoped and qualified

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `999406478b47c0d1d79f98dceaa7fd6086e8b78a`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Warehouse projection owner

**Typed input and preconditions:** SourceWatermark, exact identity set, target digest, schema revision and disposition; pinned warehouse describes facts and can log zero-row completion..

**Required result:** Verify independently expected populated or genuinely empty projection at exact cut as a property separate from ledger recovery.

**Failure/no-effect boundary:** Descriptive schema does not certify activation, and simulated zero does not certify emptiness.

**Acceptance cases (NotRun):**

- B110-14-A: Legacy simulated zero remains a compatibility result.
- B110-14-B: Expected 12 stable source identities require exactly 12 mapped target identities, not count-only match.
