# Customer deposits, application, and external refund

Synthetic implementation design; all acceptance NotRun. No charges, funds transfers, tax advice, outbound requests or runtime operations. [Contracts](BATCH-067-OPERATION-INDEX.md) · [Source trace](BATCH-067-SOURCE-TRACE.md) · [Reconciliation](BATCH-067-RECONCILIATION.md) · [Acceptance](BATCH-067-ACCEPTANCE-METHOD.md).

## Repository compatibility

The pinned sales-ledger service replays debtor transaction types, including refund as a reduction, accepts unknown types that do not move the balance, and uses a sub-cent comparison for reconciliation. Preserve its legacy behavior and historical rows but do not use that generic refund route for returning an unapplied customer deposit; such a refund does not reduce AR in this pilot. The pinned Accounting recognition module splits obligation values, including legacy mixed standalone-price behavior that need not conserve total allocation, and an omitted recognition amount triggers recognition of the entire remaining amount. Preserve those existing contracts; never hand an unqualified advance into recognition nor rely on missing-amount defaults. No deposit evidence automatically creates an invoice, earned revenue, or a posting. Accounting's aged receivable view is not a substitute for qualifying an exact scoped open invoice and separately verifying unapplied credit. Booking a contractual advance requires an approved classification, not assumptions from a provider message.

## Candidate model and authority

Customer advance lot key includes tenant, Book, stable party identity, contract/purpose, source receipt identity, currency and terms revision. Inbound Bank proof is independent of Payments/provider evidence. Classify advance as refundable, not refundable under qualified terms, or unresolved; only the explicitly refundable same-currency fixture is in scope. Amounts use exact Common Money with explicit currency and distinct null/zero. Relationship keys link credited receipt, available deposit capacity, eligible invoice open item, application amount, refund-reservation and independently observed debit; stable references are scoped and cannot be merged by display name, label, date or matching amount.

State dimensions: receipt observed vs qualified owner lot; unapplied, reserved for refund, applied, or externally refunded amounts; invoice open item by AR owner; earned revenue qualification by Accounting; bank credit and debit evidence; durable ledger posting per effect. Verify total admitted advance = applied + unapplied + independently reconciled refunded (plus approved explicit correction adjustments only). A pending refund hold reduces available-to-apply capacity, not unapplied balance, and makes no bank effect. No debit can be allocated beyond qualified unused capacity. Use current explicit customer and Book permissions for any admission and lookup, separate from provider or historical roles.

Proposed command holds scoped semantic key, canonical digest, expected lot and invoice revisions, eligible phase, policy/period evidence and stable source IDs. For a same-Book local application, fence lot and AR capacities atomically, persist application, immutable outcome and outbox once or retain a staged candidate without claiming both sides changed. Currency mismatch is unsupported in this pilot; no silent conversion. Async Ledger effects, provider notices, bank and AR states stay independently checkable. Retries use exactly the same operation identity and digest; after possible commit, Unknown blocks a new attempt. Refund versus application race must serialize against the same unused capacity and cannot use already-applied value. Native Safe Rust plus durable storage fences, not process ordering.

## Exact walkthrough

| Cut | Owner evidence | AR USD | Unapplied USD | Observed net cash USD |
|---|---|---:|---:|---:|
| D1 | Independently credited/refundable advance admitted | No eligible invoice | 40 | 40 |
| D2 | Later invoice with qualified AR100, approved application USD30 | 70 | 10 | 40 |
| D3 | USD10 independently debited outside Vimbai, matched to unused credit | 70 | 0 | 30 |

The USD100 original invoice does not become a USD70 invoice; USD70 is its remaining balance. USD30 application is not a second collection or proof of performance. In the synthetic refundable policy, Accounting may plan Dr Bank USD40 / Cr Customer Deposit Liability USD40 at qualified receipt; Dr Deposit Liability USD30 / Cr AR USD30 at application; and Dr Deposit Liability USD10 / Cr Bank USD10 only upon qualified external refund. This does not supply the invoice's own revenue classification or posting; admit that separately, without dual AR. Draft candidate lines are not posted proof and cannot be used to trigger payments. If a USD40 credit is externally reversed after USD30 application, keep original event and open an adverse exception with frozen available use; no automatic unwinding, repayment or offset. Use approved linked compensation at an eligible cut for mistakes, not edits or silent reopening. Actual bank net, owner-certified AR, deposit liability and revenue remain separate observations even when amounts agree.

## Implementation and qualification

1. Capture existing sales-ledger, recognized revenue, dated list/tolerance and invoice capabilities. Preserve legacy DTOs and effects, isolate the proposed typed flow from legacy automatic handlers.
2. Implement receipt eligibility and exact pre-invoice lot identifiers, separate from credit notes and provider notices. Add Safe Rust source companions. Validate same-party/currency scope, refund conditions and append-only changes.
3. Implement local capped application and refund-hold transitions, duplicate detection and Banking attribution. Exercise concurrent apply/refund, two invoice applications, and same-value misattribution without affecting historical invoice entries.
4. Connect qualified Accounting proposals, scoped fiscal period and Ledger result checks. Explicitly prohibit using an unapplied refund as a generic AR movement or implicit second revenue. Add private dated presentations and safe recovery.
5. Verify original bytes, lot lineage, evidence cuts, durable result indexes and isolated restore without external service actions. Release gates separate compatibility, persistence/replay and recovery; skipped tests stay unverified. Rollback pauses new admission, preserves past reads and original outcome lookup, and never sends a refund or bypasses a closed period.
