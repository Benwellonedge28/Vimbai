# Classify skipped check

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-077-RELEASE-QUALIFICATION-HANDOFF.md) · [Source trace](../../BATCH-077-SOURCE-TRACE.md).

**Scope and design owners:** [WORKFLOWS-DESIGN.md](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md) · [execution_model.md](../../../docs/trust-ci/workflows/docs/architecture/execution_model.md) · [POSTGRESQL_CONFORMANCE.md](../../../rust/apps/api-server/docs/integration/infrastructure/POSTGRESQL_CONFORMANCE.md)

**Typed input / prestate:** MandatoryCheck, SkipReason, RunId

**Decision / exact output:** NotRun

**Qualification and no-effect condition:** No sign-off using skipped-success status

**Legacy compatibility:** Raw workflow kept

## Acceptance cases

### B077-gate-classify-skipped-check-01: control

Inspect synthetic exact candidate bytes/digest and gate facts, target state and specific owner outcome.

### B077-gate-classify-skipped-check-02: scope

Swap target environment, component, platform, policy cut, source or artifact without changing labels; reject unsupported inference.

### B077-gate-classify-skipped-check-03: weak-proof

Substitute green overall check, skipped test, same tag, rollout ACK or backup metadata for exact observed authority.

### B077-gate-classify-skipped-check-04: boundary

Use stale eligibility, missing mandatory case, unqualified schema, single-sided writer mode or nonmatching cut as applicable; no silent fallback.

### B077-gate-classify-skipped-check-05: replay

Retry exact operation then altered digest. Verify no duplicate promotion, destructive migration, rollback or release pointer change.

### B077-gate-classify-skipped-check-06: interleaving

Race writer admission, migration fence, abort/promotion or target replacement. Preserve outcomes and verify actual qualified ordering.

### B077-gate-classify-skipped-check-07: interruption

Interrupt pre-effect and after possible effect. Original operation receipt or Unknown; never start duplicate adoption by guess.

### B077-gate-classify-skipped-check-08: legacy

Retain legacy workflow, identifiers, production names and observed skip behavior as compatibility evidence; no assurance from source alone.

### B077-gate-classify-skipped-check-09: owner-and-privacy-isolation

No live deployment or credentials, no data loss or side effect from synthetic evidence, no skipped gate represented as Pass.
