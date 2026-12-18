# Legacy expense-route parity

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-082-HOUSEHOLD-SHARED-COSTS-HANDOFF.md) · [Source trace](../../BATCH-082-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md)

**Typed input / prestate:** PinnedLegacyExpenseView ProtectedOptIn

**Decision / exact output:** Preserve employee status route and narrow response

**Qualification and no-effect condition:** Never remap approved status to member consent

**Legacy compatibility:** Do not treat an existing report response as proof of durable application or a complete authorized as-of cut.

## Acceptance cases

### B082-report-legacy-expense-route-parity-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B082-report-legacy-expense-route-parity-02: scope

Change the Book, member, obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B082-report-legacy-expense-route-parity-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B082-report-legacy-expense-route-parity-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B082-report-legacy-expense-route-parity-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B082-report-legacy-expense-route-parity-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B082-report-legacy-expense-route-parity-07: exact-replay

Repeat identical identity and digest; no new effect.

### B082-report-legacy-expense-route-parity-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B082-report-legacy-expense-route-parity-09: interleaving

Race a consent revision, membership change or competing application; prove exactly one eligible mutation or a stable read.

### B082-report-legacy-expense-route-parity-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B082-report-legacy-expense-route-parity-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B082-report-legacy-expense-route-parity-12: owner-isolation

Assert no outbound transfer, general-ledger effect, or change to either Household or personal cash.
