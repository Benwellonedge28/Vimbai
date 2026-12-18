# Construct regular correction plan

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-061-FISCAL-CLOSE-HANDOFF.md) · [Source trace](../../BATCH-061-SOURCE-TRACE.md).

**Scope and design owners:** [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [protected_period.rs.md](../../../rust/crates/adapters/database/src/protected_period.rs.md) · [INVENTORY-DESIGN.md](../../../rust/crates/domains/inventory/INVENTORY-DESIGN.md)

**Typed input / prestate:** FactId, PlanRev, EffectiveP1, PostingP2, USD12

**Decision / exact output:** Dr expense12/Cr accrued payable12 candidate

**Qualification and no-effect condition:** Economic fact and both lines must qualify; no money movement

**Legacy compatibility:** Keep P1 as separate reference

## Acceptance cases

### B061-late-construct-regular-correction-plan-01: control

Run the exact typed operation on named P1/P2 cuts and check output plus the persisted owner receipt.

### B061-late-construct-regular-correction-plan-02: scope

Substitute different Book, legal entity, ledger account, period, report profile or currency with matching labels. No unauthorized state or disclosure.

### B061-late-construct-regular-correction-plan-03: missing-proof

Substitute balanced totals, soft close, report generated status, payment acknowledgement or an unrelated checklist for required owner evidence.

### B061-late-construct-regular-correction-plan-04: boundary

Use boundary dates, stale epoch, missing/signed/nonzero amount or one-minor-unit difference according to the typed contract. No hidden clipping or reopening.

### B061-late-construct-regular-correction-plan-05: replay

Replay the exact scoped identity, then change its digest. Check no duplicate balance correction, issue or fence transition.

### B061-late-construct-regular-correction-plan-06: interleaving

Exercise conflicting close and append, reopen and stale queue, or report and correction cuts. Neither published snapshots nor original journals are rewritten.

### B061-late-construct-regular-correction-plan-07: interrupted

Interrupt before or after possible commit; recover via original identity, cut and owner; unknown is not no-effect.

### B061-late-construct-regular-correction-plan-08: legacy

Capture pinned legacy behavior independently and retain response shape, rows, terms and IDs without upgrading evidence strength.

### B061-late-construct-regular-correction-plan-09: owner-isolation

Require independent evidence for fiscal close, journals, issued reports and bank/stock effects; no external send or unsupported reopening.
