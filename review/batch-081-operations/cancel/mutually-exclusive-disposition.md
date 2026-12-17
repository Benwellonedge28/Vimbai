# Mutually exclusive disposition

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-081-PREPAID-SERVICE-HANDOFF.md) · [Source trace](../../BATCH-081-SOURCE-TRACE.md).

**Scope and design owners:** [PAYABLES-DESIGN.md](../../../rust/crates/domains/payables/PAYABLES-DESIGN.md) · [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md)

**Typed input / prestate:** AssetRemainingSlice QualifiedExistingBranch ProposedBranch

**Decision / exact output:** Reserve only remaining carrying value once

**Qualification and no-effect condition:** Cannot write off and reclassify same slice twice

**Legacy compatibility:** New cancellation and refund disposition are proposed, not current record_prepayment or bank feed semantics.

## Acceptance cases

### B081-cancel-mutually-exclusive-disposition-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B081-cancel-mutually-exclusive-disposition-02: scope

Change the Book, service obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B081-cancel-mutually-exclusive-disposition-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B081-cancel-mutually-exclusive-disposition-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B081-cancel-mutually-exclusive-disposition-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B081-cancel-mutually-exclusive-disposition-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B081-cancel-mutually-exclusive-disposition-07: exact-replay

Repeat identical identity and digest; no new effect.

### B081-cancel-mutually-exclusive-disposition-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B081-cancel-mutually-exclusive-disposition-09: interleaving

Race a period fence, a competing release or cancellation; prove exactly one eligible mutation or a stable read.

### B081-cancel-mutually-exclusive-disposition-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B081-cancel-mutually-exclusive-disposition-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B081-cancel-mutually-exclusive-disposition-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, schedule, cancellation alone, external observation or report. Posting operations are limited to their declared journal.
