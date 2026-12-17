# Hustle sale: first qualified implementation slice

**Status:** proposed implementation contract and synthetic acceptance fixtures. No new API, deployed native profile, provider, test pass or PR is asserted.

## Pinned evidence

- [book_sync_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/book_sync_service.dart#L399) invokes an engine API during Book creation. The B035 offline creation refusal remains the remote-only control; local capture requires separate explicit capability admission.
- [invoicing_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/data/invoicing_service.dart#L760) builds an invoice request from named client fields. [records.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L13866) delegates invoice creation to Invoicing. [invoices.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/src/invoices.rs#L232) creates the scoped invoice record and defaults to draft unless another supported status is supplied. The extracted response is not, by itself, proof of a composed sale, exact Inventory movement and financial recognition. Check all approved client paths before changing existing behavior; no new Hustle route or duplicate posting path is authorized.
- Reuse the [Hustle authority design](../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-AUTHORITY.md) and [B035 specimen offline contracts](BATCH-035-BOOK-PROFILE-INDEX.md). Domain owners stay consumer-independent; the profile composes no independent Ledger, Inventory, POS or Payments authority.

## Core interface shapes

Names describe proposed semantic roles, not committed API TypeIds: **BookRef** is stable tenant plus Book identity and admitted profile edition; **OperationRef** is a stable Book-scoped sale occurrence with current admitted device generation and digest over immutable semantic input. **Exact line** contains original product/service ref, exact amount, exact quantity/unit, source price/tax policy reference and effective date. A **tender observation** is a non-custodial immutable reference to confirmed, unresolved or refused external observation, with exact value/currency. **Approved credit** requires an explicit customer identity, exact amount, terms and separate decision. **OwnerEvidence** is a scoped typed receipt or eligibility proof from Inventory, Costing, Documents/Invoicing, Receivables, Accounting/Ledger or another existing authority; a consumer cannot construct a verified owner receipt from view data.

Keep private local draft, submitted, held, explicit refused/no-effect, committed and unknown separate. Conflict is distinct from an equivalent retry. Only a qualified comparable system can certify aggregate completion; independently verify exact journal/Inventory/required obligation effects as one admitted publication boundary. If the provider cannot prove that boundary, do not release this launch slice as committed, and do not design a parallel ledger or incomplete compensating writer to hide the gap. Retain ancillary artifact availability and audience as separate qualifications; if the product policy requires issued document evidence for release, missing print/receipt capability must prevent a full-release claim.

## Minimum first implementation order

1. Implement authorized private local capture and readback with the narrow capability flag off by default until qualifying real storage. Test [normal synthetic cash capture](batch-036-sale/HST-02-CAPTURE-CASH.md) and [original-scope replay](batch-036-sale/HST-11-RECONCILE-SAME-REPLAY.md).
2. Map qualified product, scope, accounting and exact cost/tender contracts to existing owners. Keep unsupported mobile evidence, missing costs and insufficient stock in review. Compatible observed cash is never transfer initiation.
3. Qualify the durable aggregate publication at a named backend/profile with controlled interruption, exact matching owner receipt readback, no duplicate effects and current authority at apply. If any mandatory capability cannot be independently demonstrated, this slice stays disabled for committed claims.
4. Only then qualify client confirmed labels and the per-currency report. If stock cost is absent, profit is unknown. No amount or state is made complete through a cosmetic alias or generic network status.
5. Extend to qualified partial credit only after the independently proven cash slice. No assumed pricing, payment custody or real-world commercial/Taxation policy.

See [all 108 state/authority contracts](BATCH-036-HUSTLE-SALE-INDEX.md).
