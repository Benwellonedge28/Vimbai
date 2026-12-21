# Ownership

This file owns proposed Contracts operational conformance at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. Contracts is design-only at this pin.

# Does not own

This file does not own transport reliability, general Security authority, a qualified claim or financial settlement.

# Invariants

In pinned [Offline Sync](../../platform/offline-sync/src/sync.rs), entry push reports sync acceptance and Book sequence, not a Contracts transition. The pinned [Events consumer](../../platform/events/src/broker.rs) is configured with `no_ack: true`; consumption is not proof of one committed Contracts effect. Keep both legacy behaviors while distinguishing authoritative receipts in the proposed design.

# Integration

```text
scoped fixtures and prearranged failure boundaries
   ↓
Contracts runtime and cutover conformance
   ↓
Contracts implementers and reviewers
```

# Scalability

No semantic limit is imposed on eligible record count. Run bounded workloads with consistent cut and stable continuation.

# Determinism

Pin exact clocks, input editions, authority responses and fault point. Verify durable effects independently of transport order.

# Resource safety

Use isolated fixtures and qualified fake interfaces only. No real contracts are executed and no payments or authority changes occur.

# Errors

Report passed, failed, blocked, unknown and NotRun separately. Passing archive checks do not qualify a runtime fixture.

# Serialization

Keep fixture version, pinned revision, backend and outcomes separately from business payloads.

# Testing

## Handoff qualification

V01: competing requests on one revision commit only one outcome and outbox occurrence; genuine replay returns that outcome.

Pinned owner: `rust/crates/domains/contracts/CONTRACTS-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## V01

**NotRun.** Two different execution requests race one aggregate revision. Exactly one eligible revision, original outcome and outbox occurrence commit. Same key and changed input returns conflict, while genuine retry returns original outcome.

## V02

**NotRun.** Approval is valid for A but document was updated to B. Verification and required policy do not carry forward. A Security decision that cannot be resolved leaves B blocked even when the document evidence remains routinely readable.

## V03

**NotRun.** A valid viewer with no rights to an attached privileged document requests a completion trace and export. Do not reveal its name, raw errors or hidden counts; diagnostics still distinguish unavailable from verified zero.

## V04

**NotRun.** Worker publishes then loses its delivery checkpoint and retries. Two attempts share one occurrence ID and produce one logical consumer effect. Rollback emits none.

## V05

**NotRun.** A USD30 payment reference matches an invoice amount but belongs to another Book and original request. Fail reconciliation. Correct authorized source may verify settlement, while posting remains a separate owner result.

## V06

**NotRun.** Migrate signed editions and stable party links. Source and target counts and amounts agree but one role crosswalk points at the wrong party. Block cutover and retain reversible routing, without reissuing or reposting.

## V07

**NotRun.** An offline draft receives a sync acknowledgement, then the user’s grant is revoked before application. Preserve authorized recovery options; no protected Contracts effect, accepted edition or restored grant follows.

## V08

**NotRun.** Page a pinned authorized projection with a resource budget of three rows; pause and resume without duplication. Reject changed visibility/source cut while retaining prior stable history and explicit completeness state.

## V09

**NotRun.** Terminate worker after authoritative execution commits but before response. Recovery by original identity returns that durable result with no second execution. An unverified rebuilt operative pointer prevents reopening writes.
