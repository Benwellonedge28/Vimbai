# Open amount at first cut

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-092-HUSTLE-TRADE-CREDIT-HANDOFF.md) · [Source trace](../../BATCH-092-SOURCE-TRACE.md).

**Scope and design owners:** [RECEIVABLES-DESIGN.md](../../../rust/crates/domains/receivables/RECEIVABLES-DESIGN.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md)

**Typed input / prestate:** A1 Receivable4000 NoApplication CompleteCut

**Decision / exact output:** Posted AR40, cash unchanged

**Qualification and no-effect condition:** Do not display zero from missing projection

**Legacy compatibility:** Keep legacy receivables replay and Ledger routes; the new protected view requires authoritative durable receipts.

## Acceptance cases

### B092-post-open-amount-at-first-cut-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B092-post-open-amount-at-first-cut-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B092-post-open-amount-at-first-cut-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B092-post-open-amount-at-first-cut-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B092-post-open-amount-at-first-cut-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B092-post-open-amount-at-first-cut-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B092-post-open-amount-at-first-cut-07: exact-replay

Repeat identical identity and digest; no new effect.

### B092-post-open-amount-at-first-cut-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B092-post-open-amount-at-first-cut-09: interleaving

Race competing payment application, independent correction or period closure; prove exactly one eligible mutation or a stable read.

### B092-post-open-amount-at-first-cut-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B092-post-open-amount-at-first-cut-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B092-post-open-amount-at-first-cut-12: owner-isolation

Assert zero outbound collection or transfer; only separately qualified journals can change posted balances.
