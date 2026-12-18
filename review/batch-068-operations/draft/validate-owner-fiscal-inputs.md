# Validate owner fiscal inputs

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-068-RECURRING-INVOICES-HANDOFF.md) · [Source trace](../../BATCH-068-SOURCE-TRACE.md).

**Scope and design owners:** [INVOICING-DESIGN.md](../../../rust/crates/domains/invoicing/INVOICING-DESIGN.md) · [invoices.rs.md](../../../rust/crates/domains/invoicing/src/invoices.rs.md) · [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md)

**Typed input / prestate:** FinalDraftRef EffectiveDate IssueDate PolicyFence

**Decision / exact output:** Eligible issue or explicit blocked state

**Qualification and no-effect condition:** A catch-up nominal date is not authority to backdate

**Legacy compatibility:** Preserve nominal and actual dates

## Acceptance cases

### B068-draft-validate-owner-fiscal-inputs-01: control

Run exact fixture at the named schedule, obligation, draft and owner cuts; capture amount and state separately.

### B068-draft-validate-owner-fiscal-inputs-02: scope

Swap Book, customer, template, timezone or slot identity while preserving labels. No wrong draft, private disclosure or implicit send.

### B068-draft-validate-owner-fiscal-inputs-03: proof

Replace required version, durable draft outcome, issue decision or accounting proof with queue ACK, stale UI or legacy generated label. No promotion.

### B068-draft-validate-owner-fiscal-inputs-04: boundary

Use exact included cut vs just before, end-of-month clamp, unsupported recurrence or one-minor-unit change as applicable. No silent price substitution.

### B068-draft-validate-owner-fiscal-inputs-05: replay

Retry same scoped slot and unchanged command and then change digest. Only original eligible draft, issue or outcome survives.

### B068-draft-validate-owner-fiscal-inputs-06: race

Interleave pause, future revision, worker reclaim or issue; verify durable ordering and no repeated or rewritten previously resolved slot.

### B068-draft-validate-owner-fiscal-inputs-07: interruption

Interrupt before and after possible commit. Look up original result; never retry with new scope, price or identifier under uncertainty.

### B068-draft-validate-owner-fiscal-inputs-08: legacy

Compare pinned source routes and response shapes separately; no gateway or scheduler status proves invoice, delivery or Ledger effect.

### B068-draft-validate-owner-fiscal-inputs-09: forbidden-effects

Check no automatic issue, message, A/R, revenue, collection or payment from a scheduled draft or archive restore.
