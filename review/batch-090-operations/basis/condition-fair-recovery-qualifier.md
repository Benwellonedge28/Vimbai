# Condition fair recovery qualifier

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-090-HUSTLE-PARTIAL-RETURN-HANDOFF.md) · [Source trace](../../BATCH-090-SOURCE-TRACE.md).

**Scope and design owners:** [CATALOGUE-DESIGN.md](../../../rust/crates/domains/catalogue/CATALOGUE-DESIGN.md) · [COSTING-DESIGN.md](../../../rust/crates/domains/costing/COSTING-DESIGN.md)

**Typed input / prestate:** QualifiedDisposition L2Cost EvidenceAccountingPolicy

**Decision / exact output:** Authorize full recovery325 only for this independently qualified fixture

**Qualification and no-effect condition:** Quarantine or impairment evidence holds or uses separately approved policy

**Legacy compatibility:** Existing POS and valuation outputs remain unchanged; qualified original consideration and exact recovery are separate outcomes.

## Acceptance cases

### B090-basis-condition-fair-recovery-qualifier-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B090-basis-condition-fair-recovery-qualifier-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B090-basis-condition-fair-recovery-qualifier-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B090-basis-condition-fair-recovery-qualifier-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B090-basis-condition-fair-recovery-qualifier-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B090-basis-condition-fair-recovery-qualifier-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B090-basis-condition-fair-recovery-qualifier-07: exact-replay

Repeat identical identity and digest; no new effect.

### B090-basis-condition-fair-recovery-qualifier-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B090-basis-condition-fair-recovery-qualifier-09: interleaving

Race competing return requests, period closure or application capacity; prove exactly one eligible mutation or a stable read.

### B090-basis-condition-fair-recovery-qualifier-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B090-basis-condition-fair-recovery-qualifier-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B090-basis-condition-fair-recovery-qualifier-12: owner-isolation

Assert no outbound payout or automatic cross-owner effect; authorize each physical and journal mutation independently.
