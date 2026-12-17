# Apply actual forward disbursement

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-063-OPENING-BALANCE-MIGRATION-HANDOFF.md) · [Source trace](../../BATCH-063-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** Post-cut independent USD10 disbursement and valid AP allocation after prior qualified receipt

**Decision / exact output:** On qualified accounting settlement Bank95 and AP30

**Qualification and no-effect condition:** No synthesis from historical status

**Legacy compatibility:** Keep source and settlement IDs

## Acceptance cases

### B063-bridge-apply-actual-forward-disbursement-01: control

Run declared fixture with exact Money, original row and mapped record scope; prove outcome and required evidence.

### B063-bridge-apply-actual-forward-disbursement-02: scope

Change source company, target Book, account ID, currency or cut while retaining matching labels or amounts. No undesired join or disclosure.

### B063-bridge-apply-actual-forward-disbursement-03: weak-proof

Replace required source bytes, independent controls, mapping grant or owner receipt with preview, totals equality or transport ACK.

### B063-bridge-apply-actual-forward-disbursement-04: missing-and-remainder

Test missing versus zero, wrong sign, precision excess or one-minor-unit difference when relevant. Never fabricate balance or suspense.

### B063-bridge-apply-actual-forward-disbursement-05: semantic-replay

Replay same scoped identity and canonical command then change its digest; no duplicate opening entry, item or forward effect.

### B063-bridge-apply-actual-forward-disbursement-06: cutover-race

Interleave overlapping source and forward data, changes to mapping, or destination activation; verify single authoritative writer and exact lineage.

### B063-bridge-apply-actual-forward-disbursement-07: interruption

Interrupt before and after possible commit; resolve same original identity. Unknown is not abort or permission for a second entry.

### B063-bridge-apply-actual-forward-disbursement-08: legacy

Capture exact retained source or repository shape and references; do not infer stronger evidence from existing status or labels.

### B063-bridge-apply-actual-forward-disbursement-09: no-new-economic-effect

Prove no invented receipts, disbursements, expenses, income, new historical journal transactions or external sends due solely to opening.
