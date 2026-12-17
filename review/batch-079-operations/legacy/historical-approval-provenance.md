# Historical approval provenance

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-079-REIMBURSEMENT-HANDOFF.md) · [Source trace](../../BATCH-079-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [PAYROLL-DESIGN.md](../../../rust/crates/domains/payroll/PAYROLL-DESIGN.md)

**Typed input / prestate:** LegacyClaim LegacyStatus KnownEvidence OptionalLedgerReceipt

**Decision / exact output:** Preserve state and label LegacyUnverified unless owner confirms evidence

**Qualification and no-effect condition:** Never fabricate paid or posted status

**Legacy compatibility:** Preserve fields, defaults, known categories and pagination; legacy summary is not a complete/qualified multi-currency liability report.

## Acceptance cases

### B079-legacy-historical-approval-provenance-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B079-legacy-historical-approval-provenance-02: scope

Change the Book, employee or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B079-legacy-historical-approval-provenance-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B079-legacy-historical-approval-provenance-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B079-legacy-historical-approval-provenance-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B079-legacy-historical-approval-provenance-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B079-legacy-historical-approval-provenance-07: exact-replay

Repeat identical identity and digest; no new effect.

### B079-legacy-historical-approval-provenance-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B079-legacy-historical-approval-provenance-09: interleaving

Race a claim revision, posting or allocation; prove exactly one eligible mutation or a stable read.

### B079-legacy-historical-approval-provenance-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B079-legacy-historical-approval-provenance-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B079-legacy-historical-approval-provenance-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, approval, observation or report. Posting operations are limited to their declared journal.
