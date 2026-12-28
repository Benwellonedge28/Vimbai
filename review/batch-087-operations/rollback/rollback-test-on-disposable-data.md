# Rollback test on disposable data

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-087-HUSTLE-RELEASE-HANDOFF.md) · [Source trace](../../BATCH-087-SOURCE-TRACE.md).

**Scope and design owners:** [API-SERVER-DESIGN.md](../../../rust/apps/api-server/API-SERVER-DESIGN.md) · [RUNTIME-DESIGN.md](../../../rust/crates/platform/runtime/RUNTIME-DESIGN.md)

**Typed input / prestate:** RecoveryManifest ExactOldReader ReadbackOracle

**Decision / exact output:** Exercise compatible path and disallow provider traffic

**Qualification and no-effect condition:** No prod rollout or external effect

**Legacy compatibility:** Preserve current tag workflow but do not use version or pod rollout status as schema-compatibility or data proof.

## Acceptance cases

### B087-rollback-rollback-test-on-disposable-data-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B087-rollback-rollback-test-on-disposable-data-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B087-rollback-rollback-test-on-disposable-data-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B087-rollback-rollback-test-on-disposable-data-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B087-rollback-rollback-test-on-disposable-data-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B087-rollback-rollback-test-on-disposable-data-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B087-rollback-rollback-test-on-disposable-data-07: exact-replay

Repeat identical identity and digest; no new effect.

### B087-rollback-rollback-test-on-disposable-data-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B087-rollback-rollback-test-on-disposable-data-09: interleaving

Race a writer fence, archive cut or capability change; prove exactly one eligible mutation or a stable read.

### B087-rollback-rollback-test-on-disposable-data-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B087-rollback-rollback-test-on-disposable-data-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B087-rollback-rollback-test-on-disposable-data-12: owner-isolation

Assert isolated recovery and rollback cause no outbound dispatch, payments or changes to durable journals.
