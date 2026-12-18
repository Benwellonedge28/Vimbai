# Ownership

**Contract:** TRUST3-TN-16 · **Owner lane:** Tenancy · **Status:** Proposed; runtime verification NotRun.

**Source:** [48. Complete documentation architecture, line 1706](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1706). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Record organisational control claims and expiry as evidence under Tenancy; require independent authority receipt for Books or legal ownership changes. Preserve all superseded claims.

## Authority and compatibility

Tenancy supplies scoped membership, organisational facts and associations. It does not issue authentication proof, replace access policy, alter legal ownership, or post money.

Preserve exact scoped IDs and historical revisions across upgrades; ambiguous migration mappings remain inactive and cannot grant broader access.

## Failure and recovery contract

OwnershipEvidenceMissing refuses control transfer when workflow approval has no current source evidence.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-TN-16-A1)

Two authorised nominees share the same display name; only the independently evidenced stable principal may assume the governed role.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
