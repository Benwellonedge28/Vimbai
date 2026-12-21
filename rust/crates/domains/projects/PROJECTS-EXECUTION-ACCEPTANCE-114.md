# Ownership

This file owns the Rev114 Projects execution, offline exchange and recovery acceptance criteria. Baseline: `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. Projects has no implementation crate at this pin.

# Does not own

This file does not own transport delivery, permission decisions, procurement, or financial posting. A Project receipt can never substitute for the governing owner’s outcome.

# Invariants

Proposed Projects acceptance uses separate transport and business receipts. In the pinned [Offline Sync implementation](../../platform/offline-sync/src/sync.rs), `push_entries` writes sync entries and returns an accepted count; it is not a Projects approval interface. In the pinned [Events broker](../../platform/events/src/broker.rs), `start_consuming` starts a worker whose consumer is configured with `no_ack: true`; intake is not a durable Projects outcome. Keep both legacy behaviors unchanged.

# Integration

```text
Projects fixture producer
   ↓
Projects execution and reconciliation suite
   ↓
Projects implementers and acceptance reviewers
```

# Scalability

No semantic limit is imposed on fixture record count. Validate paged state, bounded recovery work and deterministic backpressure across larger samples.

# Determinism

Freeze clock, revisions and decisions. Drive ordering with barriers and explicit crash points rather than sleeps; compare exact committed effects and independent receipts.

# Resource safety

Use isolated storage and fake owner ports for contract testing. No real external disclosure, posting, grant change or reservation is allowed in the fixture.

# Errors

Record control rejections, definitive rollback and unavailable or unknown outcomes as distinct. A skipped test is not Pass.

# Serialization

Fixtures carry stable scope, operation and source identities, typed status and exact versions. Record actual backend, commit and result state separately.

# Testing

## Handoff qualification

P01 records exactly one revision, occurrence and durable receipt after commit, but none after an interruption before commit. A stage result is not that receipt. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

The owner path is design-only at the verified draft head; no crate build or feature implementation is asserted.

## P01

**NotRun.** Interrupt after commit, before reply. Resolve by original scoped operation ID: one project revision, one outbox occurrence and the same durable receipt. Interrupt before the transaction commits: none of the three exists.

## P02

**NotRun.** Two rows tie at a page boundary. Insert a newer row between requests. Continuation over the original cut returns every original authorized row once; same token under a different scope is rejected.

## P03

**NotRun.** Replace one progress source with a different scoped ID but keep count and total. Reconciliation blocks activation. Observed 9 and accepted 7 remain separately visible.

## P04

**NotRun.** Commit then publish; terminate the worker before the delivery checkpoint. Replay yields two attempts with one occurrence ID and one consumer effect; no publication for a rolled-back commit.

## P05

**NotRun.** Save local progress under revision A, receive a transport acknowledgement, then learn the grant was revoked before application. Keep the draft for authorized recovery and leave authoritative progress unchanged.

## P06

**NotRun.** Two commands start from the same baseline revision and attempt incompatible changes. At most one advances the active pointer; the loser receives conflict and both original proposals remain traceable.

## P07

**NotRun.** Restore a valid snapshot whose active pointer names the wrong approved edition. Writes stay blocked. After a verified repair, reconcile the original uncertain operation to its authoritative receipt without another effect.

## P08

**NotRun.** Replay a decision for revision A against revision B and attempt an export with one unauthorized nested field. Neither approval reuse nor disallowed disclosure succeeds; default diagnostics contain no restricted value.

## P09

**NotRun.** Import identical display labels with two scoped source IDs, then introduce an incorrect dependency target while counts remain equal. Preserve identities separately and block activation until the edge crosswalk reconciles.

## P10

**NotRun.** Record two delivery attempts, one authoritative apply and an independent unknown outcome. Metrics expose one apply without counting the unknown as failed or logging its restricted context.
