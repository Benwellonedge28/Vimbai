# Ownership

This file owns the design for proprietor Book profile and owner-funding presentation.

Pinned owner placement: [Books catalog](../../../BOOKS-DESIGN.md) line 461 names the sole_trader directory. This design-only profile contract follows the existing Hustle catalog companion pattern; it creates no executable file or separate engine.

# Does not own

This file does not own entity change, cash transfer or Accounting treatment.

# Invariants

Revision 73 source evidence: Pinned source rust/crates/platform/books/BOOKS-DESIGN.md (blob 2c6af534924133913138586cb236fee6ab96a9b1): The master says legacy Business could represent a sole trader but does not establish it.

Required behavior: Require explicit classification and same-subject qualification. Keep original Book ID, lineage and financial records.

Revision 34 source observation at 2187ba166dcc (blob 2c6af534924133913138586cb236fee6ab96a9b1): The prior profile is a design contract, not proof that Equity company share features apply to a trader.

Proposed protected behavior: Sole trader funding and draws can change owner equity under approved treatment; do not issue Company shares or infer sales, expense or a legal entity migration. Preserve original recordings when opening a separate Company Book.

Retain canonical Book and legacy identity; a descriptor is not a grant. Preserve the profile-specific fixture and exact effects stated in the retained design.

USD100 qualified owner funding and USD15 draw produce posted Cash USD85 and sales zero. A trading name does not establish legal entity equivalence.

A withdrawal, transfer between own accounts and supplier settlement each retain their independent classification. Repeated bank evidence never creates fresh sales or replays cash.

Do not combine proprietor withdrawals or business conversion with a stock transfer. Cost correction cannot silently reopen a closed cut or reassign ownership.

Reconciliation rule: Separate proprietor identity, Book descriptor edition and independent owner-financial evidence; a profile-only transition never creates a new entity.

# Integration

```text
approved profile descriptor, scoped facts and independent owner evidence
   ↓
sole_trader Book profile
   ↓
qualified funding/draw and separate revenue measures
```

# Scalability

No semantic limit is imposed on the legitimate number of scoped records or operations supported by this design. Bound working-set size, staged bytes and concurrent tasks by explicit policy; unfinished work has an incomplete state.

# Determinism

Bind version, exact inputs and stable operation identity before effects; resolve equivalent retries to the original qualified result.

# Resource safety

Use bounded, restartable work. Clean up temporary state without deleting committed evidence; do not emit sensitive bytes in logs.

# Errors

Separate refusal, conflict, incomplete evidence and unknown outcome. Preserve existing caller compatibility and do not infer commit from timeout.

# Serialization

Protected representation: Record owner evidence, exact currency, posting cut and cross-entity transition independently.

Use the declared versioned owner formats. Keep stable IDs, exact typed values and immutable evidence references; a projection is not a replacement for originals.

# Testing

File-specific proposed acceptance (NotRun): A synthetic proprietor changes a compatible profile edition while retaining Book B and original operation O; a USD100 owner-funding observation without owner posting receipt stays unposted, revenue unknown. Historical cross-Book cases in [profile acceptance](../../../PROFILE-ACCEPTANCE.md): S01, S02, S05, BK73-05, BK73-14, all NotRun.

Proposed acceptance IDs EQ08, EQ12, EQ13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Use the detailed acceptance and compatibility cases below. Observe owner state independently and include one realistic refusal. Proposed cases remain NotRun.

MS01 and RS01: verify two original receipts and no extra journal or money transfer after the draw response is lost. These are implementation acceptance criteria, not new pass results.

BK11 and BK16: qualified supplier allocation reduces its balance; own-account transfer does not create revenue. Proposed fixture; NotRun.

ST08 and ST09: confirm exact split of late supplier correction and eventual authorized new edition. Proposed fixture; NotRun.

BK73-05 (NotRun): Choose explicit Sole Trader and review an existing Business-tuckshop candidate under same owner. Expected: New profile retains scope. Classification of the old Book requires approved evidence and preserves stable ID and records; no inferred promotion. BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.


---



---

## Sole Trader Book: keep proprietor and business evidence distinct

**Proposed profile, not registration, tax classification or determination of legal status.** Resolve actual authorized owning subject; a business name is not itself an independent legal entity. Preserve proprietor capital/draw and business obligations independently from ordinary income/expense. Personal private evidence stays protected. Plan and roles provide no authority to post or transfer funds.

Fixture: proprietor uses USD100 outside Vimbai to add cash to the Book. Independent external evidence, approved owner-funding treatment and verified ledger receipt could qualify Dr Book Cash 100 / Cr Owner Funding 100, not sales revenue. Before the receipt, show observation, not posted capital. A later approved USD15 personal withdrawal, separately verified and posted, is a draw, not operating expense; posted Cash from these two fixture operations is USD85 and recognized sales zero. Unsupported ownership or funding history remains Unknown; no automatic credit, source cash duplication or external transfer.

- **Operating controls:** an approved sale, vendor bill, stock movement, amount paid and posted effect remain separate. Effective period, owner and exact Money policies come from their respective authorities. Verify independently that an outside transfer wasn't already recognized before posting.
- **Cross-profile compatibility:** when eligibility is same subject and same Book, preserve original IDs, ownership, stock, debts, historical rights/cuts, and unresolved operation lineage on effective profile change. Distinct future corporate entity never inherits them through this profile transition. See [growth](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md).
- **Close/return:** operational close does not close the fiscal period; return or bank observation alone cannot settle a debt. Cash, receivable and report basis are qualified by their respective owners.

## Migration checkpoint

Preserve posting receipts for funding and draw, exact balances, fiscal periods and their closure evidence. A company with the same trading name is not a successor by default. Do not auto-copy accounting effects or treat recovered opening balances as new journal requests. Apply the [shared transition](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md) and verify cases MS01–MS03 in the [same acceptance suite](../../../PROFILE-ACCEPTANCE.md).

---

## Revision 12: exact replay checkpoint

**Fixture:** USD100 owner funding and USD15 owner draw. Recognize posted cash USD85 and sales zero only from qualified postings. Retrying a draw must not initiate a cash transfer or repeat the existing funding legs.

Use the [shared effect receipt and retry contract](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md) for implementation. Qualify this fixture with the owner store and current permissions after restart; check the explicit no-effect paths in the [profile acceptance suite](../../../PROFILE-ACCEPTANCE.md).

---

## Revision 13: display and export boundary

Preserve posted owner funding and draws as their approved accounting treatment, not revenue or expense; no mixed personal details in the business export. Meet the [shared report release contract](../../../../../domains/reporting/REPORTING-DESIGN.md) and the relevant [Book export qualification](../../../PROFILE-ACCEPTANCE.md).


### Revision 73: Book identity and authority evidence

Pinned source rust/crates/platform/books/BOOKS-DESIGN.md (blob 2c6af534924133913138586cb236fee6ab96a9b1): The master says legacy Business could represent a sole trader but does not establish it.

Proposed: Require explicit classification and same-subject qualification. Keep original Book ID, lineage and financial records.

Acceptance: BK73-05 (NotRun): Choose explicit Sole Trader and review an existing Business-tuckshop candidate under same owner. Expected: New profile retains scope. Classification of the old Book requires approved evidence and preserves stable ID and records; no inferred promotion. BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.
