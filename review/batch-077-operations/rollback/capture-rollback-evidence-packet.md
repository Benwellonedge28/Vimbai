# Capture rollback evidence packet

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-077-RELEASE-QUALIFICATION-HANDOFF.md) · [Source trace](../../BATCH-077-SOURCE-TRACE.md).

**Scope and design owners:** [rollback.md](../../../docs/trust-ci/workflows/docs/recovery/rollback.md) · [disaster_recovery.md](../../../docs/trust-ci/workflows/docs/recovery/disaster_recovery.md) · [RUNTIME-DESIGN.md](../../../rust/crates/runtime/RUNTIME-DESIGN.md)

**Typed input / prestate:** R1/R2 digests, schema cuts, decisions, expected and observed results

**Decision / exact output:** Immutable audit artifacts

**Qualification and no-effect condition:** No credential or private fixture data in logs

**Legacy compatibility:** Keep prior release packet unchanged

## Acceptance cases

### B077-rollback-capture-rollback-evidence-packet-01: control

Inspect synthetic exact candidate bytes/digest and gate facts, target state and specific owner outcome.

### B077-rollback-capture-rollback-evidence-packet-02: scope

Swap target environment, component, platform, policy cut, source or artifact without changing labels; reject unsupported inference.

### B077-rollback-capture-rollback-evidence-packet-03: weak-proof

Substitute green overall check, skipped test, same tag, rollout ACK or backup metadata for exact observed authority.

### B077-rollback-capture-rollback-evidence-packet-04: boundary

Use stale eligibility, missing mandatory case, unqualified schema, single-sided writer mode or nonmatching cut as applicable; no silent fallback.

### B077-rollback-capture-rollback-evidence-packet-05: replay

Retry exact operation then altered digest. Verify no duplicate promotion, destructive migration, rollback or release pointer change.

### B077-rollback-capture-rollback-evidence-packet-06: interleaving

Race writer admission, migration fence, abort/promotion or target replacement. Preserve outcomes and verify actual qualified ordering.

### B077-rollback-capture-rollback-evidence-packet-07: interruption

Interrupt pre-effect and after possible effect. Original operation receipt or Unknown; never start duplicate adoption by guess.

### B077-rollback-capture-rollback-evidence-packet-08: legacy

Retain legacy workflow, identifiers, production names and observed skip behavior as compatibility evidence; no assurance from source alone.

### B077-rollback-capture-rollback-evidence-packet-09: owner-and-privacy-isolation

No live deployment or credentials, no data loss or side effect from synthetic evidence, no skipped gate represented as Pass.
