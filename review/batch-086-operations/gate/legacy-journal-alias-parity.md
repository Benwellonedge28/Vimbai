# Legacy journal alias parity

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-086-HUSTLE-ADMISSION-HANDOFF.md) · [Source trace](../../BATCH-086-SOURCE-TRACE.md).

**Scope and design owners:** [WORKFLOWS-DESIGN.md](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md) · [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md)

**Typed input / prestate:** MountedRouteSet VerifiableScope ExistingFixtures

**Decision / exact output:** Keep journal submissions outbox receipts and confirmations with their existing aliases

**Qualification and no-effect condition:** Pilot cannot invoke them or alter responses

**Legacy compatibility:** Legacy routes remain available as configured; CI status is not runtime proof for the new candidate.

## Acceptance cases

### B086-gate-legacy-journal-alias-parity-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B086-gate-legacy-journal-alias-parity-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B086-gate-legacy-journal-alias-parity-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B086-gate-legacy-journal-alias-parity-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B086-gate-legacy-journal-alias-parity-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B086-gate-legacy-journal-alias-parity-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B086-gate-legacy-journal-alias-parity-07: exact-replay

Repeat identical identity and digest; no new effect.

### B086-gate-legacy-journal-alias-parity-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B086-gate-legacy-journal-alias-parity-09: interleaving

Race a receipt lookup, membership revocation or duplicate writer; prove exactly one eligible mutation or a stable read.

### B086-gate-legacy-journal-alias-parity-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B086-gate-legacy-journal-alias-parity-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B086-gate-legacy-journal-alias-parity-12: owner-isolation

Assert no stock decrement, funds movement or fiscal receipt. Only an explicitly qualified separate posting may have ledger effects.
