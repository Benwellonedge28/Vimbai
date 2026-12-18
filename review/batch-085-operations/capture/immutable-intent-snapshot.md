# Immutable intent snapshot

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-085-OFFLINE-HUSTLE-HANDOFF.md) · [Source trace](../../BATCH-085-SOURCE-TRACE.md).

**Scope and design owners:** [FLUTTER-DESIGN.md](../../../apps/flutter/FLUTTER-DESIGN.md) · [HUSTLE-BOOK-DESIGN.md](../../../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md)

**Typed input / prestate:** Book Origin CreatedAt CommandSchema ExactAmount

**Decision / exact output:** Persist frozen origin fields and canonical bytes once

**Qualification and no-effect condition:** Book switch or new UI defaults cannot mutate committed input

**Legacy compatibility:** Reuse exact money and Book context without changing compatibility defaults for other clients.

## Acceptance cases

### B085-capture-immutable-intent-snapshot-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B085-capture-immutable-intent-snapshot-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B085-capture-immutable-intent-snapshot-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B085-capture-immutable-intent-snapshot-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B085-capture-immutable-intent-snapshot-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B085-capture-immutable-intent-snapshot-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B085-capture-immutable-intent-snapshot-07: exact-replay

Repeat identical identity and digest; no new effect.

### B085-capture-immutable-intent-snapshot-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B085-capture-immutable-intent-snapshot-09: interleaving

Race a duplicate tap, Book switch, authz revocation or reconnect; prove exactly one eligible mutation or a stable read.

### B085-capture-immutable-intent-snapshot-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B085-capture-immutable-intent-snapshot-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B085-capture-immutable-intent-snapshot-12: owner-isolation

Assert no stock decrement, funds movement, official receipt or ledger mutation from this pilot.
