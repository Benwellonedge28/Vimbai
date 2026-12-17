# Atomic reservation consume

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-089-HUSTLE-STOCK-COST-HANDOFF.md) · [Source trace](../../BATCH-089-SOURCE-TRACE.md).

**Scope and design owners:** [INVENTORY-DESIGN.md](../../../rust/crates/domains/inventory/INVENTORY-DESIGN.md) · [DATABASE-DESIGN.md](../../../rust/crates/adapters/database/DATABASE-DESIGN.md)

**Typed input / prestate:** HoldScope IssueQty Preversions InventoryReceipt

**Decision / exact output:** Consume matching hold and on-hand together

**Qualification and no-effect condition:** Expired or wrong-location hold blocks this command

**Legacy compatibility:** Preserve Assets pure legacy valuation and POS inventory responses. Neither is certified as a transactional stock writer.

## Acceptance cases

### B089-issue-atomic-reservation-consume-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B089-issue-atomic-reservation-consume-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B089-issue-atomic-reservation-consume-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B089-issue-atomic-reservation-consume-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B089-issue-atomic-reservation-consume-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B089-issue-atomic-reservation-consume-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B089-issue-atomic-reservation-consume-07: exact-replay

Repeat identical identity and digest; no new effect.

### B089-issue-atomic-reservation-consume-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B089-issue-atomic-reservation-consume-09: interleaving

Race competing devices, layer eligibility revisions or a scope fence; prove exactly one eligible mutation or a stable read.

### B089-issue-atomic-reservation-consume-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B089-issue-atomic-reservation-consume-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B089-issue-atomic-reservation-consume-12: owner-isolation

Assert no payments, unauthorized stock or repeated financial effects; only declared owner actions may mutate their own records.
