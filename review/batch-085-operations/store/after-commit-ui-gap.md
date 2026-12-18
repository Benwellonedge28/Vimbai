# After-commit UI gap

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-085-OFFLINE-HUSTLE-HANDOFF.md) · [Source trace](../../BATCH-085-SOURCE-TRACE.md).

**Scope and design owners:** [ANDROID-DESIGN.md](../../../apps/flutter/android/ANDROID-DESIGN.md) · [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md)

**Typed input / prestate:** DurableRecord PendingOutbox ProcessKill

**Decision / exact output:** Cold open resolves original id and exact 1234

**Qualification and no-effect condition:** Never manufacture replacement or report unsaved once receipt proven

**Legacy compatibility:** Preserve existing Book creation and legacy shared SQLite reader. Neither is new protected custody evidence.

## Acceptance cases

### B085-store-after-commit-ui-gap-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B085-store-after-commit-ui-gap-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B085-store-after-commit-ui-gap-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B085-store-after-commit-ui-gap-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B085-store-after-commit-ui-gap-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B085-store-after-commit-ui-gap-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B085-store-after-commit-ui-gap-07: exact-replay

Repeat identical identity and digest; no new effect.

### B085-store-after-commit-ui-gap-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B085-store-after-commit-ui-gap-09: interleaving

Race a duplicate tap, Book switch, authz revocation or reconnect; prove exactly one eligible mutation or a stable read.

### B085-store-after-commit-ui-gap-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B085-store-after-commit-ui-gap-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B085-store-after-commit-ui-gap-12: owner-isolation

Assert no stock decrement, funds movement, official receipt or ledger mutation from this pilot.
