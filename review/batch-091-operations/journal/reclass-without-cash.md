# Reclass without cash

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-091-HUSTLE-MIXED-EXPENSE-HANDOFF.md) · [Source trace](../../BATCH-091-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** Posted1800_600 RevisedSplit BalancedCorrectingIntent

**Decision / exact output:** Append approved classification correction with no repeated cash leg

**Qualification and no-effect condition:** No overwrite of earlier earnings or transaction history

**Legacy compatibility:** Preserve Cashbook status and existing ledger behavior; status changes are not independent durable journal receipts.

## Acceptance cases

### B091-journal-reclass-without-cash-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B091-journal-reclass-without-cash-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B091-journal-reclass-without-cash-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B091-journal-reclass-without-cash-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B091-journal-reclass-without-cash-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B091-journal-reclass-without-cash-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B091-journal-reclass-without-cash-07: exact-replay

Repeat identical identity and digest; no new effect.

### B091-journal-reclass-without-cash-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B091-journal-reclass-without-cash-09: interleaving

Race competing payer matches, cash recognition or period fencing; prove exactly one eligible mutation or a stable read.

### B091-journal-reclass-without-cash-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B091-journal-reclass-without-cash-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B091-journal-reclass-without-cash-12: owner-isolation

Assert no external transfer or automatic cross-Book write; only qualified journal commands affect Book balances.
