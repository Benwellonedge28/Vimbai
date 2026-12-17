# Error hygiene

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-086-HUSTLE-ADMISSION-HANDOFF.md) · [Source trace](../../BATCH-086-SOURCE-TRACE.md).

**Scope and design owners:** [API-SERVER-DESIGN.md](../../../rust/apps/api-server/API-SERVER-DESIGN.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md)

**Typed input / prestate:** ScopedFailureClass OperationContext ProtectedMetadata

**Decision / exact output:** Return stable reason class and no other operation's body

**Qualification and no-effect condition:** Do not echo canonical payload in logs or errors

**Legacy compatibility:** Do not change mounted journal routers, aliases or legacy shared-Book tier semantics.

## Acceptance cases

### B086-admit-error-hygiene-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B086-admit-error-hygiene-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B086-admit-error-hygiene-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B086-admit-error-hygiene-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B086-admit-error-hygiene-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B086-admit-error-hygiene-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B086-admit-error-hygiene-07: exact-replay

Repeat identical identity and digest; no new effect.

### B086-admit-error-hygiene-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B086-admit-error-hygiene-09: interleaving

Race a receipt lookup, membership revocation or duplicate writer; prove exactly one eligible mutation or a stable read.

### B086-admit-error-hygiene-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B086-admit-error-hygiene-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B086-admit-error-hygiene-12: owner-isolation

Assert no stock decrement, funds movement or fiscal receipt. Only an explicitly qualified separate posting may have ledger effects.
