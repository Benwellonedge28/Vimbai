# Record opening classification

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-063-OPENING-BALANCE-MIGRATION-HANDOFF.md) · [Source trace](../../BATCH-063-SOURCE-TRACE.md).

**Scope and design owners:** [opening_balances.rs.md](../../../rust/crates/domains/accounting/src/opening_balances.rs.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** JournalId, OpeningTag, SourceCut

**Decision / exact output:** Opening balances not operating income or expense

**Qualification and no-effect condition:** Do not classify as sale, bill or cash event

**Legacy compatibility:** Map old labels explicitly

## Acceptance cases

### B063-ledger-record-opening-classification-01: control

Run declared fixture with exact Money, original row and mapped record scope; prove outcome and required evidence.

### B063-ledger-record-opening-classification-02: scope

Change source company, target Book, account ID, currency or cut while retaining matching labels or amounts. No undesired join or disclosure.

### B063-ledger-record-opening-classification-03: weak-proof

Replace required source bytes, independent controls, mapping grant or owner receipt with preview, totals equality or transport ACK.

### B063-ledger-record-opening-classification-04: missing-and-remainder

Test missing versus zero, wrong sign, precision excess or one-minor-unit difference when relevant. Never fabricate balance or suspense.

### B063-ledger-record-opening-classification-05: semantic-replay

Replay same scoped identity and canonical command then change its digest; no duplicate opening entry, item or forward effect.

### B063-ledger-record-opening-classification-06: cutover-race

Interleave overlapping source and forward data, changes to mapping, or destination activation; verify single authoritative writer and exact lineage.

### B063-ledger-record-opening-classification-07: interruption

Interrupt before and after possible commit; resolve same original identity. Unknown is not abort or permission for a second entry.

### B063-ledger-record-opening-classification-08: legacy

Capture exact retained source or repository shape and references; do not infer stronger evidence from existing status or labels.

### B063-ledger-record-opening-classification-09: no-new-economic-effect

Prove no invented receipts, disbursements, expenses, income, new historical journal transactions or external sends due solely to opening.
