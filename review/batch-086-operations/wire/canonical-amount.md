# Canonical amount

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-086-HUSTLE-ADMISSION-HANDOFF.md) · [Source trace](../../BATCH-086-SOURCE-TRACE.md).

**Scope and design owners:** [FLUTTER-DESIGN.md](../../../apps/flutter/FLUTTER-DESIGN.md) · [HUSTLE-BOOK-DESIGN.md](../../../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md)

**Typed input / prestate:** USD Scale2 MinorUnits1234

**Decision / exact output:** Exactly USD12.34 as integer string; retain all digits

**Qualification and no-effect condition:** No float signs leading zero exponent or whitespace

**Legacy compatibility:** Preserve Flutter exact money and existing wire/API representations. New bytes negotiate as an explicit draft protocol.

## Acceptance cases

### B086-wire-canonical-amount-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B086-wire-canonical-amount-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B086-wire-canonical-amount-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B086-wire-canonical-amount-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B086-wire-canonical-amount-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B086-wire-canonical-amount-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B086-wire-canonical-amount-07: exact-replay

Repeat identical identity and digest; no new effect.

### B086-wire-canonical-amount-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B086-wire-canonical-amount-09: interleaving

Race a receipt lookup, membership revocation or duplicate writer; prove exactly one eligible mutation or a stable read.

### B086-wire-canonical-amount-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B086-wire-canonical-amount-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B086-wire-canonical-amount-12: owner-isolation

Assert no stock decrement, funds movement or fiscal receipt. Only an explicitly qualified separate posting may have ledger effects.
