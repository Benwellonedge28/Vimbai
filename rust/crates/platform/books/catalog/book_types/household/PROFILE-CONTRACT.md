# Ownership

This file owns the design for shared-cost and repayment view.

Pinned owner placement: [Books catalog](../../../BOOKS-DESIGN.md) line 458 names the household directory. This design-only profile contract follows the existing Hustle catalog companion pattern; it creates no executable file or separate engine.

# Does not own

This file does not own a member’s private bank activity or control of funds.

# Invariants

Revision 73 source evidence: Pinned source rust/crates/platform/books/BOOKS-DESIGN.md (blob 2c6af534924133913138586cb236fee6ab96a9b1): Pinned master names Household and retains household token; prior shared profile contract is present.

Required behavior: Preserve identity and contributor history; invitation and role are distinct and archive cannot create a grant.

Retain canonical Book and legacy identity; a descriptor is not a grant. Preserve the profile-specific fixture and exact effects stated in the retained design.

Keep USD60 due on a USD90 shared expense until the external USD30 repayment is independently applied. A raw observation is not an application.

Reconciliation rule: A shared-cost presentation identifies each agreed contributor and independent application; private member records are not inherited by the shared view.

# Integration

```text
approved profile descriptor, scoped facts and independent owner evidence
   ↓
household Book profile
   ↓
per-member owed balances from owner receipts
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

Use the declared versioned owner formats. Keep stable IDs, exact typed values and immutable evidence references; a projection is not a replacement for originals.

# Testing

File-specific proposed acceptance (NotRun): Three synthetic equal shares of USD90 yield three USD30 shares. An unapplied USD30 observation alone leaves USD60 outstanding to the contributor; the view does not expose a private bank record. Historical cross-Book cases in [profile acceptance](../../../PROFILE-ACCEPTANCE.md): H01, H02, H03, BK73-02, BK73-09, all NotRun.

Use the detailed acceptance and compatibility cases below. Observe owner state independently and include one realistic refusal. Proposed cases remain NotRun.

MH01 and RH02: read back USD30 due and exactly one applied owner receipt even across a fresh transport key; no household cash effect. These are implementation acceptance criteria, not new pass results.

BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access. BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited.


---



---

## Household Book: consent, shared expense allocation and private repayment

**Proposed shared-cost register, not a pooled bank account or automatic general ledger bridge.** Do not copy members' records from their Personal Books. Pin Household scope, eligible member IDs, split rule and revision, source evidence, authorized payer, currency and consent/disclosure basis. Group membership is not unrestricted access to private bank details.

Fixture: A pays a merchant USD90 outside Vimbai, with a qualified shared expense. A/B/C agree USD30 each. A's own share needs no A→A claim; B and C together owe A USD60 in the register, not a guarantee of statutory debt. B independently repays USD30 outside Vimbai. Observation alone leaves USD60 open. An owner-approved atomic application consumes the source movement and B's original share capacity, leaving C USD30 due and B zero; Household cash never changes. No automatic money request or initiation.

- **Create and consent:** record exact source and split, distinguish Draft/Agreed/Disputed/Closed and independently qualified application. Common and Calculations can supply exact split amounts; the register owns scope and outstanding state. A disagreement or departure is a policy review event, not automatic cancellation, grant revocation for another person, or balance transfer.
- **Apply:** pin source movement identity and expected allocation revisions, prove eligible obligation and current scope under one owner commit, preserve original identity after lost response. Overapplication, conflicting source and duplicate altered request fail without reducing balance.
- **Render:** share only authorized expense and member balance fields. Other members cannot infer private bank account, unrelated purchases or hidden components from rendered totals, references or attachments. Stale access or late response must not expose a different Household.
- **Recover:** offline capture is only provisional until owner application; losing reply uses original key. Any optional financial postings are independently approved, not funded by the shared-cost register itself.

## Migration checkpoint

Preserve original contributor/recipient IDs, agreed shares, repayment evidence and un-applied observations independently. Use current membership for read access, not membership copied from the archive. Recover a lost application result by its original key; a duplicate historical record does not mean a second repayment. Apply the [shared transition](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md) and verify cases MH01–MH03 in the [same acceptance suite](../../../PROFILE-ACCEPTANCE.md).

---

## Revision 12: exact replay checkpoint

**Fixture:** USD90 shared cost and external USD30 repayment. Only authorized application can reduce USD60 due to USD30. Repeat the same receipt allocation once under its domain owner; keep the exact original share and current member visibility.

Use the [shared effect receipt and retry contract](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md) for implementation. Qualify this fixture with the owner store and current permissions after restart; check the explicit no-effect paths in the [profile acceptance suite](../../../PROFILE-ACCEPTANCE.md).

---

## Revision 13: display and export boundary

Show authorized shared balances without payer bank identifiers, private filenames or unrelated personal transactions; revoke held exports for removed members before release. Meet the [shared report release contract](../../../../../domains/reporting/REPORTING-DESIGN.md) and the relevant [Book export qualification](../../../PROFILE-ACCEPTANCE.md).


### Revision 73: Book identity and authority evidence

Pinned source rust/crates/platform/books/BOOKS-DESIGN.md (blob 2c6af534924133913138586cb236fee6ab96a9b1): Pinned master names Household and retains household token; prior shared profile contract is present.

Proposed: Preserve identity and contributor history; invitation and role are distinct and archive cannot create a grant.

Acceptance: BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access. BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited.
