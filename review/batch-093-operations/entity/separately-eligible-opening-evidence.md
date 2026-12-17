# Separately eligible opening evidence

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-093-HUSTLE-OPTIONAL-GROWTH-HANDOFF.md) · [Source trace](../../BATCH-093-SOURCE-TRACE.md).

**Scope and design owners:** [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md)

**Typed input / prestate:** TargetBook ProposedOpeningRef OwnerApproval LedgerReceipt

**Decision / exact output:** Allow only a separate approved process to qualify future openings

**Qualification and no-effect condition:** Export data and equal numbers do not post

**Legacy compatibility:** Existing organization move/association does not certify legal entity continuity or accounting transfer.

## Acceptance cases

### B093-entity-separately-eligible-opening-evidence-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B093-entity-separately-eligible-opening-evidence-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B093-entity-separately-eligible-opening-evidence-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B093-entity-separately-eligible-opening-evidence-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B093-entity-separately-eligible-opening-evidence-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B093-entity-separately-eligible-opening-evidence-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B093-entity-separately-eligible-opening-evidence-07: exact-replay

Repeat identical identity and digest; no new effect.

### B093-entity-separately-eligible-opening-evidence-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B093-entity-separately-eligible-opening-evidence-09: interleaving

Race competing profile changes, role revocation or an unresolved pre-cut transaction; prove exactly one eligible mutation or a stable read.

### B093-entity-separately-eligible-opening-evidence-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B093-entity-separately-eligible-opening-evidence-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B093-entity-separately-eligible-opening-evidence-12: owner-isolation

Assert no filings, communications, transfers, financial entries or automatic cross-Book adoption.
