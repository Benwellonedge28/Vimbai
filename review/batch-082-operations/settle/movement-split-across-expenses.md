# Movement split across expenses

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-082-HOUSEHOLD-SHARED-COSTS-HANDOFF.md) · [Source trace](../../BATCH-082-SOURCE-TRACE.md).

**Scope and design owners:** [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md)

**Typed input / prestate:** MovementId ExplicitAllocationSet Consent Evidence

**Decision / exact output:** Reserve total once and preserve links to each authorized item

**Qualification and no-effect condition:** Implicit amount distribution prohibited

**Legacy compatibility:** Do not change legacy employee claims or scoped savings group payouts; this opted-in register has no journal or transfer.

## Acceptance cases

### B082-settle-movement-split-across-expenses-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B082-settle-movement-split-across-expenses-02: scope

Change the Book, member, obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B082-settle-movement-split-across-expenses-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B082-settle-movement-split-across-expenses-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B082-settle-movement-split-across-expenses-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B082-settle-movement-split-across-expenses-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B082-settle-movement-split-across-expenses-07: exact-replay

Repeat identical identity and digest; no new effect.

### B082-settle-movement-split-across-expenses-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B082-settle-movement-split-across-expenses-09: interleaving

Race a consent revision, membership change or competing application; prove exactly one eligible mutation or a stable read.

### B082-settle-movement-split-across-expenses-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B082-settle-movement-split-across-expenses-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B082-settle-movement-split-across-expenses-12: owner-isolation

Assert no outbound transfer, general-ledger effect, or change to either Household or personal cash.
