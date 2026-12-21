# Ownership

This file owns the design for legal-entity Book and group report eligibility.

Pinned owner placement: [Books catalog](../../../BOOKS-DESIGN.md) line 463 names the company directory. This design-only profile contract follows the existing Hustle catalog companion pattern; it creates no executable file or separate engine.

# Does not own

This file does not own cross-entity grants, group posting or implied settlement.

# Invariants

Revision 73 source evidence: Pinned source rust/crates/platform/books/BOOKS-DESIGN.md (blob 2c6af534924133913138586cb236fee6ab96a9b1): The master prohibits automatic Business-to-Company conversion.

Required behavior: Require explicit Company and verified entity scope; separate company must not inherit assets, debts, data or permissions automatically.

Revision 34 source observation at 2187ba166dcc (blob 2c6af534924133913138586cb236fee6ab96a9b1): The prior Company profile is a design contract, while the pinned Books and Equity implementations supply compatibility behavior.

Proposed protected behavior: Show governance authority, record-date register, declared liability and externally applied payment independently. A Company Book writer is not automatically a shareholder; a shareholder is not automatically entitled to read all Books.

Retain canonical Book and legacy identity; a descriptor is not a grant. Preserve the profile-specific fixture and exact effects stated in the retained design.

Two USD100 member obligations become USD60 each only after independent USD40 applications. A shared controller or matching totals does not confer other member rights.

Work from a separate statement, obligation and settlement application per member Book; consolidation is not a shortcut for cross-entity matching.

Custody, ownership and financial recognition are distinct across warehouses or companies. Internal group visibility is not an owning entity transfer.

Reconciliation rule: A distinct company retains separate entity and Book scope; group reporting does not merge member records or infer settlement.

# Integration

```text
approved profile descriptor, scoped facts and independent owner evidence
   ↓
company Book profile
   ↓
independently qualified member balances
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

Protected representation: Use holder IDs under approved access separate from membership roles; preserve independently verified rights and posting receipts.

Use the declared versioned owner formats. Keep stable IDs, exact typed values and immutable evidence references; a projection is not a replacement for originals.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic companies share one representative but have distinct Book IDs. One member has an independently applied USD40 observation against USD100; show its USD60 open balance, other member unresolved, no inherited grants. Historical cross-Book cases in [profile acceptance](../../../PROFILE-ACCEPTANCE.md): Y01, Y02, Y03, BK73-06, BK73-14, all NotRun.

Proposed acceptance IDs EQ04, EQ06, EQ08, EQ11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Use the detailed acceptance and compatibility cases below. Observe owner state independently and include one realistic refusal. Proposed cases remain NotRun.

MY01 and RY01: assert Company A balances USD60 and Company B USD100 until the second authoritative application; group remains incomplete. These are implementation acceptance criteria, not new pass results.

BK05 and BK17: one Book application cannot qualify both member balances. Proposed fixture; NotRun.

ST10 and ST11: only 4 of 5 delivered units become saleable if one is quarantined, and consignment stock remains supplier-owned. Proposed fixture; NotRun.

BK73-06 (NotRun): Choose explicit Company while a Business record may be a separate legal entity. Expected: Qualified Company Book requires explicit entity scope. No automatic Business conversion or migration of debts, stock or permissions. BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.


---



---

## Company Book: entity identity, independent scopes and group reporting

**Proposed profile, not legal opinion, company registration or authorization to consolidate or transfer.** Onboard verified distinct entity and authorized representative with separate economic subject, exact Book and scope. The same human acting for two books does not merge their governance, journals, keys, entitlements or balances. An approved organisation association or Book profile is not proof of group control.

Fixture: Company Book A has USD100 recognized AR and Company Book B has reciprocal USD100 AP. A USD40 settlement is independently verified and applied by each eligible owner. Until both applications, show the real independently observed amounts and any in-transit/unmatched state. Once both verify, each eligible open balance is USD60. A group-only projection may eliminate matched eligible amounts under separately approved perimeter and policy; it does not mutate either member ledger. Matching nominal amount alone is insufficient without currency, opposite direction/roles, common lineage and comparable cuts.

- **Onboarding and accounting:** distinct company opens its own Book under enrolled current authority; do not import Hustle or Sole Trader obligations, stock, cash or authorizations. Draft opening balances require proof and separate Accounting recognition. Fiscal period closure, reporting and audit have separate approved controls.
- **Group reads:** stable group perimeter and effective revisions, entity-specific source watermarks plus field-level view grants across member scopes, verified exact currency/rate proof where applicable, and independent ledger receipts. Current group membership or equivalent amount never substitutes for authorized member evidence. Do not borrow savings-group membership for consolidation.
- **Write isolation:** write only within affected Book with current protected scope and atomic owner receipt. An intercompany observation or group elimination cannot post either member’s obligation, confirm independent settlement or initiate an external transfer. Missing one side's proof remains unresolved.

## Migration checkpoint

Verify each legal Book independently. Preserve each member’s original settlement/application evidence and use current rights for group projections. A valid member restore cannot qualify another member’s data, group publication, or writer privilege. Apply the [shared transition](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md) and verify cases MY01–MY03 in the [same acceptance suite](../../../PROFILE-ACCEPTANCE.md).

---

## Revision 12: exact replay checkpoint

**Fixture:** Reciprocal USD100 member balances and USD40 external settlement. Each Company Book applies its own USD40 evidence independently; each reaches USD60 only after its application. Group elimination is analytical and cannot change either member ledger.

Use the [shared effect receipt and retry contract](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md) for implementation. Qualify this fixture with the owner store and current permissions after restart; check the explicit no-effect paths in the [profile acceptance suite](../../../PROFILE-ACCEPTANCE.md).

---

## Revision 13: display and export boundary

A group report needs independent authorized member cuts and matching perimeters; incomplete membership or source evidence blocks complete publication, even when totals match. Meet the [shared report release contract](../../../../../domains/reporting/REPORTING-DESIGN.md) and the relevant [Book export qualification](../../../PROFILE-ACCEPTANCE.md).


### Revision 73: Book identity and authority evidence

Pinned source rust/crates/platform/books/BOOKS-DESIGN.md (blob 2c6af534924133913138586cb236fee6ab96a9b1): The master prohibits automatic Business-to-Company conversion.

Proposed: Require explicit Company and verified entity scope; separate company must not inherit assets, debts, data or permissions automatically.

Acceptance: BK73-06 (NotRun): Choose explicit Company while a Business record may be a separate legal entity. Expected: Qualified Company Book requires explicit entity scope. No automatic Business conversion or migration of debts, stock or permissions. BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.
