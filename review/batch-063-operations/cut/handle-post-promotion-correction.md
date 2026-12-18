# Handle post-promotion correction

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-063-OPENING-BALANCE-MIGRATION-HANDOFF.md) · [Source trace](../../BATCH-063-SOURCE-TRACE.md).

**Scope and design owners:** [backend-migration.md](../../../rust/crates/adapters/database/docs/operations/backend-migration.md) · [MIGRATION.md](../../../rust/crates/platform/books/docs/MIGRATION.md) · [MIGRATION_RECOVERY.md](../../../rust/crates/platform/offline-sync/docs/operations/MIGRATION_RECOVERY.md)

**Typed input / prestate:** PromotionReceipt, TargetJournalHeads, ApprovedPlan

**Decision / exact output:** Forward compensating or re-migration plan

**Qualification and no-effect condition:** Never restore old writer blindly or delete posted deltas

**Legacy compatibility:** Preserve source and target history

## Acceptance cases

### B063-cut-handle-post-promotion-correction-01: control

Run declared fixture with exact Money, original row and mapped record scope; prove outcome and required evidence.

### B063-cut-handle-post-promotion-correction-02: scope

Change source company, target Book, account ID, currency or cut while retaining matching labels or amounts. No undesired join or disclosure.

### B063-cut-handle-post-promotion-correction-03: weak-proof

Replace required source bytes, independent controls, mapping grant or owner receipt with preview, totals equality or transport ACK.

### B063-cut-handle-post-promotion-correction-04: missing-and-remainder

Test missing versus zero, wrong sign, precision excess or one-minor-unit difference when relevant. Never fabricate balance or suspense.

### B063-cut-handle-post-promotion-correction-05: semantic-replay

Replay same scoped identity and canonical command then change its digest; no duplicate opening entry, item or forward effect.

### B063-cut-handle-post-promotion-correction-06: cutover-race

Interleave overlapping source and forward data, changes to mapping, or destination activation; verify single authoritative writer and exact lineage.

### B063-cut-handle-post-promotion-correction-07: interruption

Interrupt before and after possible commit; resolve same original identity. Unknown is not abort or permission for a second entry.

### B063-cut-handle-post-promotion-correction-08: legacy

Capture exact retained source or repository shape and references; do not infer stronger evidence from existing status or labels.

### B063-cut-handle-post-promotion-correction-09: no-new-economic-effect

Prove no invented receipts, disbursements, expenses, income, new historical journal transactions or external sends due solely to opening.
