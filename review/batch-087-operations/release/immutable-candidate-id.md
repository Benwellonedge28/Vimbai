# Immutable candidate ID

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-087-HUSTLE-RELEASE-HANDOFF.md) · [Source trace](../../BATCH-087-SOURCE-TRACE.md).

**Scope and design owners:** [WORKFLOWS-DESIGN.md](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md) · [HUSTLE-BOOK-DESIGN.md](../../../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md)

**Typed input / prestate:** SourceCommit AndroidArtifact ServerArtifact ConfigDigest

**Decision / exact output:** Bind qualification to exact artifacts and configuration

**Qualification and no-effect condition:** Version label alone cannot substitute

**Legacy compatibility:** Preserve existing CI and workflows; skipped tests do not qualify exact application behavior.

## Acceptance cases

### B087-release-immutable-candidate-id-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B087-release-immutable-candidate-id-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B087-release-immutable-candidate-id-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B087-release-immutable-candidate-id-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B087-release-immutable-candidate-id-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B087-release-immutable-candidate-id-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B087-release-immutable-candidate-id-07: exact-replay

Repeat identical identity and digest; no new effect.

### B087-release-immutable-candidate-id-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B087-release-immutable-candidate-id-09: interleaving

Race a writer fence, archive cut or capability change; prove exactly one eligible mutation or a stable read.

### B087-release-immutable-candidate-id-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B087-release-immutable-candidate-id-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B087-release-immutable-candidate-id-12: owner-isolation

Assert isolated recovery and rollback cause no outbound dispatch, payments or changes to durable journals.
