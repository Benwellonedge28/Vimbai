# Legacy tier isolation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-086-HUSTLE-ADMISSION-HANDOFF.md) · [Source trace](../../BATCH-086-SOURCE-TRACE.md).

**Scope and design owners:** [API-SERVER-DESIGN.md](../../../rust/apps/api-server/API-SERVER-DESIGN.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md)

**Typed input / prestate:** ExistingBookTier ProductProfile BookProof

**Decision / exact output:** Check new product profile explicitly while preserving old allowlist

**Qualification and no-effect condition:** No alias into business for Hustle

**Legacy compatibility:** Do not change mounted journal routers, aliases or legacy shared-Book tier semantics.

## Acceptance cases

### B086-admit-legacy-tier-isolation-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B086-admit-legacy-tier-isolation-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B086-admit-legacy-tier-isolation-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B086-admit-legacy-tier-isolation-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B086-admit-legacy-tier-isolation-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B086-admit-legacy-tier-isolation-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B086-admit-legacy-tier-isolation-07: exact-replay

Repeat identical identity and digest; no new effect.

### B086-admit-legacy-tier-isolation-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B086-admit-legacy-tier-isolation-09: interleaving

Race a receipt lookup, membership revocation or duplicate writer; prove exactly one eligible mutation or a stable read.

### B086-admit-legacy-tier-isolation-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B086-admit-legacy-tier-isolation-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B086-admit-legacy-tier-isolation-12: owner-isolation

Assert no stock decrement, funds movement or fiscal receipt. Only an explicitly qualified separate posting may have ledger effects.
