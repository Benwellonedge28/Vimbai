# Migration

**Contract:** TRUST3-AC-23 · **Owner lane:** Access Control · **Status:** Proposed; runtime verification NotRun.

**Source:** [67. Comprehensive documentation structure, line 1824](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md#L1824). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Inventory callers and revisions; classify exact, mappable, unresolved; stage without authority, compare shadow decisions and publish via expected revision.

## Authority and compatibility

RBAC and ABAC supply separate facts; Security alone owns protected authorization and the effect owner owns the commit. The separately maintained authoritative Security contract and effect barriers must be resolved before implementation sign-off.

Keep legacy outputs and aliases interpretable for authorized historic reads, but do not promote historical compatibility to protected authority.

## Failure and recovery contract

UnresolvedScope stays inactive; StaleRevision leaves publication unchanged.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AC-23-A1)

Exact legacy mapping qualifies; ambiguous role remains inactive; concurrent role change fences prior candidate.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
