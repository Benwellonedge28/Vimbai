# Ownership

This file owns the design for community restricted contributions and use view.

Pinned owner placement: [Books catalog](../../../BOOKS-DESIGN.md) line 460 names the community directory. This design-only profile contract follows the existing Hustle catalog companion pattern; it creates no executable file or separate engine.

# Does not own

This file does not own donor exposure, financial posting or payout authority.

# Invariants

Revision 73 source evidence: Pinned source rust/crates/platform/books/BOOKS-DESIGN.md (blob 2c6af534924133913138586cb236fee6ab96a9b1): The master preserves Group and permits approved Community migration.

Required behavior: Keep Group/stokvel and Nonprofit independent until explicit evidence-supported migration. Preserve original history and scope.

Revision 29 source observation at 2187ba166dcc (blob 2c6af534924133913138586cb236fee6ab96a9b1): The prior cumulative Community profile is design-only; the pinned common Book and NPO paths provide compatibility behavior.

Proposed protected behavior: Present what was promised, received, restricted, available, and used separately with exact per-currency values. Neither a due pledge nor fund total means spendable bank cash. Expose donor identities only to authorized roles; hide restricted attachments and derived detail where permission is absent.

Retain canonical Book and legacy identity; a descriptor is not a grant. Preserve the profile-specific fixture and exact effects stated in the retained design.

For USD100 pledged, USD70 attributed and USD25 qualifying use, keep USD30 unfulfilled and USD45 restricted unused. The pledge does not move cash.

Donated or restricted goods can be held without releasing a restriction or proving accounting ownership. Carry exact instrument restrictions and independent custody evidence.

Reconciliation rule: A pledge, attributed contribution, purpose restriction and eligible use retain separate evidence and Book scope; legacy Group remains distinct.

# Integration

```text
approved profile descriptor, scoped facts and independent owner evidence
   ↓
community Book profile
   ↓
separate pledged, received, applied and restricted outputs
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

Protected representation: Preserve offline original intent IDs, redacted role-specific snapshots and immutable historical editions.

Use the declared versioned owner formats. Keep stable IDs, exact typed values and immutable evidence references; a projection is not a replacement for originals.

# Testing

File-specific proposed acceptance (NotRun): A synthetic USD100 pledge with USD70 independently received and USD25 approved use shows USD30 unfulfilled and USD45 restricted capacity; no money transfer or legacy Book conversion inferred. Historical cross-Book cases in [profile acceptance](../../../PROFILE-ACCEPTANCE.md): C01, C02, C03, BK73-03, BK73-07, all NotRun.

Proposed acceptance IDs NF01, NF03, NF07, NF08, NF11, NF14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Use the detailed acceptance and compatibility cases below. Observe owner state independently and include one realistic refusal. Proposed cases remain NotRun.

MC01 and EC02: require the exact restricted basis and missing-evidence condition; do not certify a final unrestricted report on a partial cut. These are implementation acceptance criteria, not new pass results.

ST13: changing an approved use after staging requires fresh authority; no hidden stock, funding or ledger effect. Proposed fixture; NotRun.

BK73-03 (NotRun): Choose explicit Community while an existing Group/stokvel still has records and members. Expected: Qualified Community creation is separate; original Group keeps tier, identity, history and current authorization until explicitly approved migration. BK73-07 (NotRun): Run all five legacy tiers on old client and receive missing, null, unknown and conflicting classification on the new path. Expected: Legacy ABI preserves exact supported values. New reader rejects or presents unresolved rather than silently defaulting any ambiguity to Personal.


---



---

## Community Book: restricted contributions and project oversight

**Proposed configurable collective recordkeeping, not proof of registered nonprofit status, statutory compliance or custody.** NPO contribution capabilities may be supplied by an eligible owner but neither legacy group nor nonprofit labels decide this mapping. Donation, pledge, receipt, restriction, project budget, spend and financial posting are distinct.

Fixture: donor pledges USD100 for an approved purpose, USD70 is independently received and attributed, and USD25 is separately authorized and evidenced as used for the eligible purpose. Restricted unused amount USD45; pledge still unfulfilled USD30. Neither figure is general cash, donor entitlement, or approval to release funds. No communication, transfer, filing or tax certification.

- **Inputs:** scoped Book/Fund, project/purpose revision, donor alias or approved anonymous treatment, PledgeId, external receipt and source digest, attribution ID, restriction and use IDs, exact currency and authorized effective times. Condition of custody/receipt comes from its owner, not a donation record alone.
- **Apply:** conserve receipt and pledge capacities independently; both fences must be authoritative. Hold out-of-purpose, duplicate, wrong currency or stale restriction cases. Restriction expiry routes to formal owner review, not unrestricted movement. Receipt without a pledge cannot invent one.
- **Budget:** commitment, actual qualified usage, available restricted capacity, verified bank receipt and journal posting are independent. Budget approval is not payment or permission to change a restriction. Signed corrections append and reference prior IDs.
- **Disclosure:** donor aliases, source docs and committee membership are purpose-limited. Publishing an acknowledgment, sending it or signing an audit conclusion needs separate owner evidence and authorization.

## Migration checkpoint

Preserve donor disclosure scope, restrictions and their effective revision, allocation basis, unresolved pledges and qualified use receipts. Never reconstruct restrictions from a balance alone. If the target cannot express the source restriction history, block write activation and preserve original read rights. Apply the [shared transition](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md) and verify cases MC01–MC03 in the [same acceptance suite](../../../PROFILE-ACCEPTANCE.md).

---

## Revision 12: exact replay checkpoint

**Fixture:** USD100 pledge, USD70 attributed, USD25 eligible use. Pledge, receipt attribution and restricted allocation are distinct. A stale restriction decision cannot authorize the USD25 use; keep USD45 restricted unused and USD30 unfulfilled only once qualifying evidence exists.

Use the [shared effect receipt and retry contract](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md) for implementation. Qualify this fixture with the owner store and current permissions after restart; check the explicit no-effect paths in the [profile acceptance suite](../../../PROFILE-ACCEPTANCE.md).

---

## Revision 13: display and export boundary

Keep restriction revisions and pledge versus receipt evidence separate. A public contribution total must not reveal a withheld donor by difference from another display. Meet the [shared report release contract](../../../../../domains/reporting/REPORTING-DESIGN.md) and the relevant [Book export qualification](../../../PROFILE-ACCEPTANCE.md).


### Revision 73: Book identity and authority evidence

Pinned source rust/crates/platform/books/BOOKS-DESIGN.md (blob 2c6af534924133913138586cb236fee6ab96a9b1): The master preserves Group and permits approved Community migration.

Proposed: Keep Group/stokvel and Nonprofit independent until explicit evidence-supported migration. Preserve original history and scope.

Acceptance: BK73-03 (NotRun): Choose explicit Community while an existing Group/stokvel still has records and members. Expected: Qualified Community creation is separate; original Group keeps tier, identity, history and current authorization until explicitly approved migration. BK73-07 (NotRun): Run all five legacy tiers on old client and receive missing, null, unknown and conflicting classification on the new path. Expected: Legacy ABI preserves exact supported values. New reader rejects or presents unresolved rather than silently defaulting any ambiguity to Personal.
