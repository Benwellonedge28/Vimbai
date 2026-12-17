# Preserve unseen delta order

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-063-OPENING-BALANCE-MIGRATION-HANDOFF.md) · [Source trace](../../BATCH-063-SOURCE-TRACE.md).

**Scope and design owners:** [backend-migration.md](../../../rust/crates/adapters/database/docs/operations/backend-migration.md) · [MIGRATION.md](../../../rust/crates/platform/books/docs/MIGRATION.md) · [MIGRATION_RECOVERY.md](../../../rust/crates/platform/offline-sync/docs/operations/MIGRATION_RECOVERY.md)

**Typed input / prestate:** LastSourceSeq, NextSourceSeq, SourcePartition

**Decision / exact output:** Contiguous admitted range or buffering

**Qualification and no-effect condition:** Block missing sequence; do not infer absence from idle feed

**Legacy compatibility:** Record raw ordering before replay

## Acceptance cases

### B063-cut-preserve-unseen-delta-order-01: control

Run declared fixture with exact Money, original row and mapped record scope; prove outcome and required evidence.

### B063-cut-preserve-unseen-delta-order-02: scope

Change source company, target Book, account ID, currency or cut while retaining matching labels or amounts. No undesired join or disclosure.

### B063-cut-preserve-unseen-delta-order-03: weak-proof

Replace required source bytes, independent controls, mapping grant or owner receipt with preview, totals equality or transport ACK.

### B063-cut-preserve-unseen-delta-order-04: missing-and-remainder

Test missing versus zero, wrong sign, precision excess or one-minor-unit difference when relevant. Never fabricate balance or suspense.

### B063-cut-preserve-unseen-delta-order-05: semantic-replay

Replay same scoped identity and canonical command then change its digest; no duplicate opening entry, item or forward effect.

### B063-cut-preserve-unseen-delta-order-06: cutover-race

Interleave overlapping source and forward data, changes to mapping, or destination activation; verify single authoritative writer and exact lineage.

### B063-cut-preserve-unseen-delta-order-07: interruption

Interrupt before and after possible commit; resolve same original identity. Unknown is not abort or permission for a second entry.

### B063-cut-preserve-unseen-delta-order-08: legacy

Capture exact retained source or repository shape and references; do not infer stronger evidence from existing status or labels.

### B063-cut-preserve-unseen-delta-order-09: no-new-economic-effect

Prove no invented receipts, disbursements, expenses, income, new historical journal transactions or external sends due solely to opening.
