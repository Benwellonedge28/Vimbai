# Effective termination

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-081-PREPAID-SERVICE-HANDOFF.md) · [Source trace](../../BATCH-081-SOURCE-TRACE.md).

**Scope and design owners:** [PAYABLES-DESIGN.md](../../../rust/crates/domains/payables/PAYABLES-DESIGN.md) · [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md)

**Typed input / prestate:** Contract CancellationReceipt LastEligibleP2 SliceP3 ExpectedRev

**Decision / exact output:** Halt future proposal and retain carrying amount33.33 pending review

**Qualification and no-effect condition:** Notice alone cannot create expense or refund

**Legacy compatibility:** New cancellation and refund disposition are proposed, not current record_prepayment or bank feed semantics.

## Acceptance cases

### B081-cancel-effective-termination-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B081-cancel-effective-termination-02: scope

Change the Book, service obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B081-cancel-effective-termination-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B081-cancel-effective-termination-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B081-cancel-effective-termination-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B081-cancel-effective-termination-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B081-cancel-effective-termination-07: exact-replay

Repeat identical identity and digest; no new effect.

### B081-cancel-effective-termination-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B081-cancel-effective-termination-09: interleaving

Race a period fence, a competing release or cancellation; prove exactly one eligible mutation or a stable read.

### B081-cancel-effective-termination-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B081-cancel-effective-termination-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B081-cancel-effective-termination-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, schedule, cancellation alone, external observation or report. Posting operations are limited to their declared journal.
