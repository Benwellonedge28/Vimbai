# Readiness

**Contract:** TRUST3-TN-44 · **Owner lane:** Tenancy · **Status:** Proposed; runtime verification NotRun.

**Source:** [48. Complete documentation architecture, line 1745](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1745). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Require evidence for isolation, idempotency, crash recovery, auth freshness, Books ownership, retention, migration and offline revocation at the exact build/configuration. Gate production on operator and authority sign-off.

## Authority and compatibility

Tenancy supplies scoped membership, organisational facts and associations. It does not issue authentication proof, replace access policy, alter legal ownership, or post money.

Preserve exact scoped IDs and historical revisions across upgrades; ambiguous migration mappings remain inactive and cannot grant broader access.

## Failure and recovery contract

NotReady enumerates unmet gates at safe granularity; successful lint is not runtime evidence.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-TN-44-A1)

All design reviews pass but crash test is missing; deployment verdict remains NotReady.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
