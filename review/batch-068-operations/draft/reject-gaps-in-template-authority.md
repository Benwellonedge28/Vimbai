# Reject gaps in template authority

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-068-RECURRING-INVOICES-HANDOFF.md) · [Source trace](../../BATCH-068-SOURCE-TRACE.md).

**Scope and design owners:** [INVOICING-DESIGN.md](../../../rust/crates/domains/invoicing/INVOICING-DESIGN.md) · [invoices.rs.md](../../../rust/crates/domains/invoicing/src/invoices.rs.md) · [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md)

**Typed input / prestate:** SlotKey VersionHistory MissingApproval

**Decision / exact output:** Blocked draft proposal

**Qualification and no-effect condition:** No fallback price or USD0

**Legacy compatibility:** Old drafts remain valid as originally classified

## Acceptance cases

### B068-draft-reject-gaps-in-template-authority-01: control

Run exact fixture at the named schedule, obligation, draft and owner cuts; capture amount and state separately.

### B068-draft-reject-gaps-in-template-authority-02: scope

Swap Book, customer, template, timezone or slot identity while preserving labels. No wrong draft, private disclosure or implicit send.

### B068-draft-reject-gaps-in-template-authority-03: proof

Replace required version, durable draft outcome, issue decision or accounting proof with queue ACK, stale UI or legacy generated label. No promotion.

### B068-draft-reject-gaps-in-template-authority-04: boundary

Use exact included cut vs just before, end-of-month clamp, unsupported recurrence or one-minor-unit change as applicable. No silent price substitution.

### B068-draft-reject-gaps-in-template-authority-05: replay

Retry same scoped slot and unchanged command and then change digest. Only original eligible draft, issue or outcome survives.

### B068-draft-reject-gaps-in-template-authority-06: race

Interleave pause, future revision, worker reclaim or issue; verify durable ordering and no repeated or rewritten previously resolved slot.

### B068-draft-reject-gaps-in-template-authority-07: interruption

Interrupt before and after possible commit. Look up original result; never retry with new scope, price or identifier under uncertainty.

### B068-draft-reject-gaps-in-template-authority-08: legacy

Compare pinned source routes and response shapes separately; no gateway or scheduler status proves invoice, delivery or Ledger effect.

### B068-draft-reject-gaps-in-template-authority-09: forbidden-effects

Check no automatic issue, message, A/R, revenue, collection or payment from a scheduled draft or archive restore.
