# Legacy invoice paid status

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-092-HUSTLE-TRADE-CREDIT-HANDOFF.md) · [Source trace](../../BATCH-092-SOURCE-TRACE.md).

**Scope and design owners:** [RECEIVABLES-DESIGN.md](../../../rust/crates/domains/receivables/RECEIVABLES-DESIGN.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md)

**Typed input / prestate:** RecordedPaymentStatus OptionalJournalReceipt

**Decision / exact output:** Keep old response shape and show new posting only with owner evidence

**Qualification and no-effect condition:** Old marked-paid value cannot qualify new liability view

**Legacy compatibility:** Keep legacy receivables replay and Ledger routes; the new protected view requires authoritative durable receipts.

## Acceptance cases

### B092-post-legacy-invoice-paid-status-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B092-post-legacy-invoice-paid-status-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B092-post-legacy-invoice-paid-status-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B092-post-legacy-invoice-paid-status-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B092-post-legacy-invoice-paid-status-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B092-post-legacy-invoice-paid-status-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B092-post-legacy-invoice-paid-status-07: exact-replay

Repeat identical identity and digest; no new effect.

### B092-post-legacy-invoice-paid-status-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B092-post-legacy-invoice-paid-status-09: interleaving

Race competing payment application, independent correction or period closure; prove exactly one eligible mutation or a stable read.

### B092-post-legacy-invoice-paid-status-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B092-post-legacy-invoice-paid-status-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B092-post-legacy-invoice-paid-status-12: owner-isolation

Assert zero outbound collection or transfer; only separately qualified journals can change posted balances.
