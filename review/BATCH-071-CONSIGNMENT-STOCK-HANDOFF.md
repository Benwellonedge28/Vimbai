# Consignment stock, sales, and owner settlement

Design-only, synthetic; all acceptance NotRun. [Operation contracts](BATCH-071-OPERATION-INDEX.md) · [Source trace](BATCH-071-SOURCE-TRACE.md) · [Reconciliation](BATCH-071-RECONCILIATION.md) · [Acceptance method](BATCH-071-ACCEPTANCE-METHOD.md). No legal or tax classification is prescribed, and this work does not move goods or money.

## Compatibility and ownership boundary

Pinned POS stores a one-method transaction pending with null journal ID; mark-synced does not invent a posting. That shape does not verify stock issue, custody, received cash or proceeds payable to an owner. Existing Assets inventory valuation is a pure aggregate calculation and does not prove supplier title or custody by lot. The generic purchases ledger and stock adjustment paths remain separate; neither should automatically activate a purchase, payable or owned-valuation adjustment on consignment intake. Maintain manual, owned-stock and older POS paths unchanged. Relevant custody-focused documents are design candidates, not evidence of a working consignment feature.

## Scoped contracts

Proposed custody identity is tenant, Book, documented beneficial owner, agreement revision, scoped item/unit, lot and location. Capture possession, title, sellable/hold status, inspected condition and effective handover at fixed cuts. Same-SKU owned and consigned goods do not merge because they share a bin, code or label. Intake and return have separate handover evidence; inherited historic ownership unknown is quarantined in migration, not relabeled. Agreement is an immutable revision that defines a separately authorized sale role, permitted stock/site/items, term and exact split basis under approved Accounting treatment if applicable. A newer agreement only applies prospectively to eligible successor facts; no historical repricing or automatic ownership changes.

A scoped sale draft references exact lot slices, approved sale eligibility and commercial price; receipt of sale proceeds, approval and custody issue remain independent. Authoritative inventory decrement checks actor and title, exact available quantity, lot versions and approved disposition. An independently qualified owner entitlement, qualified earned commission or alternative policy result is not guaranteed by transaction arithmetic. Never infer commission from residual money. Terms/authorization mismatches preserve facts and route to review. Payment is external; Bank observes and attributes qualified evidence without sending a transfer, and an owner statement does not prove remittance. Actor scopes separately gate acceptance, sale, view, owner obligation, Accounting, scoped exports and acknowledgment. Minimize disclosed fields: an owner sees its approved lots and amounts under current grants, not other suppliers, unrelated customer records or private bank statements.

## Worked agency-only fixture

| Cut | Physical custody | Independent financial evidence |
|---|---|---|
| C0: accepted handover | 10 units held for supplier; zero newly owned | No purchase, earned commission, payable or posting inferred from custody |
| C1: independently admissible sale and issue | 3 sold at USD5 each, 7 still in custody | USD15 gross consideration, not automatic cash, merchant revenue or owner payout |
| C2: qualification of agreement, earned conditions and independent receipt | Still 7 held | Synthetic policy evidence supports USD12 owner obligation and USD3 eligible commission candidate; actual USD15 cash must be independently proved |
| C3: optional external owner remittance | Still 7 held | Independently verified and allocated USD12 outflow can clear the owner liability if posted/admitted under its own authority; no change to commission solely from settlement |

The example is for an explicitly qualified agency arrangement, not general consignment, principal sales or ownership law. Illustrative Accounting plan if all prerequisites permit and cash-first classification qualifies: debit proved Cash USD15, credit Owner Payable USD12 and credit independently qualified Commission USD3. If earned or payable evidence is missing, no default recognition or arithmetic-only residual entry. An AR-first plan, if separately supported, is mutually exclusive with duplicating the cash-first recognition; receipt settlement of existing AR is its own qualifying event. Any optional remittance matching or journal releases only the applicable owner obligation, not customer revenue. No own COGS is calculated merely because the Book delivered another party's goods.

Return, supplier recall, stock loss, exchange and dispute preserve original custody and sale records. Link independently observed goods and financial corrections; physical return alone does not refund or reverse commission. Closed period fences hold. Group cause and lineage to avoid counting returned/reissued units twice. Count shortage is an exception until investigated; no inferred charge to owner. Never treat supplier returns as purchase credits unless separate qualified relationship proves that.

## Persistence and ticket sequence

Proposed stable keys for scoped agreement/lot, physical handover and issue, sale/receipt edge, obligation and allocation event, bank observation and posting outcome. Use immutable evidence revisions and exact Common Money; read no hidden basis from legacy labels. Give owner operations scoped semantic IDs, canonical digest and expected durable version. Fence lot and caps, persist transition, result and outbox atomically in the owning backend; where atomic sharing isn't available, retain asynchronous partial/unknown statuses instead of claiming cross-owner atomicity. Restore and retries resolve original operation, never repeat conditional effects. Use native Safe Rust and adjacent Markdown for each added source.

1. Characterize pinned owned inventory, shelf counts, ordinary POS and legacy Accounting outputs without changing them. Establish separate opt-in capability and identity mapping; avoid duplicate postings across paths.
2. Implement terms and custody fences, verify same-SKU co-location without merging, authorized issue, hold expiry, and race with owner return. Prove original input ten and remainder seven under a distinct owner class.
3. Connect independently qualified POS and Bank facts, then owner liability and commission authorization separately. Gate precise ledger planning on evidence, account mapping and period. Verify no implied sale payments or expense/profit from custody.
4. Build scoped owner-facing statements, offline drafts and independent Accounting status. Version old and new UI; preserve prior statements and access checks on export.
5. Qualify isolation and restore using actual bytes, immutable lineage and owner outcome receipts. Require exact artifact/backend/run evidence; skipped gates remain NotRun. Safe pause stops new effects, preserves private authorized queries, and never reroutes to owned-sale or actual transfer paths.
