# Reject duplicate effect across paths

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-061-FISCAL-CLOSE-HANDOFF.md) · [Source trace](../../BATCH-061-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md)

**Typed input / prestate:** SourceAdjustmentId, R2 proposal, PriorP2PostingRef

**Decision / exact output:** Linked accounting reconciliation or blocked proposal

**Qualification and no-effect condition:** Do not count USD12 twice in certified combined views

**Legacy compatibility:** Preserve distinct original references

## Acceptance cases

### B061-report-reject-duplicate-effect-across-paths-01: control

Run the exact typed operation on named P1/P2 cuts and check output plus the persisted owner receipt.

### B061-report-reject-duplicate-effect-across-paths-02: scope

Substitute different Book, legal entity, ledger account, period, report profile or currency with matching labels. No unauthorized state or disclosure.

### B061-report-reject-duplicate-effect-across-paths-03: missing-proof

Substitute balanced totals, soft close, report generated status, payment acknowledgement or an unrelated checklist for required owner evidence.

### B061-report-reject-duplicate-effect-across-paths-04: boundary

Use boundary dates, stale epoch, missing/signed/nonzero amount or one-minor-unit difference according to the typed contract. No hidden clipping or reopening.

### B061-report-reject-duplicate-effect-across-paths-05: replay

Replay the exact scoped identity, then change its digest. Check no duplicate balance correction, issue or fence transition.

### B061-report-reject-duplicate-effect-across-paths-06: interleaving

Exercise conflicting close and append, reopen and stale queue, or report and correction cuts. Neither published snapshots nor original journals are rewritten.

### B061-report-reject-duplicate-effect-across-paths-07: interrupted

Interrupt before or after possible commit; recover via original identity, cut and owner; unknown is not no-effect.

### B061-report-reject-duplicate-effect-across-paths-08: legacy

Capture pinned legacy behavior independently and retain response shape, rows, terms and IDs without upgrading evidence strength.

### B061-report-reject-duplicate-effect-across-paths-09: owner-isolation

Require independent evidence for fiscal close, journals, issued reports and bank/stock effects; no external send or unsupported reopening.
