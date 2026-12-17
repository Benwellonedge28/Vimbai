# Quantity-cost conservation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-089-HUSTLE-STOCK-COST-HANDOFF.md) · [Source trace](../../BATCH-089-SOURCE-TRACE.md).

**Scope and design owners:** [VALUATION.md](../../../rust/crates/domains/inventory/docs/VALUATION.md) · [COSTING-DESIGN.md](../../../rust/crates/domains/costing/COSTING-DESIGN.md)

**Typed input / prestate:** I1 TotalQty2 AllocationQtySet

**Decision / exact output:** Allocated units sum exactly to I1 issued units

**Qualification and no-effect condition:** Missing or overlapping valuation invalidates qualified amount

**Legacy compatibility:** Keep legacy floating point valuation response and job costing behavior. New exact qualification is separately routed.

## Acceptance cases

### B089-cost-quantity-cost-conservation-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B089-cost-quantity-cost-conservation-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B089-cost-quantity-cost-conservation-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B089-cost-quantity-cost-conservation-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B089-cost-quantity-cost-conservation-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B089-cost-quantity-cost-conservation-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B089-cost-quantity-cost-conservation-07: exact-replay

Repeat identical identity and digest; no new effect.

### B089-cost-quantity-cost-conservation-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B089-cost-quantity-cost-conservation-09: interleaving

Race competing devices, layer eligibility revisions or a scope fence; prove exactly one eligible mutation or a stable read.

### B089-cost-quantity-cost-conservation-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B089-cost-quantity-cost-conservation-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B089-cost-quantity-cost-conservation-12: owner-isolation

Assert no payments, unauthorized stock or repeated financial effects; only declared owner actions may mutate their own records.
