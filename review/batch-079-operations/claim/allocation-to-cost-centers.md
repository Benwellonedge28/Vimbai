# Allocation to cost centers

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-079-REIMBURSEMENT-HANDOFF.md) · [Source trace](../../BATCH-079-SOURCE-TRACE.md).

**Scope and design owners:** [PAYABLES-DESIGN.md](../../../rust/crates/domains/payables/PAYABLES-DESIGN.md) · [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md)

**Typed input / prestate:** LineMoney ApprovedSplit CostCenterIDs

**Decision / exact output:** Allocated reporting dimensions must sum to accepted money

**Qualification and no-effect condition:** Unresolved code cannot silently use a generic center

**Legacy compatibility:** Retain existing pending flow and whole-claim approval or rejection API. Partial adjudication is opt-in and must not overwrite claim history.

## Acceptance cases

### B079-claim-allocation-to-cost-centers-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B079-claim-allocation-to-cost-centers-02: scope

Change the Book, employee or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B079-claim-allocation-to-cost-centers-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B079-claim-allocation-to-cost-centers-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B079-claim-allocation-to-cost-centers-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B079-claim-allocation-to-cost-centers-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B079-claim-allocation-to-cost-centers-07: exact-replay

Repeat identical identity and digest; no new effect.

### B079-claim-allocation-to-cost-centers-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B079-claim-allocation-to-cost-centers-09: interleaving

Race a claim revision, posting or allocation; prove exactly one eligible mutation or a stable read.

### B079-claim-allocation-to-cost-centers-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B079-claim-allocation-to-cost-centers-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B079-claim-allocation-to-cost-centers-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, approval, observation or report. Posting operations are limited to their declared journal.
