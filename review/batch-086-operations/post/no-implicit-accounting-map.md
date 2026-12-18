# No implicit accounting map

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-086-HUSTLE-ADMISSION-HANDOFF.md) · [Source trace](../../BATCH-086-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** TenderEvidence ApprovedAccountMap PolicyRev

**Decision / exact output:** Select accounts and financial classification only under Accounting authority

**Qualification and no-effect condition:** Missing chart or eligible tender leaves draft inert

**Legacy compatibility:** Keep existing Ledger Core authority and current ledger paths. Build only a separately approved posting command.

## Acceptance cases

### B086-post-no-implicit-accounting-map-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B086-post-no-implicit-accounting-map-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B086-post-no-implicit-accounting-map-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B086-post-no-implicit-accounting-map-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B086-post-no-implicit-accounting-map-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B086-post-no-implicit-accounting-map-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B086-post-no-implicit-accounting-map-07: exact-replay

Repeat identical identity and digest; no new effect.

### B086-post-no-implicit-accounting-map-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B086-post-no-implicit-accounting-map-09: interleaving

Race a receipt lookup, membership revocation or duplicate writer; prove exactly one eligible mutation or a stable read.

### B086-post-no-implicit-accounting-map-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B086-post-no-implicit-accounting-map-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B086-post-no-implicit-accounting-map-12: owner-isolation

Assert no stock decrement, funds movement or fiscal receipt. Only an explicitly qualified separate posting may have ledger effects.
