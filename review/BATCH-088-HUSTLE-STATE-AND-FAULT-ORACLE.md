# Batch 088: normative Hustle cross-layer state and fault oracle

Design only, NotRun. Scope is the USD12.34 first offline sale path, not all Vimbai workflows. This handoff resolves the boundary cases in [local capture](BATCH-085-OFFLINE-HUSTLE-HANDOFF.md), [server admission](BATCH-086-HUSTLE-ADMISSION-HANDOFF.md), and [restore/release](BATCH-087-HUSTLE-RELEASE-HANDOFF.md). Prior baseline behavior stays in place.

## Decision model

Track **four independent axes**, not one transition enum across all systems:

1. **Custody:** Absent, LocalDurable, RestoredReadOnly, Locked, or Quarantined. The local durable receipt proves only local survival. A current access decision controls what the app displays even when authorized evidence exists.
2. **Admission:** NotOffered, WaitingForCapability, WaitingForGrant, InFlight, Unknown, AcceptedDraft, or TerminalRejected. A malformed rejected attempt must not retroactively reject an existing matching acceptance. Conflict is the disposition of a conflicting attempt; it does not replace the accepted original.
3. **Accounting:** Disabled, NotRequested, PendingReview, PostingUnknown, PostedQualified, or Rejected. Only this axis may produce a posted label. Batch 085's W2 derives Disabled. The receipt in W3 must bind Book, approved posting ID, original draft lineage, exact amount and durable journal.
4. **Release/custody permissions:** Separate feature flags, read grants and writer fences determine which actions can execute now. Revocation never rewrites recorded facts; an unauthorized display must suppress them. An enrolled replacement device is a custodian, not the archived origin.

Use original key (tenant, Book, kind, operation ID). Persist local digest and separately versioned wire bytes/digest atomically before the first offer, linked to the immutable local snapshot. A new mapper cannot re-encode an already offered attempt. Preserve both digests through backup and migration. If current authority allows a retry after a timeout, retry only identical bytes and ID; a lookup miss is Unknown unless the authoritative cut covers the original operation and an explicit fence prevents earlier delayed commit. Only such proof can establish terminal no-effect. No network offer occurs from read-only restore without verified delegation for the original origin and current capability; keep locked or queued when unavailable.

Accounting evidence, current grants, archive keys and UI text are not interchangeable. Capture is USD 1234 minor units; a second separately intended USD 1234 sale has a different operation ID. A single supported W3 posting may use independently proved tender, chart and effective period. This wave does not initiate money movement, stock mutation, fiscal receipt issuance, or payment requests.

## Boundary oracle: mandatory later tests

The fixture is scope T1/B1/D1 generation 1, draft O1 USD1234, inert receipt R1 and optional independent posting receipt P1. The tests below are newly specified, not run. For each case capture the expected durable row count, original digests, visible status for authorized caller, and forbidden owner effects.

| ID | Event ordering | Expected result |
|---|---|---|
| H88-01 | Kill before local transaction commits | No draft and no dispatch intent; nothing promised durable. |
| H88-02 | Kill after local commit before UI response | One draft and one intent with original scope, cents and ID; LocalDurable, NotOffered. |
| H88-03 | Local save succeeds; peer lacks inert capability | WaitingForCapability; no payload leaves and no journal fallback. |
| H88-04 | Enrolled at capture, then revoked before offer | Locked or WaitingForGrant under local access policy; no outbound payload. |
| H88-05 | Offer begins, revocation wins server commit fence | No R1. Authorized terminal disposition only where covered; else Unknown. |
| H88-06 | Admission commits, then revocation wins receipt read | R1 persists. Response suppresses private facts; no new journal. |
| H88-07 | Admission commits, transport is lost | Lookup same O1/digest returns R1 when authorized; no second admission. |
| H88-08 | Timeout and replica misses receipt at incomplete cut | Unknown; no fresh ID or terminal rejection. |
| H88-09 | Timeout, owner proves no effect on fenced exact key | Terminal rejection/no-effect may be shown; no late earlier commit. |
| H88-10 | Same O1 replayed after mapper upgrade | Use stored wire bytes and mapping revision; obtain same R1. |
| H88-11 | Same O1 with altered amount | Conflicting attempt; original USD1234 and R1 unchanged. |
| H88-12 | Returned receipt matches amount but Book differs | No adoption, no overlay of private foreign receipt. |
| H88-13 | Receipt arrives, process dies before receipt adoption commit | Existing local O1 survives. Resume lookup/retry with original identity. |
| H88-14 | Book changes while response arrives | Valid original-Book receipt may persist under its scoped authority but cannot appear in the newly selected Book. |
| H88-15 | Restore includes original draft but no admission receipt | Read-only restored pending/Unknown; no auto-dispatch. |
| H88-16 | Restore includes R1, new device enrolled without delegated resume | Authorized archived view only; origin remains D1 generation 1; no upload. |
| H88-17 | W3 off, valid R1 arrives | AcceptedDraft plus AccountingDisabled; no Posted. |
| H88-18 | W3 posting is approved and durable P1 commits; reply lost | Resolve original separate posting key; show Posted only after matching receipt. |
| H88-19 | Restore sees receipt amount correct but approval lineage absent | Unverified financial state; never infer Posted from amount. |
| H88-20 | Rollback requested after later admitted drafts or posted effects | Fence writes; compatible read routing only after preserved post-cut receipts qualify. Otherwise hold/roll forward. |
