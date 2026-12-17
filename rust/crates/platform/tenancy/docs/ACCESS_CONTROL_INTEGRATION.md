# Access control integration

**Contract:** TRUST3-TN-35 · **Owner lane:** Tenancy · **Status:** Proposed; runtime verification NotRun.

**Source:** [48. Complete documentation architecture, line 1722](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1722). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Provide immutable member/tenant context with generation and revision; Access Control evaluates permissions. Check tenant context at final effect and never add grants in Tenancy.

## Authority and compatibility

Tenancy supplies scoped membership, organisational facts and associations. It does not issue authentication proof, replace access policy, alter legal ownership, or post money.

Preserve exact scoped IDs and historical revisions across upgrades; ambiguous migration mappings remain inactive and cannot grant broader access.

## Failure and recovery contract

ScopeEvidenceStale requires reacquisition before protected commit.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-TN-35-A1)

Revocation between initial permission check and protected write stops commit while old authorized receipt stays verifiable.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
