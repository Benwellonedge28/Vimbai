# Successor exact reconciliation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-090-HUSTLE-PARTIAL-RETURN-HANDOFF.md) · [Source trace](../../BATCH-090-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md)

**Typed input / prestate:** ComparableCut Original1234_575 Credit617 Recovery325

**Decision / exact output:** Net revenue617 COGS250 margin367 cents under independent proof

**Qualification and no-effect condition:** Missing or mismatched receipt invalidates final view

**Legacy compatibility:** Keep legacy POS summaries and report schemas; add evidence-qualified as-of results separately.

## Acceptance cases

### B090-proof-successor-exact-reconciliation-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B090-proof-successor-exact-reconciliation-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B090-proof-successor-exact-reconciliation-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B090-proof-successor-exact-reconciliation-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B090-proof-successor-exact-reconciliation-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B090-proof-successor-exact-reconciliation-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B090-proof-successor-exact-reconciliation-07: exact-replay

Repeat identical identity and digest; no new effect.

### B090-proof-successor-exact-reconciliation-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B090-proof-successor-exact-reconciliation-09: interleaving

Race competing return requests, period closure or application capacity; prove exactly one eligible mutation or a stable read.

### B090-proof-successor-exact-reconciliation-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B090-proof-successor-exact-reconciliation-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B090-proof-successor-exact-reconciliation-12: owner-isolation

Assert no outbound payout or automatic cross-owner effect; authorize each physical and journal mutation independently.
