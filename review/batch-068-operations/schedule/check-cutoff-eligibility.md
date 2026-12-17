# Check cutoff eligibility

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-068-RECURRING-INVOICES-HANDOFF.md) · [Source trace](../../BATCH-068-SOURCE-TRACE.md).

**Scope and design owners:** [SCHEDULING.md](../../../rust/crates/domains/automation/docs/SCHEDULING.md) · [AUTOMATION-DESIGN.md](../../../rust/crates/domains/automation/AUTOMATION-DESIGN.md) · [IDEMPOTENCY.md](../../../rust/crates/domains/automation/docs/IDEMPOTENCY.md)

**Typed input / prestate:** OccurrenceInstant, TrustedWatermark, ActiveInterval

**Decision / exact output:** Due only at or after occurrence

**Qualification and no-effect condition:** Device clock cannot advance

**Legacy compatibility:** Keep observed times

## Acceptance cases

### B068-schedule-check-cutoff-eligibility-01: control

Run exact fixture at the named schedule, obligation, draft and owner cuts; capture amount and state separately.

### B068-schedule-check-cutoff-eligibility-02: scope

Swap Book, customer, template, timezone or slot identity while preserving labels. No wrong draft, private disclosure or implicit send.

### B068-schedule-check-cutoff-eligibility-03: proof

Replace required version, durable draft outcome, issue decision or accounting proof with queue ACK, stale UI or legacy generated label. No promotion.

### B068-schedule-check-cutoff-eligibility-04: boundary

Use exact included cut vs just before, end-of-month clamp, unsupported recurrence or one-minor-unit change as applicable. No silent price substitution.

### B068-schedule-check-cutoff-eligibility-05: replay

Retry same scoped slot and unchanged command and then change digest. Only original eligible draft, issue or outcome survives.

### B068-schedule-check-cutoff-eligibility-06: race

Interleave pause, future revision, worker reclaim or issue; verify durable ordering and no repeated or rewritten previously resolved slot.

### B068-schedule-check-cutoff-eligibility-07: interruption

Interrupt before and after possible commit. Look up original result; never retry with new scope, price or identifier under uncertainty.

### B068-schedule-check-cutoff-eligibility-08: legacy

Compare pinned source routes and response shapes separately; no gateway or scheduler status proves invoice, delivery or Ledger effect.

### B068-schedule-check-cutoff-eligibility-09: forbidden-effects

Check no automatic issue, message, A/R, revenue, collection or payment from a scheduled draft or archive restore.
