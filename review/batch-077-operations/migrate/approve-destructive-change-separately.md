# Approve destructive change separately

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-077-RELEASE-QUALIFICATION-HANDOFF.md) · [Source trace](../../BATCH-077-SOURCE-TRACE.md).

**Scope and design owners:** [schema-migration.md](../../../rust/crates/adapters/database/docs/operations/schema-migration.md) · [backend-migration.md](../../../rust/crates/adapters/database/docs/operations/backend-migration.md) · [migration_failure.md](../../../docs/trust-ci/workflows/docs/recovery/migration_failure.md)

**Typed input / prestate:** ContractionDigest, RecoveryProof, AuthorizedDecision

**Decision / exact output:** Bound scoped candidate for later execution

**Qualification and no-effect condition:** Expansion approval is not removal approval

**Legacy compatibility:** Prior history remains reproducible

## Acceptance cases

### B077-migrate-approve-destructive-change-separately-01: control

Inspect synthetic exact candidate bytes/digest and gate facts, target state and specific owner outcome.

### B077-migrate-approve-destructive-change-separately-02: scope

Swap target environment, component, platform, policy cut, source or artifact without changing labels; reject unsupported inference.

### B077-migrate-approve-destructive-change-separately-03: weak-proof

Substitute green overall check, skipped test, same tag, rollout ACK or backup metadata for exact observed authority.

### B077-migrate-approve-destructive-change-separately-04: boundary

Use stale eligibility, missing mandatory case, unqualified schema, single-sided writer mode or nonmatching cut as applicable; no silent fallback.

### B077-migrate-approve-destructive-change-separately-05: replay

Retry exact operation then altered digest. Verify no duplicate promotion, destructive migration, rollback or release pointer change.

### B077-migrate-approve-destructive-change-separately-06: interleaving

Race writer admission, migration fence, abort/promotion or target replacement. Preserve outcomes and verify actual qualified ordering.

### B077-migrate-approve-destructive-change-separately-07: interruption

Interrupt pre-effect and after possible effect. Original operation receipt or Unknown; never start duplicate adoption by guess.

### B077-migrate-approve-destructive-change-separately-08: legacy

Retain legacy workflow, identifiers, production names and observed skip behavior as compatibility evidence; no assurance from source alone.

### B077-migrate-approve-destructive-change-separately-09: owner-and-privacy-isolation

No live deployment or credentials, no data loss or side effect from synthetic evidence, no skipped gate represented as Pass.
