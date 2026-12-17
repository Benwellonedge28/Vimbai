# Concurrent duplicate writer

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-086-HUSTLE-ADMISSION-HANDOFF.md) · [Source trace](../../BATCH-086-SOURCE-TRACE.md).

**Scope and design owners:** [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) · [DATABASE-DESIGN.md](../../../rust/crates/adapters/database/DATABASE-DESIGN.md)

**Typed input / prestate:** OriginKey TwoAttempts Fence

**Decision / exact output:** At most one durable record for same exact draft

**Qualification and no-effect condition:** No duplicate under separate requests

**Legacy compatibility:** Preserve offline journal delivery evidence. Its posting-oriented receipt is never substituted for an inert admission receipt.

## Acceptance cases

### B086-store-concurrent-duplicate-writer-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B086-store-concurrent-duplicate-writer-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B086-store-concurrent-duplicate-writer-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B086-store-concurrent-duplicate-writer-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B086-store-concurrent-duplicate-writer-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B086-store-concurrent-duplicate-writer-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B086-store-concurrent-duplicate-writer-07: exact-replay

Repeat identical identity and digest; no new effect.

### B086-store-concurrent-duplicate-writer-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B086-store-concurrent-duplicate-writer-09: interleaving

Race a receipt lookup, membership revocation or duplicate writer; prove exactly one eligible mutation or a stable read.

### B086-store-concurrent-duplicate-writer-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B086-store-concurrent-duplicate-writer-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B086-store-concurrent-duplicate-writer-12: owner-isolation

Assert no stock decrement, funds movement or fiscal receipt. Only an explicitly qualified separate posting may have ledger effects.
