# Supplier identity migration

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-080-ACCRUAL-REVERSAL-HANDOFF.md) · [Source trace](../../BATCH-080-SOURCE-TRACE.md).

**Scope and design owners:** [PAYABLES-DESIGN.md](../../../rust/crates/domains/payables/PAYABLES-DESIGN.md) · [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md)

**Typed input / prestate:** PriorSupplierId CurrentAlias ExactOwnerMapping

**Decision / exact output:** Keep stable historical bill counterparty and new alias for authorized reads

**Qualification and no-effect condition:** Never equate vendors just by display name

**Legacy compatibility:** Keep current creditor movement replay separate from protected invoice and accrual matching.

## Acceptance cases

### B080-bill-supplier-identity-migration-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B080-bill-supplier-identity-migration-02: scope

Change the Book, service obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B080-bill-supplier-identity-migration-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B080-bill-supplier-identity-migration-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B080-bill-supplier-identity-migration-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B080-bill-supplier-identity-migration-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B080-bill-supplier-identity-migration-07: exact-replay

Repeat identical identity and digest; no new effect.

### B080-bill-supplier-identity-migration-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B080-bill-supplier-identity-migration-09: interleaving

Race a period fence, same-coverage recognition or reversal; prove exactly one eligible mutation or a stable read.

### B080-bill-supplier-identity-migration-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B080-bill-supplier-identity-migration-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B080-bill-supplier-identity-migration-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, schedule, matching proposal or report. Posting operations are limited to their declared journal.
