# Race cancellation against draft

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-068-RECURRING-INVOICES-HANDOFF.md) · [Source trace](../../BATCH-068-SOURCE-TRACE.md).

**Scope and design owners:** [WORKER-LEASES.md](../../../rust/crates/domains/automation/docs/WORKER-LEASES.md) · [RECOVERY.md](../../../rust/crates/domains/automation/docs/RECOVERY.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** SlotKey, ExpectedRev, CancelOp, DraftAttempt

**Decision / exact output:** One authoritative ordering; post-commit outcome retained

**Qualification and no-effect condition:** Cancellation cannot delete existing draft

**Legacy compatibility:** Preserve cancellation and draft evidence

## Acceptance cases

### B068-dispatch-race-cancellation-against-draft-01: control

Run exact fixture at the named schedule, obligation, draft and owner cuts; capture amount and state separately.

### B068-dispatch-race-cancellation-against-draft-02: scope

Swap Book, customer, template, timezone or slot identity while preserving labels. No wrong draft, private disclosure or implicit send.

### B068-dispatch-race-cancellation-against-draft-03: proof

Replace required version, durable draft outcome, issue decision or accounting proof with queue ACK, stale UI or legacy generated label. No promotion.

### B068-dispatch-race-cancellation-against-draft-04: boundary

Use exact included cut vs just before, end-of-month clamp, unsupported recurrence or one-minor-unit change as applicable. No silent price substitution.

### B068-dispatch-race-cancellation-against-draft-05: replay

Retry same scoped slot and unchanged command and then change digest. Only original eligible draft, issue or outcome survives.

### B068-dispatch-race-cancellation-against-draft-06: race

Interleave pause, future revision, worker reclaim or issue; verify durable ordering and no repeated or rewritten previously resolved slot.

### B068-dispatch-race-cancellation-against-draft-07: interruption

Interrupt before and after possible commit. Look up original result; never retry with new scope, price or identifier under uncertainty.

### B068-dispatch-race-cancellation-against-draft-08: legacy

Compare pinned source routes and response shapes separately; no gateway or scheduler status proves invoice, delivery or Ledger effect.

### B068-dispatch-race-cancellation-against-draft-09: forbidden-effects

Check no automatic issue, message, A/R, revenue, collection or payment from a scheduled draft or archive restore.
