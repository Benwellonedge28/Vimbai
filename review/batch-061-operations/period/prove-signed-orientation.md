# Prove signed orientation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-061-FISCAL-CLOSE-HANDOFF.md) · [Source trace](../../BATCH-061-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [periods.rs.md](../../../rust/crates/domains/accounting/src/periods.rs.md) · [period_access.rs.md](../../../rust/crates/domains/security/src/ledger_security/period_access.rs.md)

**Typed input / prestate:** SignedAmount, AccountMapRev, BasisRefs

**Decision / exact output:** Balanced and typed candidate lines

**Qualification and no-effect condition:** Reject clipped or absolute substitutions

**Legacy compatibility:** Map old signs explicitly

## Acceptance cases

### B061-period-prove-signed-orientation-01: control

Run the exact typed operation on named P1/P2 cuts and check output plus the persisted owner receipt.

### B061-period-prove-signed-orientation-02: scope

Substitute different Book, legal entity, ledger account, period, report profile or currency with matching labels. No unauthorized state or disclosure.

### B061-period-prove-signed-orientation-03: missing-proof

Substitute balanced totals, soft close, report generated status, payment acknowledgement or an unrelated checklist for required owner evidence.

### B061-period-prove-signed-orientation-04: boundary

Use boundary dates, stale epoch, missing/signed/nonzero amount or one-minor-unit difference according to the typed contract. No hidden clipping or reopening.

### B061-period-prove-signed-orientation-05: replay

Replay the exact scoped identity, then change its digest. Check no duplicate balance correction, issue or fence transition.

### B061-period-prove-signed-orientation-06: interleaving

Exercise conflicting close and append, reopen and stale queue, or report and correction cuts. Neither published snapshots nor original journals are rewritten.

### B061-period-prove-signed-orientation-07: interrupted

Interrupt before or after possible commit; recover via original identity, cut and owner; unknown is not no-effect.

### B061-period-prove-signed-orientation-08: legacy

Capture pinned legacy behavior independently and retain response shape, rows, terms and IDs without upgrading evidence strength.

### B061-period-prove-signed-orientation-09: owner-isolation

Require independent evidence for fiscal close, journals, issued reports and bank/stock effects; no external send or unsupported reopening.
