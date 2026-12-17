# Vimbai Hustle Book · proposed product profile

**Batch 093 implementation handoff reconciliation.** Growth remains optional; no revenue or subscription threshold silently changes profile or owner. See [operation contracts](../../../../../../../review/BATCH-093-OPERATION-INDEX.md) and [acceptance method](../../../../../../../review/BATCH-093-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 092 implementation handoff reconciliation.** Trade credit terms require scoped consent and independent recognition rather than an offline or payment status. See [operation contracts](../../../../../../../review/BATCH-092-OPERATION-INDEX.md) and [acceptance method](../../../../../../../review/BATCH-092-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 091 implementation handoff reconciliation.** Mixed merchant purchase conserves exact cents and never treats private spend as business cost by default. See [operation contracts](../../../../../../../review/BATCH-091-OPERATION-INDEX.md) and [acceptance method](../../../../../../../review/BATCH-091-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 090 implementation handoff reconciliation.** Keep partial return separately authorized and outside the first offline local capture and admission profile. See [operation contracts](../../../../../../../review/BATCH-090-OPERATION-INDEX.md) and [acceptance method](../../../../../../../review/BATCH-090-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 089 implementation handoff reconciliation.** Inventory-enabled fulfilment is separately opted in, not part of the initial offline draft profile. See [operation contracts](../../../../../../../review/BATCH-089-OPERATION-INDEX.md) and [acceptance method](../../../../../../../review/BATCH-089-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 087 implementation handoff reconciliation.** Roll out local capture, inert peer and future protected posting under separate gates. See [operation contracts](../../../../../../../review/BATCH-087-OPERATION-INDEX.md) and [acceptance method](../../../../../../../review/BATCH-087-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 086 implementation handoff reconciliation.** Keep candidate admission inert and separate from any legacy tier mapping or completed sale. See [operation contracts](../../../../../../../review/BATCH-086-OPERATION-INDEX.md) and [acceptance method](../../../../../../../review/BATCH-086-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 085 implementation handoff reconciliation.** First offline sale assumes an already admitted Book and leaves new Book creation behavior unchanged. See [operation contracts](../../../../../../../review/BATCH-085-OPERATION-INDEX.md) and [acceptance method](../../../../../../../review/BATCH-085-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design only.** Hustle Book is a simple, offline-first configuration of the universal Book architecture for informal traders, microentrepreneurs and people running side hustles. It sits between Personal and Sole Trader in interface complexity, not legal status. A registered sole trader may choose it, and extra turnover must not force a different Book. Keep the first pilot narrow even if Hustle joins the six proposed launch Books.

**First sale implementation slice.** Private offline capture, aggregate qualification and a confirmed Today view are separate milestones. The narrower [sale state and authority handoff](../../../../../../../review/BATCH-036-HUSTLE-SALE-HANDOFF.md) defines exact input roles, stock/cost and debt boundaries, failure outcomes and when committed-sale claims must remain disabled. This is a proposed acceptance gate, not evidence that Hustle or a local-authority profile is implemented.

## What users should be able to do

Record selling, buying, spending, giving or taking business money, and collecting or repaying debts without seeing debits, credits, journals or a trial balance. The interface asks what happened, which hustle and currency it belongs to, and whether money moved now. It shows understandable results while preserving the same authoritative accounting behind the scenes. Low-connectivity operation is part of the first profile, not an optional cloud feature.

| Priority | User capability | Design obligation |
|---|---|---|
| First pilot | Sales, purchases, expenses, owner contributions and withdrawals, cash and externally held mobile-money account records | No payment initiation or custody; preserve exact date, currency, money, source and Book scope. Distinguish cash sales, credit sales, and later collections. |
| First pilot | Customer/supplier debts, basic stock receipts/issues/adjustments and losses, receipts, daily cash and profit views | Debt collections and payments do not duplicate revenue/cost. Stock purchases do not automatically become cost of sales. Prove pricing/cost references at journal posting; if required stock owner is unavailable, do not advertise verified stock margin. |
| First pilot | Offline records, clear local/sync status, local encrypted backup and tested restore | No network requirement for essential recordkeeping, opt-in sync and separate managed backup. A backup is not verified until an authorized restore succeeds. |
| Next | Multi-currency display, multiple hustles, pricing, break-even, savings goals and weekly/monthly/annual summaries | Financial facts may carry explicit currencies from the first pilot when existing owners qualify, but consolidated totals require approved dated quote and conversion rules. Use configured hustle dimensions or separate Books, and never sum unlike currencies or double-count transfers. Quote provenance and missing-rate state are visible. |
| Later opt-in | Collaboration, advanced analytics/automation, managed backup and formalisation support | Separate rollout, authorization, compatibility and tested recovery; advanced advice must declare its inputs and uncertainty. Tax/licensing is routed through verified Regulatory/Taxation services or marked unavailable; this Book does not provide automatic legal eligibility. |

Do not create industry-specific workflows or dashboards. Use the same Today view, universal actions, product/service metadata and user-configured categories for vegetable vendors, hairdressers, transport operators, artisans, freelancers and resellers. Review the actual ADR-014 text before final UI sign-off; the pinned Books design explicitly disallows prohibited industry profiles. Avoid collecting registration data as a general prerequisite. If an independently qualified activity or service requires evidence, show that scoped requirement without blocking unrelated offline recordkeeping.

## Screen and language

- **Today:** Money received, sales earned, expenses incurred, estimated or confirmed profit, cash/mobile money balances, what customers owe, what suppliers are owed, and stock needing attention. Label pending, approximate and unavailable results. Never show a measured-looking zero when information is absent.
- **Quick actions:** Record sale, Record expense, Add stock, Record a debt payment, Take money out, View performance. Keep cash, mobile money and credit selectable without implying Vimbai moves funds. Corrections link to the original record; no silent deletion of posted entries.
- **Receipt:** Issue the receipt appropriate to the underlying status, disclose selected fields to the intended recipient only, and distinguish recorded sale from payment confirmation. Sharing requires user action and is never automatic just because an item is saved.
- **Accessibility and offline:** Keep an accessible amount/currency keypad, clear labels and screen-reader order. On interrupted entry retain only authorized draft state; report the durable local milestone separately from sync and any confirmed ledger result. A failed retry must not report a duplicate successful sale.

## Illustration, not a promised calculation result

“**My Vegetable Hustle**” is a user-entered label on the universal Today view. In the example all amounts are USD and the stock-cost and ledger data are approved and complete.

| Today’s measure | Amount |
|---|---:|
| Sales earned | $85.00 |
| Cost of goods sold | $45.00 |
| Other expenses | $10.00 |
| Profit | $30.00 |

If $25 of the $85 was sold on credit, the cash collected from these sales is $60 while sales earned remain $85. A later $25 collection reduces the debt and raises the payment-account balance; it does not add a second $25 of sales or profit. Owner withdrawals and payment-account transfers do not change sales or profit. If the stock cost is unknown, show that profit is incomplete; do not substitute zero or advertise estimated margin as confirmed.

## Launch and subscriptions

**Recommendation:** make Hustle one of the six planned forms alongside Personal, Household, Community, Sole Trader and Company, but do not add a runtime/engine gate solely for a launch label. Prioritize the pilot cohort needing fast offline daily capture and reliable end-of-day cash and profit. Review readability, duplicate-prompt rates and actual restore before expanding.

| Proposed tier | Price per month | Candidate scope |
|---|---:|---|
| Hustle Basic | Free | Essential offline recordkeeping, own data access/export and local protective controls. |
| Hustle Plus | $3 | More useful reporting or workflow conveniences after separate entitlement definition. |
| Hustle Advanced | $5 | Advanced insights/automation candidates. |
| Hustle Professional | $20 | Candidate managed backup and collaboration, only once those services qualify. |

These are price hypotheses, not adopted prices or automatic entitlements. Paywall decisions belong to Monetization, apply only to this Book and must not alter accounting correctness, block statutory/privacy choices or erase access to posted history. Do not inherit Personal Book’s trial policy or offer a trial before its own approval. No live pricing, product announcement, payment flow or launch is authorized by this design.
