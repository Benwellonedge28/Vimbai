# Portability

**Batch 076 implementation handoff reconciliation.** Source, reader and destination scopes stay independent; same Book names or owning an artifact do not grant import or ownership. See [operation contracts](../../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST3-TN-20 · **Owner lane:** Tenancy · **Status:** Proposed; runtime verification NotRun.

**Source:** [48. Complete documentation architecture, line 1735](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1735). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Capture authorised tenant metadata cut, exact referenced revision IDs, profile version and exclusions. Export immutable manifest; destination imports into explicitly chosen new scope with credentials omitted.

## Authority and compatibility

Tenancy supplies scoped membership, organisational facts and associations. It does not issue authentication proof, replace access policy, alter legal ownership, or post money.

Preserve exact scoped IDs and historical revisions across upgrades; ambiguous migration mappings remain inactive and cannot grant broader access.

## Failure and recovery contract

PortableScopeUnsupported rejects incompatible policy or unresolved mandatory associations.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-TN-20-A1)

Restore two equal display-name organisations under distinct receiving IDs without expanding grants.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
