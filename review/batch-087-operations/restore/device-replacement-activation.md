# Device replacement activation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-087-HUSTLE-RELEASE-HANDOFF.md) · [Source trace](../../BATCH-087-SOURCE-TRACE.md).

**Scope and design owners:** [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md)

**Typed input / prestate:** ArchivedOrigin ActiveDevice EnrollmentProof OwnerApproval

**Decision / exact output:** Preserve archived identity separately from authorized delivery authority

**Qualification and no-effect condition:** Never silently rewrite origin device generation

**Legacy compatibility:** Keep legacy backup and restore metadata types, but do not interpret completed status as verified archive success.

## Acceptance cases

### B087-restore-device-replacement-activation-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B087-restore-device-replacement-activation-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B087-restore-device-replacement-activation-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B087-restore-device-replacement-activation-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B087-restore-device-replacement-activation-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B087-restore-device-replacement-activation-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B087-restore-device-replacement-activation-07: exact-replay

Repeat identical identity and digest; no new effect.

### B087-restore-device-replacement-activation-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B087-restore-device-replacement-activation-09: interleaving

Race a writer fence, archive cut or capability change; prove exactly one eligible mutation or a stable read.

### B087-restore-device-replacement-activation-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B087-restore-device-replacement-activation-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B087-restore-device-replacement-activation-12: owner-isolation

Assert isolated recovery and rollback cause no outbound dispatch, payments or changes to durable journals.
