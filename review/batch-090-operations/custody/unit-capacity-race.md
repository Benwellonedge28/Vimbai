# Unit capacity race

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-090-HUSTLE-PARTIAL-RETURN-HANDOFF.md) · [Source trace](../../BATCH-090-SOURCE-TRACE.md).

**Scope and design owners:** [INVENTORY-DESIGN.md](../../../rust/crates/domains/inventory/INVENTORY-DESIGN.md) · [HUSTLE-BOOK-DESIGN.md](../../../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md)

**Typed input / prestate:** OriginalAllocation PriorReturnRefs CompetingRequests

**Decision / exact output:** Permit at most one return of the identifiable unit

**Qualification and no-effect condition:** No cumulative quantity exceeding original issue

**Legacy compatibility:** Keep POS return labels and Assets legacy calculation separate from authoritative Inventory custody and disposition.

## Acceptance cases

### B090-custody-unit-capacity-race-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B090-custody-unit-capacity-race-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B090-custody-unit-capacity-race-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B090-custody-unit-capacity-race-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B090-custody-unit-capacity-race-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B090-custody-unit-capacity-race-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B090-custody-unit-capacity-race-07: exact-replay

Repeat identical identity and digest; no new effect.

### B090-custody-unit-capacity-race-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B090-custody-unit-capacity-race-09: interleaving

Race competing return requests, period closure or application capacity; prove exactly one eligible mutation or a stable read.

### B090-custody-unit-capacity-race-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B090-custody-unit-capacity-race-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B090-custody-unit-capacity-race-12: owner-isolation

Assert no outbound payout or automatic cross-owner effect; authorize each physical and journal mutation independently.
