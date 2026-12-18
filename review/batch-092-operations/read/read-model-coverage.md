# Read-model coverage

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-092-HUSTLE-TRADE-CREDIT-HANDOFF.md) · [Source trace](../../BATCH-092-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md)

**Typed input / prestate:** LedgerCommitW ReceiptReadW CompleteClaimSet

**Decision / exact output:** Certify results only at matching complete cut

**Qualification and no-effect condition:** Return unavailable on lag, never zero default

**Legacy compatibility:** Preserve existing reports and replay totals. A verified scoped receipt chain is required for the new view.

## Acceptance cases

### B092-read-read-model-coverage-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B092-read-read-model-coverage-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B092-read-read-model-coverage-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B092-read-read-model-coverage-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B092-read-read-model-coverage-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B092-read-read-model-coverage-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B092-read-read-model-coverage-07: exact-replay

Repeat identical identity and digest; no new effect.

### B092-read-read-model-coverage-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B092-read-read-model-coverage-09: interleaving

Race competing payment application, independent correction or period closure; prove exactly one eligible mutation or a stable read.

### B092-read-read-model-coverage-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B092-read-read-model-coverage-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B092-read-read-model-coverage-12: owner-isolation

Assert zero outbound collection or transfer; only separately qualified journals can change posted balances.
