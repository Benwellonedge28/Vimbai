# Family savings scope

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-082-HOUSEHOLD-SHARED-COSTS-HANDOFF.md) · [Source trace](../../BATCH-082-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md)

**Typed input / prestate:** LegacyGroup ContributionPool ExistingContract

**Decision / exact output:** Retain original contribution semantics independent of Household cost

**Qualification and no-effect condition:** No invented link to member reimbursement

**Legacy compatibility:** Do not treat an existing report response as proof of durable application or a complete authorized as-of cut.

## Acceptance cases

### B082-report-family-savings-scope-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B082-report-family-savings-scope-02: scope

Change the Book, member, obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B082-report-family-savings-scope-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B082-report-family-savings-scope-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B082-report-family-savings-scope-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B082-report-family-savings-scope-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B082-report-family-savings-scope-07: exact-replay

Repeat identical identity and digest; no new effect.

### B082-report-family-savings-scope-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B082-report-family-savings-scope-09: interleaving

Race a consent revision, membership change or competing application; prove exactly one eligible mutation or a stable read.

### B082-report-family-savings-scope-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B082-report-family-savings-scope-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B082-report-family-savings-scope-12: owner-isolation

Assert no outbound transfer, general-ledger effect, or change to either Household or personal cash.
