# Private Book switch

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-085-OFFLINE-HUSTLE-HANDOFF.md) · [Source trace](../../BATCH-085-SOURCE-TRACE.md).

**Scope and design owners:** [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md)

**Typed input / prestate:** ActiveContext Changed OriginBookKey

**Decision / exact output:** Clear screen and open only authorized new view while keeping original draft safely stored

**Qualification and no-effect condition:** Never leak old Book fields via badges or drawer

**Legacy compatibility:** Retain legacy signed journal receipt behavior; do not turn local Draft or SyncAccepted into Posted.

## Acceptance cases

### B085-status-private-book-switch-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B085-status-private-book-switch-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B085-status-private-book-switch-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B085-status-private-book-switch-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B085-status-private-book-switch-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B085-status-private-book-switch-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B085-status-private-book-switch-07: exact-replay

Repeat identical identity and digest; no new effect.

### B085-status-private-book-switch-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B085-status-private-book-switch-09: interleaving

Race a duplicate tap, Book switch, authz revocation or reconnect; prove exactly one eligible mutation or a stable read.

### B085-status-private-book-switch-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B085-status-private-book-switch-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B085-status-private-book-switch-12: owner-isolation

Assert no stock decrement, funds movement, official receipt or ledger mutation from this pilot.
