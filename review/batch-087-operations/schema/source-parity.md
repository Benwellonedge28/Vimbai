# Source parity

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-087-HUSTLE-RELEASE-HANDOFF.md) · [Source trace](../../BATCH-087-SOURCE-TRACE.md).

**Scope and design owners:** [DATABASE-DESIGN.md](../../../rust/crates/adapters/database/DATABASE-DESIGN.md) · [FLUTTER-DESIGN.md](../../../apps/flutter/FLUTTER-DESIGN.md)

**Typed input / prestate:** RawDigestManifest TargetDigests ExactMoneyView

**Decision / exact output:** Prove exact 1234 cents and old raw bytes independently

**Qualification and no-effect condition:** Aggregate totals cannot hide corruption

**Legacy compatibility:** Preserve existing migration planner behavior; explicitly bind the new managed candidate to Verify mode and separately approved expansion.

## Acceptance cases

### B087-schema-source-parity-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B087-schema-source-parity-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B087-schema-source-parity-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B087-schema-source-parity-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B087-schema-source-parity-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B087-schema-source-parity-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B087-schema-source-parity-07: exact-replay

Repeat identical identity and digest; no new effect.

### B087-schema-source-parity-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B087-schema-source-parity-09: interleaving

Race a writer fence, archive cut or capability change; prove exactly one eligible mutation or a stable read.

### B087-schema-source-parity-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B087-schema-source-parity-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B087-schema-source-parity-12: owner-isolation

Assert isolated recovery and rollback cause no outbound dispatch, payments or changes to durable journals.
