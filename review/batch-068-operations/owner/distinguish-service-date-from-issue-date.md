# Distinguish service date from issue date

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-068-RECURRING-INVOICES-HANDOFF.md) · [Source trace](../../BATCH-068-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [RECEIVABLES-DESIGN.md](../../../rust/crates/domains/receivables/RECEIVABLES-DESIGN.md) · [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md)

**Typed input / prestate:** SlotDueAt, ServicePeriod, IssueDate, CalendarRev

**Decision / exact output:** Separate effective service and issue fields

**Qualification and no-effect condition:** Catch-up cannot backdate the invoice to its missed slot

**Legacy compatibility:** Historic date values preserved

## Acceptance cases

### B068-owner-distinguish-service-date-from-issue-date-01: control

Run exact fixture at the named schedule, obligation, draft and owner cuts; capture amount and state separately.

### B068-owner-distinguish-service-date-from-issue-date-02: scope

Swap Book, customer, template, timezone or slot identity while preserving labels. No wrong draft, private disclosure or implicit send.

### B068-owner-distinguish-service-date-from-issue-date-03: proof

Replace required version, durable draft outcome, issue decision or accounting proof with queue ACK, stale UI or legacy generated label. No promotion.

### B068-owner-distinguish-service-date-from-issue-date-04: boundary

Use exact included cut vs just before, end-of-month clamp, unsupported recurrence or one-minor-unit change as applicable. No silent price substitution.

### B068-owner-distinguish-service-date-from-issue-date-05: replay

Retry same scoped slot and unchanged command and then change digest. Only original eligible draft, issue or outcome survives.

### B068-owner-distinguish-service-date-from-issue-date-06: race

Interleave pause, future revision, worker reclaim or issue; verify durable ordering and no repeated or rewritten previously resolved slot.

### B068-owner-distinguish-service-date-from-issue-date-07: interruption

Interrupt before and after possible commit. Look up original result; never retry with new scope, price or identifier under uncertainty.

### B068-owner-distinguish-service-date-from-issue-date-08: legacy

Compare pinned source routes and response shapes separately; no gateway or scheduler status proves invoice, delivery or Ledger effect.

### B068-owner-distinguish-service-date-from-issue-date-09: forbidden-effects

Check no automatic issue, message, A/R, revenue, collection or payment from a scheduled draft or archive restore.
