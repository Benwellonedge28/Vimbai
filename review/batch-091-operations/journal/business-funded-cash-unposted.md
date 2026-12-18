# Business-funded cash unposted

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-091-HUSTLE-MIXED-EXPENSE-HANDOFF.md) · [Source trace](../../BATCH-091-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** O1 ApprovedSplit DrawDecision OpenPeriod UnusedMovement

**Decision / exact output:** Post Dr expense1800 Dr draw600 Cr cash2400 exactly once

**Qualification and no-effect condition:** Ambiguous prior cash recognition blocks

**Legacy compatibility:** Preserve Cashbook status and existing ledger behavior; status changes are not independent durable journal receipts.

## Acceptance cases

### B091-journal-business-funded-cash-unposted-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B091-journal-business-funded-cash-unposted-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B091-journal-business-funded-cash-unposted-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B091-journal-business-funded-cash-unposted-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B091-journal-business-funded-cash-unposted-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B091-journal-business-funded-cash-unposted-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B091-journal-business-funded-cash-unposted-07: exact-replay

Repeat identical identity and digest; no new effect.

### B091-journal-business-funded-cash-unposted-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B091-journal-business-funded-cash-unposted-09: interleaving

Race competing payer matches, cash recognition or period fencing; prove exactly one eligible mutation or a stable read.

### B091-journal-business-funded-cash-unposted-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B091-journal-business-funded-cash-unposted-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B091-journal-business-funded-cash-unposted-12: owner-isolation

Assert no external transfer or automatic cross-Book write; only qualified journal commands affect Book balances.
