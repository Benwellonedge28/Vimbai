# Observation-only report

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-091-HUSTLE-MIXED-EXPENSE-HANDOFF.md) · [Source trace](../../BATCH-091-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [PAYABLES-DESIGN.md](../../../rust/crates/domains/payables/PAYABLES-DESIGN.md)

**Typed input / prestate:** Document24 ConfirmedOutsideDebit NoPostingReceipt

**Decision / exact output:** Display evidence scope, no qualified posted classification

**Qualification and no-effect condition:** Do not represent cleared outside payment as business expense fully posted

**Legacy compatibility:** Preserve legacy expense and report responses; new evidence-qualified views cannot silently reinterpret totals.

## Acceptance cases

### B091-proof-observation-only-report-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B091-proof-observation-only-report-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B091-proof-observation-only-report-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B091-proof-observation-only-report-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B091-proof-observation-only-report-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B091-proof-observation-only-report-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B091-proof-observation-only-report-07: exact-replay

Repeat identical identity and digest; no new effect.

### B091-proof-observation-only-report-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B091-proof-observation-only-report-09: interleaving

Race competing payer matches, cash recognition or period fencing; prove exactly one eligible mutation or a stable read.

### B091-proof-observation-only-report-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B091-proof-observation-only-report-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B091-proof-observation-only-report-12: owner-isolation

Assert no external transfer or automatic cross-Book write; only qualified journal commands affect Book balances.
