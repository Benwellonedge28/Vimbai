# Opaque identifier validation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-086-HUSTLE-ADMISSION-HANDOFF.md) · [Source trace](../../BATCH-086-SOURCE-TRACE.md).

**Scope and design owners:** [FLUTTER-DESIGN.md](../../../apps/flutter/FLUTTER-DESIGN.md) · [HUSTLE-BOOK-DESIGN.md](../../../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md)

**Typed input / prestate:** Tenant Book Device Generation Operation

**Decision / exact output:** Use authority-issued case-sensitive canonical IDs

**Qualification and no-effect condition:** No case-fold, alias guessing or borrowed namespace

**Legacy compatibility:** Preserve Flutter exact money and existing wire/API representations. New bytes negotiate as an explicit draft protocol.

## Acceptance cases

### B086-wire-opaque-identifier-validation-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B086-wire-opaque-identifier-validation-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B086-wire-opaque-identifier-validation-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B086-wire-opaque-identifier-validation-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B086-wire-opaque-identifier-validation-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B086-wire-opaque-identifier-validation-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B086-wire-opaque-identifier-validation-07: exact-replay

Repeat identical identity and digest; no new effect.

### B086-wire-opaque-identifier-validation-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B086-wire-opaque-identifier-validation-09: interleaving

Race a receipt lookup, membership revocation or duplicate writer; prove exactly one eligible mutation or a stable read.

### B086-wire-opaque-identifier-validation-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B086-wire-opaque-identifier-validation-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B086-wire-opaque-identifier-validation-12: owner-isolation

Assert no stock decrement, funds movement or fiscal receipt. Only an explicitly qualified separate posting may have ledger effects.
