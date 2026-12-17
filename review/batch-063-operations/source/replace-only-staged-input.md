# Replace only staged input

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-063-OPENING-BALANCE-MIGRATION-HANDOFF.md) · [Source trace](../../BATCH-063-SOURCE-TRACE.md).

**Scope and design owners:** [IMPORT.md](../../../rust/crates/platform/integrations/docs/IMPORT.md) · [MIGRATION-SPECIFICATION.md](../../../rust/crates/platform/integrations/specifications/MIGRATION-SPECIFICATION.md) · [IMPORT_RECORDS.md](../../../rust/crates/platform/integrations/docs/operations/IMPORT_RECORDS.md)

**Typed input / prestate:** StageId, ExpectedRev, CorrectionSource, Digest

**Decision / exact output:** Successor staging revision

**Qualification and no-effect condition:** Admitted history cannot be edited by reimport

**Legacy compatibility:** Original staging receipt remains

## Acceptance cases

### B063-source-replace-only-staged-input-01: control

Run declared fixture with exact Money, original row and mapped record scope; prove outcome and required evidence.

### B063-source-replace-only-staged-input-02: scope

Change source company, target Book, account ID, currency or cut while retaining matching labels or amounts. No undesired join or disclosure.

### B063-source-replace-only-staged-input-03: weak-proof

Replace required source bytes, independent controls, mapping grant or owner receipt with preview, totals equality or transport ACK.

### B063-source-replace-only-staged-input-04: missing-and-remainder

Test missing versus zero, wrong sign, precision excess or one-minor-unit difference when relevant. Never fabricate balance or suspense.

### B063-source-replace-only-staged-input-05: semantic-replay

Replay same scoped identity and canonical command then change its digest; no duplicate opening entry, item or forward effect.

### B063-source-replace-only-staged-input-06: cutover-race

Interleave overlapping source and forward data, changes to mapping, or destination activation; verify single authoritative writer and exact lineage.

### B063-source-replace-only-staged-input-07: interruption

Interrupt before and after possible commit; resolve same original identity. Unknown is not abort or permission for a second entry.

### B063-source-replace-only-staged-input-08: legacy

Capture exact retained source or repository shape and references; do not infer stronger evidence from existing status or labels.

### B063-source-replace-only-staged-input-09: no-new-economic-effect

Prove no invented receipts, disbursements, expenses, income, new historical journal transactions or external sends due solely to opening.
