# Finalize promotion

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-077-RELEASE-QUALIFICATION-HANDOFF.md) · [Source trace](../../BATCH-077-SOURCE-TRACE.md).

**Scope and design owners:** [candidate.md](../../../docs/trust-ci/workflows/docs/releases/candidate.md) · [distribution.md](../../../docs/trust-ci/workflows/docs/releases/distribution.md) · [interrupted_deployment.md](../../../docs/trust-ci/workflows/docs/recovery/interrupted_deployment.md)

**Typed input / prestate:** AllRequiredGateReceipts, LiveIdentityProof, TargetEpoch

**Decision / exact output:** Promoted exact digests and explicit active state

**Qualification and no-effect condition:** Job completion alone not receipt

**Legacy compatibility:** Keep legacy status distinct

## Acceptance cases

### B077-deploy-finalize-promotion-01: control

Inspect synthetic exact candidate bytes/digest and gate facts, target state and specific owner outcome.

### B077-deploy-finalize-promotion-02: scope

Swap target environment, component, platform, policy cut, source or artifact without changing labels; reject unsupported inference.

### B077-deploy-finalize-promotion-03: weak-proof

Substitute green overall check, skipped test, same tag, rollout ACK or backup metadata for exact observed authority.

### B077-deploy-finalize-promotion-04: boundary

Use stale eligibility, missing mandatory case, unqualified schema, single-sided writer mode or nonmatching cut as applicable; no silent fallback.

### B077-deploy-finalize-promotion-05: replay

Retry exact operation then altered digest. Verify no duplicate promotion, destructive migration, rollback or release pointer change.

### B077-deploy-finalize-promotion-06: interleaving

Race writer admission, migration fence, abort/promotion or target replacement. Preserve outcomes and verify actual qualified ordering.

### B077-deploy-finalize-promotion-07: interruption

Interrupt pre-effect and after possible effect. Original operation receipt or Unknown; never start duplicate adoption by guess.

### B077-deploy-finalize-promotion-08: legacy

Retain legacy workflow, identifiers, production names and observed skip behavior as compatibility evidence; no assurance from source alone.

### B077-deploy-finalize-promotion-09: owner-and-privacy-isolation

No live deployment or credentials, no data loss or side effect from synthetic evidence, no skipped gate represented as Pass.
