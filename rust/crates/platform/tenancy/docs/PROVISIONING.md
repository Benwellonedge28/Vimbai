# Provisioning

**Contract:** TRUST3-TN-06 · **Owner lane:** Tenancy · **Status:** Proposed; runtime verification NotRun.

**Source:** [48. Complete documentation architecture, line 1715](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1715). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Persist each provisioning stage and idempotency receipt before dispatching dependencies; publish Active only when all mandatory owner receipts validate. Resume only incomplete stages.

## Authority and compatibility

Tenancy supplies scoped membership, organisational facts and associations. It does not issue authentication proof, replace access policy, alter legal ownership, or post money.

Preserve exact scoped IDs and historical revisions across upgrades; ambiguous migration mappings remain inactive and cannot grant broader access.

## Failure and recovery contract

ProvisioningIncomplete lists permitted missing stage names and leaves tenant nonactive.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-TN-06-A1)

Lose the response after initializing namespace; retry observes one namespace and one activation.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
