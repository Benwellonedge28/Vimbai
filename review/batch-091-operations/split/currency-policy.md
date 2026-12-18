# Currency policy

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-091-HUSTLE-MIXED-EXPENSE-HANDOFF.md) · [Source trace](../../BATCH-091-SOURCE-TRACE.md).

**Scope and design owners:** [HUSTLE-BOOK-DESIGN.md](../../../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md) · [TAXATION-DESIGN.md](../../../rust/crates/domains/taxation/TAXATION-DESIGN.md)

**Typed input / prestate:** NativeMoney LedgerProfile USDScale2

**Decision / exact output:** First profile same currency and exact scale; preserve raw explicit units

**Qualification and no-effect condition:** Do not use implicit exchange rate

**Legacy compatibility:** Preserve legacy document and expense semantics. Mixed-use qualification is opt-in and draft capture does not post.

## Acceptance cases

### B091-split-currency-policy-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B091-split-currency-policy-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B091-split-currency-policy-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B091-split-currency-policy-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B091-split-currency-policy-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B091-split-currency-policy-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B091-split-currency-policy-07: exact-replay

Repeat identical identity and digest; no new effect.

### B091-split-currency-policy-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B091-split-currency-policy-09: interleaving

Race competing payer matches, cash recognition or period fencing; prove exactly one eligible mutation or a stable read.

### B091-split-currency-policy-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B091-split-currency-policy-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B091-split-currency-policy-12: owner-isolation

Assert no external transfer or automatic cross-Book write; only qualified journal commands affect Book balances.
