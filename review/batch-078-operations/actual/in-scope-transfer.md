# In-scope transfer

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-078-CASH-FORECAST-HANDOFF.md) · [Source trace](../../BATCH-078-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md)

**Typed input / prestate:** TransferId SameCurrencyLegPair AccountSet

**Decision / exact output:** Keep both audit links but net zero when owner proves in-scope pair

**Qualification and no-effect condition:** Do not infer missing counterpart or drop external leg

**Legacy compatibility:** Keep existing cashbook and bank-feed interfaces; require independent committed ledger evidence for this separate cut.

## Acceptance cases

### B078-actual-in-scope-transfer-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B078-actual-in-scope-transfer-02: scope

Change Book or account perimeter alone; do not read, reuse, or publish the original result for the new scope.

### B078-actual-in-scope-transfer-03: currency

Perturb currency or required valuation identity without changing the amount; ensure unrelated numbers cannot qualify.

### B078-actual-in-scope-transfer-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B078-actual-in-scope-transfer-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B078-actual-in-scope-transfer-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B078-actual-in-scope-transfer-07: exact-replay

Repeat identical identity and digest; no new effect.

### B078-actual-in-scope-transfer-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B078-actual-in-scope-transfer-09: interleaving

Race a successor revision or cut advancement; ensure snapshots do not mix versions.

### B078-actual-in-scope-transfer-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B078-actual-in-scope-transfer-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B078-actual-in-scope-transfer-12: owner-isolation

Assert no payment, settlement, cash posting or accounting mutation from this design operation.
