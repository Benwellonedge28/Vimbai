# Recurring invoice drafts and catch-up

Design-only and synthetic. Acceptance NotRun. No invoices issued, customer contacts, account postings, collections or payments. [Contracts](BATCH-068-OPERATION-INDEX.md) · [Source trace](BATCH-068-SOURCE-TRACE.md) · [Reconciliation](BATCH-068-RECONCILIATION.md) · [Acceptance](BATCH-068-ACCEPTANCE-METHOD.md).

## Pinned baseline and separation

Automation Engine keeps caller-owned task, execution and running indexes. The manual trigger exposes a pending stub plus a started execution; these are attempt/history records, not two business intents or durable per-slot effects. The execution model stores runtime status and result, not an invoice owner receipt by default. Reporting automation has scoped schedule, template and generated records; its delivered label can come from presence of recipients, not evidence of outbound receipt. Existing invoice routes require unique invoice number per Book, existing local customer, valid dates and cent-tolerant agreement between submitted total and items. The payment route updates Invoice independently and states no journal was posted. Preserve those compatibility shapes and semantics; the new draft-only path uses precise typed amounts, separate issue admission and no legacy automatic delivery/recognition. Commercial plan subscriptions are not recurring invoice series. This is design, not source-verified recurring scheduler implementation.

## Schedule and slot identity

SeriesId is stable within Book and customer/contract scope; price, customer mapping, currency, approved usage interval, calendar and catch-up policy live in immutable SeriesRevision. The pilot supports Gregorian monthly UTC with explicit original anchor day and time and explicit clamp-to-last-day; no local timezone/DST substitution. For month M derive date = min(original day, last day of M), using original day every month. Canonical SlotKey is tenant, Book, SeriesId and year-month ordinal (plus fixed recurrence-rule namespace version). Revision is a field on slot evidence, not in the key. An amendment starts at named effective instant on the immutable timeline; resolve price/template on the nominal due instant, not worker time or newest price. An overlapping or missing effective revision blocks the affected slot. Persist nominal due instant, trusted evaluation cut, materialization time and separately authorized issue/delivery/posting timestamps.

Due selection is explicit from inclusive current owner cut and compatible schedule interval. In this pilot catch-up is explicit and can process each missed eligible slot independently up to approved resource budget, returning an exact continuation. No aggregate invoice, no undisclosed skip, no dropping earlier unavailable slots. Cursor can persist contiguous completed or explicitly approved skipped occurrences; deferred, in-flight and Unknown do not advance contiguous frontier. Each collection run proposes draft work only. Pause/resume/retire change new eligibility under a durable series fence; completed draft/issue outcomes are never cleared. An in-flight change must verify fence and release or confirm original identity before new work is allowed.

## Synthetic oracle

| Nominal due UTC | Fixed slot | Version | Eligible draft amount |
|---|---|---|---:|
| Jan 31, 2027 | S1/2027-01 | v1 | USD20 |
| Feb 28, 2027 | S1/2027-02 | v1 | USD20 |
| Mar 31, 2027 | S1/2027-03 | v2 | USD25 |

At a synthetic March 1 evaluation, first two are overdue *schedule slots*, not overdue invoices. A permitted catch-up proposes two distinct drafts. March is not due until its configured instant. v2 becomes effective exactly at the March slot's due instant and applies there, without editing any January or February draft or issued invoice. Each draft is distinct, private, with versioned template and price and no invoice number assigned by scheduler. An independently authorized issue action reserves the unique Book invoice number and immutable issued bytes with its own outcome; schedule, draft, issue, external delivery, Accounting recognition, AR and settlement all remain distinct. No invoice or journal is issued by this example. If former month is closed, preserve nominal occurrence; no Accounting backdate or reopen. Validate money exactly in the proposed pilot; keep older cent tolerance only for the existing API behavior.

## Storage, races and unknown outcomes

Proposed durable keys: series by Book/SeriesId, frozen revision timeline, slot row unique by SlotKey, immutable generation attempts keyed by AttemptId, canonical DraftOpId plus frozen semantic digest, outcome index, and owner outbox. One slot may accumulate many worker attempts; persisted owner outcome may be one draft intact, known no-effect, terminal authorized skip or Unknown. Reclaim with monotonic fencing token and durable compare-and-set, not worker clock alone. Invoicing atomically checks uniqueness/revision and stores draft outcome with draft. If schedule and invoice stores differ, reconcile stable cross-owner operation result; never claim cross-store atomicity. Lost reply uses same key and digest and current authorization; retry a resolved exact effect by lookup, never regenerate with updated pricing or send. Unsupported backend remains draft-disabled in pilot. Issue and delivery use separate scoped identities, independently authorized policies and durable receipts.

## Release tickets

1. Characterize existing attempt history, report generated/delivered shape and legacy invoice contracts without altering behavior. Add a separate route/capability, and capture tests for exact draft-only outcome.
2. Implement versioned UTC slot enumeration, durable cursors and approved pricing timeline; native Safe Rust and a Markdown contract for each Rust source. Verify month-end restoration, boundary, revision races, wrong Book/customer and pause/resume.
3. Bind owner draft and manual issue separately with atomic Book scope and idempotency. Test two missed slots, worker crash after commit, stale lease reclamation and unsupported owner. Verify absence of collection, send, ledger posting and automatic AR redirection.
4. Add original-era reporting and offline provisional UI, with scoped artifact recovery and no cross-Book disclosure. Actual archive bytes, slot identities, exact price digests and independent issued artifacts must reproduce in isolation while scheduling/sends disabled.
5. Verify stages on the pinned build/backend, not screenshots or skipped checks. Pause at a safe fence and retain historic outcomes, with no fallback to any other issuing route.
