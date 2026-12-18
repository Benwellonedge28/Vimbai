# Legacy metadata behavior

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-093-HUSTLE-OPTIONAL-GROWTH-HANDOFF.md) · [Source trace](../../BATCH-093-SOURCE-TRACE.md).

**Scope and design owners:** [FLUTTER-DESIGN.md](../../../apps/flutter/FLUTTER-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md)

**Typed input / prestate:** ExistingUpdateBook Fields Name_Description_Folder

**Decision / exact output:** Preserve metadata update route; profile activation separate

**Qualification and no-effect condition:** No using old updated status as transition certification

**Legacy compatibility:** Retain current schema-mode behavior and existing routes, with separately verified compatibility for any transition.

## Acceptance cases

### B093-cutover-legacy-metadata-behavior-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B093-cutover-legacy-metadata-behavior-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B093-cutover-legacy-metadata-behavior-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B093-cutover-legacy-metadata-behavior-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B093-cutover-legacy-metadata-behavior-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B093-cutover-legacy-metadata-behavior-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B093-cutover-legacy-metadata-behavior-07: exact-replay

Repeat identical identity and digest; no new effect.

### B093-cutover-legacy-metadata-behavior-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B093-cutover-legacy-metadata-behavior-09: interleaving

Race competing profile changes, role revocation or an unresolved pre-cut transaction; prove exactly one eligible mutation or a stable read.

### B093-cutover-legacy-metadata-behavior-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B093-cutover-legacy-metadata-behavior-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B093-cutover-legacy-metadata-behavior-12: owner-isolation

Assert no filings, communications, transfers, financial entries or automatic cross-Book adoption.
