# Fulfilment proof gate

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-089-HUSTLE-STOCK-COST-HANDOFF.md) · [Source trace](../../BATCH-089-SOURCE-TRACE.md).

**Scope and design owners:** [HUSTLE-BOOK-DESIGN.md](../../../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md) · [CATALOGUE-DESIGN.md](../../../rust/crates/domains/catalogue/CATALOGUE-DESIGN.md)

**Typed input / prestate:** DraftReceipt WorkEvidence CurrentGrant Quantity2

**Decision / exact output:** Create eligible issue intent only after independent authorization

**Qualification and no-effect condition:** Admission or reservation alone cannot issue

**Legacy compatibility:** Preserve till observations and old sync contracts. Stock-enabled fulfilment is explicitly not the initial offline draft pilot.

## Acceptance cases

### B089-intent-fulfilment-proof-gate-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B089-intent-fulfilment-proof-gate-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B089-intent-fulfilment-proof-gate-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B089-intent-fulfilment-proof-gate-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B089-intent-fulfilment-proof-gate-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B089-intent-fulfilment-proof-gate-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B089-intent-fulfilment-proof-gate-07: exact-replay

Repeat identical identity and digest; no new effect.

### B089-intent-fulfilment-proof-gate-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B089-intent-fulfilment-proof-gate-09: interleaving

Race competing devices, layer eligibility revisions or a scope fence; prove exactly one eligible mutation or a stable read.

### B089-intent-fulfilment-proof-gate-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B089-intent-fulfilment-proof-gate-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B089-intent-fulfilment-proof-gate-12: owner-isolation

Assert no payments, unauthorized stock or repeated financial effects; only declared owner actions may mutate their own records.
