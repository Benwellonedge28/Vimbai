# Ownership

This file owns the design for authorized local personal record.

Pinned owner placement: [Books catalog](../../../BOOKS-DESIGN.md) line 457 names the personal directory. This design-only profile contract follows the existing Hustle catalog companion pattern; it creates no executable file or separate engine.

# Does not own

This file does not own managed services or analysis under Basic.

# Invariants

Revision 73 source evidence: Pinned source rust/crates/platform/books/BOOKS-DESIGN.md (blob 2c6af534924133913138586cb236fee6ab96a9b1): The pinned master preserves legacy personal; prior handoff distinguishes Basic features.

Required behavior: Require explicit Personal or valid legacy personal in appropriate mode. Missing classification cannot confer Personal or paid features.

Retain canonical Book and legacy identity; a descriptor is not a grant. Preserve the profile-specific fixture and exact effects stated in the retained design.

A qualified local commit of an offline USD18.00 expense is the success criterion for Personal Basic; capture must not require cloud storage or a paid analysis route.

Reconciliation rule: Personal Basic local record receipt and premium capability eligibility stay independent.

# Integration

```text
approved profile descriptor, scoped facts and independent owner evidence
   ↓
personal Book profile
   ↓
local raw records and scoped export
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

File-specific proposed acceptance (NotRun): A synthetic Personal Basic record with local USD18.00 and no cloud/paid capability result has one qualified local record, no managed transfer, and no paid analysis result. Historical cross-Book cases in [profile acceptance](../../../PROFILE-ACCEPTANCE.md): P01, BK73-01, BK73-07, all NotRun.

Use the detailed acceptance and compatibility cases below. Observe owner state independently and include one realistic refusal. Proposed cases remain NotRun.

MP01, MP02 and RP02: recover exact USD18.00 and original record after restart, and verify no upload, premium read, or empty-Book fallback. These are implementation acceptance criteria, not new pass results.

BK73-01 (NotRun): Choose explicit Personal, then create, reopen and restore through the qualified profile path. Expected: The same Book ID and Personal descriptor revision survive. Owner-only recordkeeping remains distinct from paid features. BK73-07 (NotRun): Run all five legacy tiers on old client and receive missing, null, unknown and conflicting classification on the new path. Expected: Legacy ABI preserves exact supported values. New reader rejects or presents unresolved rather than silently defaulting any ambiguity to Personal.


---



---

## Personal Book: local recordkeeping without entitlement or privacy drift

**Proposed scope.** Personal Basic is free essential local recordkeeping, no managed cloud/storage, budgeting or financial analysis. No default trial. A permitted raw read or user-authorized raw export is not premium analysis. Paid settings/terms remain separately approved; this design does not set prices or charge. Existing shipped behavior requires route-level comparison, not inference from profile labels.

Fixture: owner A enters a synthetic USD18.00 ordinary expense while offline in an eligible enrolled Personal Book. Exactly one local authorized record and original ID must survive reload; no upload, managed backup, posted journal, premium metric or Household projection. The user can see exact permitted record fields and can explicitly request a qualified local raw export. User ownership is distinct from a device continuing to have authority.

- **Inputs:** exact Book/owner and profile/capability revision, original scoped operation ID, permitted local facts, exact Common Money, admitted protected local storage and current local visibility policy. Unknown currency or malformed value fails safely; does not become zero.
- **Records and capabilities:** atomically persist scoped record and evidence of local commit. A second intentional equal amount is distinct; equivalent replay returns original, altered payload conflicts. A cloud route requires a separate eligible opt-in, not a default endpoint for failed local work. Leave historical records readable under authorized local scope after plan lapse; freeze further premium work if not entitled.
- **Isolation:** no sharing into an organization, Household, budgeting tool or financial analysis panel without approved separate capability and current scope. Authorized export must omit unrelated data and include represented coverage/basis.
- **Recovery:** missing or revoked key stops display/write; do not silently create a fresh empty Book or represent loss as an empty balance. Restored or replacement device receives write rights only after qualified handoff.

Acceptance gates P01–P05 in [the profile suite](../../../PROFILE-ACCEPTANCE.md). No pricing, charging, migration or new offline enrollment is activated by this ZIP.

## Migration checkpoint

Preserve the owner, local transaction and current disclosure state. A Basic replacement can use a separately authorized local restore but never converts local recovery into managed backup. Restore read-only before deciding writer authority. If the archive cannot be decrypted, report recovery blocked instead of initializing a blank Book. Apply the [shared transition](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md) and verify cases MP01–MP03 in the [same acceptance suite](../../../PROFILE-ACCEPTANCE.md).

---

## Revision 12: exact replay checkpoint

**Fixture:** Local, exact USD18 ordinary expense. The qualified local commit is the successful product effect. No network resend, cloud backup, posted journal or paid analysis is needed to recover the local record.

Use the [shared effect receipt and retry contract](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md) for implementation. Qualify this fixture with the owner store and current permissions after restart; check the explicit no-effect paths in the [profile acceptance suite](../../../PROFILE-ACCEPTANCE.md).

---

## Revision 13: display and export boundary

Personal Basic allows an authorized local raw projection or export, not premium analysis or managed delivery. Preserve exact permitted record fields and enforce current release rights. Meet the [shared report release contract](../../../../../domains/reporting/REPORTING-DESIGN.md) and the relevant [Book export qualification](../../../PROFILE-ACCEPTANCE.md).


### Revision 73: Book identity and authority evidence

Pinned source rust/crates/platform/books/BOOKS-DESIGN.md (blob 2c6af534924133913138586cb236fee6ab96a9b1): The pinned master preserves legacy personal; prior handoff distinguishes Basic features.

Proposed: Require explicit Personal or valid legacy personal in appropriate mode. Missing classification cannot confer Personal or paid features.

Acceptance: BK73-01 (NotRun): Choose explicit Personal, then create, reopen and restore through the qualified profile path. Expected: The same Book ID and Personal descriptor revision survive. Owner-only recordkeeping remains distinct from paid features. BK73-07 (NotRun): Run all five legacy tiers on old client and receive missing, null, unknown and conflicting classification on the new path. Expected: Legacy ABI preserves exact supported values. New reader rejects or presents unresolved rather than silently defaulting any ambiguity to Personal.
