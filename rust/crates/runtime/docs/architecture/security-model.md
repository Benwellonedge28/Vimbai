# Security model

**Contract:** TRUST4-RT-07 · **Owner lane:** Runtime · **Status:** Proposed; runtime verification NotRun.

**Source:** [47. Documentation architecture, line 2027](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/runtime/RUNTIME-DESIGN.md#L2027). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Propagate immutable scope and opaque decision references; no worker can extend scopes or mint domain authorization. Use temporary least-access capability on execution.

## Authority and compatibility

Runtime owns coordination and resource accounting only; it never grants domain authority or creates a posting. This path is a design proposal for the pinned layout.

Use safe Rust for future implementation. Preserve task identity, scoped leases and classified outcomes through compatible changes.

## Failure and recovery contract

ExecutionScopeMismatch filters before dispatch and durable completion.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-RT-07-A1)

Reuse worker ticket for different tenant or generation: it gains no data and writes no outcome.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
