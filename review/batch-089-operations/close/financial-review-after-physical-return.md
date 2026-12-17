# Financial review after physical return

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-089-HUSTLE-STOCK-COST-HANDOFF.md) · [Source trace](../../BATCH-089-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** ReturnReceipt OriginalI1 OriginalLedgerReceipts

**Decision / exact output:** Retain physical effect and request separate authorized journal review

**Qualification and no-effect condition:** No automatic refund, restatement or journal reversal

**Legacy compatibility:** Ledger Core retains integrity authority. Posting decisions cannot transitively issue inventory again.

## Acceptance cases

### B089-close-financial-review-after-physical-return-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B089-close-financial-review-after-physical-return-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B089-close-financial-review-after-physical-return-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B089-close-financial-review-after-physical-return-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B089-close-financial-review-after-physical-return-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B089-close-financial-review-after-physical-return-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B089-close-financial-review-after-physical-return-07: exact-replay

Repeat identical identity and digest; no new effect.

### B089-close-financial-review-after-physical-return-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B089-close-financial-review-after-physical-return-09: interleaving

Race competing devices, layer eligibility revisions or a scope fence; prove exactly one eligible mutation or a stable read.

### B089-close-financial-review-after-physical-return-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B089-close-financial-review-after-physical-return-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B089-close-financial-review-after-physical-return-12: owner-isolation

Assert no payments, unauthorized stock or repeated financial effects; only declared owner actions may mutate their own records.
