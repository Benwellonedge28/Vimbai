# Re-enable migration profile

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-063-OPENING-BALANCE-MIGRATION-HANDOFF.md) · [Source trace](../../BATCH-063-SOURCE-TRACE.md).

**Scope and design owners:** [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [RUNTIME-DESIGN.md](../../../rust/crates/platform/runtime/RUNTIME-DESIGN.md) · [migration_failure.md](../../../.github/workflows/docs/recovery/migration_failure.md)

**Typed input / prestate:** ReleaseDecision, FreshFence, CurrentSourceCut, RestoreProof

**Decision / exact output:** Eligible controlled resumption

**Qualification and no-effect condition:** Do not reuse a stale approval or inject a new opening

**Legacy compatibility:** Old operation outcomes remain authoritative

## Acceptance cases

### B063-qual-re-enable-migration-profile-01: control

Run declared fixture with exact Money, original row and mapped record scope; prove outcome and required evidence.

### B063-qual-re-enable-migration-profile-02: scope

Change source company, target Book, account ID, currency or cut while retaining matching labels or amounts. No undesired join or disclosure.

### B063-qual-re-enable-migration-profile-03: weak-proof

Replace required source bytes, independent controls, mapping grant or owner receipt with preview, totals equality or transport ACK.

### B063-qual-re-enable-migration-profile-04: missing-and-remainder

Test missing versus zero, wrong sign, precision excess or one-minor-unit difference when relevant. Never fabricate balance or suspense.

### B063-qual-re-enable-migration-profile-05: semantic-replay

Replay same scoped identity and canonical command then change its digest; no duplicate opening entry, item or forward effect.

### B063-qual-re-enable-migration-profile-06: cutover-race

Interleave overlapping source and forward data, changes to mapping, or destination activation; verify single authoritative writer and exact lineage.

### B063-qual-re-enable-migration-profile-07: interruption

Interrupt before and after possible commit; resolve same original identity. Unknown is not abort or permission for a second entry.

### B063-qual-re-enable-migration-profile-08: legacy

Capture exact retained source or repository shape and references; do not infer stronger evidence from existing status or labels.

### B063-qual-re-enable-migration-profile-09: no-new-economic-effect

Prove no invented receipts, disbursements, expenses, income, new historical journal transactions or external sends due solely to opening.
