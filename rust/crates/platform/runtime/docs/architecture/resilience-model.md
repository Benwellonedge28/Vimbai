# Resilience model

**Contract:** TRUST4-RT-06 · **Owner lane:** Runtime · **Status:** Proposed; runtime verification NotRun.

**Source:** [47. Documentation architecture, line 2026](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/runtime/RUNTIME-DESIGN.md#L2026). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Persist health transitions, capacity state and qualified retry decisions. Isolate failing dependency with policy-driven pause; reenter via measured recovery probe and exact generation.

## Authority and compatibility

Runtime owns coordination and resource accounting only; it never grants domain authority or creates a posting. This path is a design proposal for the pinned layout.

Use safe Rust for future implementation. Preserve task identity, scoped leases and classified outcomes through compatible changes.

## Failure and recovery contract

DependencyRecoveryUnconfirmed keeps affected lane paused.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-RT-06-A1)

Restore upstream after outage; expired tasks do not dispatch and valid retained work resumes under new lease.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Recovery promotion requires isolated provider readback

### Ownership

This file owns pause, isolated recovery qualification and dependency reentry.

### Does not own

This file does not own backup custody, durable business semantics or reissuing effects.

### Invariants

Reopening files or matching counts is only artifact evidence. Require isolated restore and owner readback of scoped original operation identities and terminal states before lifting the runtime pause. Unresolved outcomes stay queued to original lookup while disconnected drafts remain provisional.

### Integration

~~~text
Recovery artifact and isolated owner readbacks
   ↓
Recovery promotion requires isolated provider readback
   ↓
Recovery coordinator and capability gate
~~~

### Scalability

Validate restored state in stable pages without exposing cross-scope data.

### Determinism

Pin source/restore generations, manifest and readback cutoff.

### Resource safety

Keep prior authorized state active when supported; never blindly retry unknown operations.

### Errors

RestoreContentMismatch, RecoveryReadbackIncomplete, PendingOriginalOutcome.

### Serialization

Source/restore generation, scope, manifest and scoped effect checkpoints.

### Testing

**Proposed; NotRun.** Manifest matches but restored operation has another Book's scope: keep pause. Valid restored committed operation is not resent.
