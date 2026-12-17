# Posted business-funded cut

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-091-HUSTLE-MIXED-EXPENSE-HANDOFF.md) · [Source trace](../../BATCH-091-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [PAYABLES-DESIGN.md](../../../rust/crates/domains/payables/PAYABLES-DESIGN.md)

**Typed input / prestate:** ExpenseReceipt DrawReceipt CashLineage SameWatermark

**Decision / exact output:** Show expense18 draw6 outflow24 separately where granted

**Qualification and no-effect condition:** Do not equate Merchant Total, business expense and cash

**Legacy compatibility:** Preserve legacy expense and report responses; new evidence-qualified views cannot silently reinterpret totals.

## Acceptance cases

### B091-proof-posted-business-funded-cut-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B091-proof-posted-business-funded-cut-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B091-proof-posted-business-funded-cut-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B091-proof-posted-business-funded-cut-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B091-proof-posted-business-funded-cut-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B091-proof-posted-business-funded-cut-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B091-proof-posted-business-funded-cut-07: exact-replay

Repeat identical identity and digest; no new effect.

### B091-proof-posted-business-funded-cut-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B091-proof-posted-business-funded-cut-09: interleaving

Race competing payer matches, cash recognition or period fencing; prove exactly one eligible mutation or a stable read.

### B091-proof-posted-business-funded-cut-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B091-proof-posted-business-funded-cut-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B091-proof-posted-business-funded-cut-12: owner-isolation

Assert no external transfer or automatic cross-Book write; only qualified journal commands affect Book balances.
