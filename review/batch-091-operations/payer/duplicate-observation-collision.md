# Duplicate observation collision

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-091-HUSTLE-MIXED-EXPENSE-HANDOFF.md) · [Source trace](../../BATCH-091-SOURCE-TRACE.md).

**Scope and design owners:** [EQUITY-DESIGN.md](../../../rust/crates/domains/equity/EQUITY-DESIGN.md) · [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md)

**Typed input / prestate:** BankSourceRef MovementIdentity Digest

**Decision / exact output:** Retain verified observation once and independent source linkage

**Qualification and no-effect condition:** Changed payload quarantines; no silent second purchase

**Legacy compatibility:** Existing feed and Cashbook representations do not infer approved owner draw or contribution.

## Acceptance cases

### B091-payer-duplicate-observation-collision-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B091-payer-duplicate-observation-collision-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B091-payer-duplicate-observation-collision-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B091-payer-duplicate-observation-collision-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B091-payer-duplicate-observation-collision-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B091-payer-duplicate-observation-collision-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B091-payer-duplicate-observation-collision-07: exact-replay

Repeat identical identity and digest; no new effect.

### B091-payer-duplicate-observation-collision-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B091-payer-duplicate-observation-collision-09: interleaving

Race competing payer matches, cash recognition or period fencing; prove exactly one eligible mutation or a stable read.

### B091-payer-duplicate-observation-collision-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B091-payer-duplicate-observation-collision-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B091-payer-duplicate-observation-collision-12: owner-isolation

Assert no external transfer or automatic cross-Book write; only qualified journal commands affect Book balances.
