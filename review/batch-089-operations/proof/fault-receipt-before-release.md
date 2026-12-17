# Fault receipt before release

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-089-HUSTLE-STOCK-COST-HANDOFF.md) · [Source trace](../../BATCH-089-SOURCE-TRACE.md).

**Scope and design owners:** [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md) · [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md)

**Typed input / prestate:** CandidatePin SyntheticI1 StateOutcomeEvidence

**Decision / exact output:** Record actual eligibility, conflict and replay outcomes as separate mandatory tests

**Qualification and no-effect condition:** NotRun cannot be qualified using docs or old test

**Legacy compatibility:** Preserve archived movements, original identifiers and legacy statuses; do not treat a zero POS discrepancy response as inventory completeness.

## Acceptance cases

### B089-proof-fault-receipt-before-release-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B089-proof-fault-receipt-before-release-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B089-proof-fault-receipt-before-release-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B089-proof-fault-receipt-before-release-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B089-proof-fault-receipt-before-release-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B089-proof-fault-receipt-before-release-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B089-proof-fault-receipt-before-release-07: exact-replay

Repeat identical identity and digest; no new effect.

### B089-proof-fault-receipt-before-release-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B089-proof-fault-receipt-before-release-09: interleaving

Race competing devices, layer eligibility revisions or a scope fence; prove exactly one eligible mutation or a stable read.

### B089-proof-fault-receipt-before-release-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B089-proof-fault-receipt-before-release-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B089-proof-fault-receipt-before-release-12: owner-isolation

Assert no payments, unauthorized stock or repeated financial effects; only declared owner actions may mutate their own records.
