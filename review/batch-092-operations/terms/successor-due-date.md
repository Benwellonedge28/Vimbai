# Successor due date

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-092-HUSTLE-TRADE-CREDIT-HANDOFF.md) · [Source trace](../../BATCH-092-SOURCE-TRACE.md).

**Scope and design owners:** [HUSTLE-BOOK-DESIGN.md](../../../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md) · [INVOICING-DESIGN.md](../../../rust/crates/domains/invoicing/INVOICING-DESIGN.md)

**Typed input / prestate:** PriorTerms NewDueDate BothApprovals EffectiveCut

**Decision / exact output:** Append explicit prospectively scoped amendment

**Qualification and no-effect condition:** No retrospective surprise fees or old record overwrite

**Legacy compatibility:** Retain existing invoice and sync behavior. Neither intake nor a legacy invoice status establishes agreed and posted trade credit.

## Acceptance cases

### B092-terms-successor-due-date-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B092-terms-successor-due-date-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B092-terms-successor-due-date-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B092-terms-successor-due-date-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B092-terms-successor-due-date-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B092-terms-successor-due-date-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B092-terms-successor-due-date-07: exact-replay

Repeat identical identity and digest; no new effect.

### B092-terms-successor-due-date-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B092-terms-successor-due-date-09: interleaving

Race competing payment application, independent correction or period closure; prove exactly one eligible mutation or a stable read.

### B092-terms-successor-due-date-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B092-terms-successor-due-date-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B092-terms-successor-due-date-12: owner-isolation

Assert zero outbound collection or transfer; only separately qualified journals can change posted balances.
