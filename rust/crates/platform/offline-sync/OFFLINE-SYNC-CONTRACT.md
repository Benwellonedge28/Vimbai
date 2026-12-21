# OFFLINE SYNC CONTRACT

**Contract:** TRUST5-111 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 377](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L377).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Establish scoped protocol admission, immutable custody, verified per-stage progress and original-identity recovery. Domain owners decide effects; current revocation gates continuation. Historical receipt is not Applied.

## Boundary

Offline Sync owns staging and progress; domain owners confirm protected or financial effects.

## Failure

SyncAuthorityUnqualified blocks effect and uncertain results use original attempt resolution.

## Acceptance fixture TRUST5-111-A1

Interrupt before stage, after receipt and after effect; verify zero, pending and one confirmed effect cases independently.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns the design for offline transport, replay and reconciliation contracts.

# Does not own

This file does not own membership, domain or financial effect authority.

# Invariants

Observed pinned source `rust/crates/platform/offline-sync/src/lib.rs:11` (`pub mod sync;`): The synchronization facade declares sync separately from conflict handling.

Revision 66 source evidence: Pinned source rust/crates/platform/offline-sync/OFFLINE-SYNC-CONTRACT.md (blob 98757e6c3d234623225cdd6830780dcd2f5eb4ee): The repository carries a separate Offline Sync design and contract alongside the compiled sync and conflict files.

Required behavior: Record the exact producer receipt required per stage and reject committed financial labels when only sync evidence exists.

Revision 49 source observation at 2187ba166dcc (blob 98757e6c3d234623225cdd6830780dcd2f5eb4ee): The contract is separate from legacy five-tier sync implementation.

Proposed protected behavior: Negotiate profile capabilities explicitly; do not infer Book writer scope or eligibility from tier.

Current scope and qualified owner evidence are required before protected effects. History and independent authorities are not replaced by descriptive statuses.

Reconciliation rule: Contract evidence distinguishes record metadata retrieved, independent conflict observations and verified owner-applied outcome, with each original edition reference preserved.

# Integration

```text
scoped operation and immutable local request
   ↓
offline synchronization
   ↓
inert admission and authorized effect owners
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

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Use the declared versioned owner formats. Keep stable IDs, exact typed values and immutable evidence references; a projection is not a replacement for originals.

# Testing

File-specific proposed acceptance (NotRun): Mock pull metadata available for record E1 with no conflict resolution or application result; report metadata and independently unresolved conflict/application states.

Proposed acceptance IDs OF01, OF05, OF06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Use the detailed acceptance and compatibility cases below. Observe owner state independently and include one realistic refusal. Proposed cases remain NotRun.

DBX01 (NotRun): Commit succeeds, then response is lost. Expected: Recover original receipt and one posting. Failed authoritative lookup keeps OutcomeUnknown; no second posting. DBX13 (NotRun): Deliver durable receive evidence for sequences 1 and 3, with no verified/application evidence for 2. Expected: Received contiguous progress is 1; preserve explicit gap. No applied or reconciled progress is inferred.


---

[Original pinned companion retained verbatim above.]

---

# Offline operation and legacy compatibility

## Legacy boundary: exact tokens are not aliases for six profiles

Pinned SyncBook creation accepts personal, household, group, business and nonprofit; those stored values do not establish expanded capabilities or owning entity type. Preserve the five create inputs, stored values and exact compatibility behavior. Do not map group/nonprofit to Community, or business to Hustle, Sole Trader or Company just by wording. Qualify Book-by-Book alternatives by owner evidence, stable ID, eligibility, permission, supported reader/writer and known wire contract. Unknown mapping is Held, with original records still readable when authorized. No data rewrite or deployment edit in this packet.

For the current pilot pre-enroll a qualified Book through existing authorization. If the engine is unreachable, the existing create-Book error stays unchanged. Offer v1 inert handling only where there is a designated scope and route, explicit adapter capability and independent current admission. Personal Basic stays local under its policy, not as a fallback to an arbitrary offline provider. Merchant, household, donor and entity scopes remain independent across all Books.

## Thin vertical slice and proof

| Gate | Implementation decision | Evidence and stop condition |
|---|---|---|
| W1 scoped local capture | Preserve original operation key, exact amount, immutable payload/digest and pending dispatch intent in one qualified encrypted local transaction. One intentional action gets one ID; same amount does not establish identity. | Cold-stop before commit leaves no durable item; after commit and before reply recovers exactly once. Missing key or scope locks; do not open another Book or substitute a new key. |
| W2 wire freeze | Pin original Book, source operation key, deterministic mapping version, stored wire bytes and digest before first offer. New mapper cannot rewrite an in-flight operation. | Exact original bytes on retry; unknown adapter or revoked rights sends no payload. |
| W2 inert receipt | No financial/delivery fallback. Recheck capability, current Scope/Tenancy, principal, device generation and revocation at the peer's effect boundary. Commit inert draft and owner receipt together under a uniqueness fence. | Equivalent replay yields original; changed payload conflicts. Lost response looks up same key; missing at incomplete cut is Unknown, not no-effect. |
| W2 projection | Match scope, kind, original operation/digest and current permission independently. Keep local durable, inert accepted, and verified posted statuses distinct. | Late response cannot change another Book's projection. No “Posted” on an inert receipt or HTTP success. |

Hustle W1 fixture: USD12.34 in an already enrolled Book and exact 1234 local minor units, T1/B1/D1, generation 1 and operation O1. No automatic stock, transfer, fiscal receipt or posting. Keep parsing and baseline flow from the pinned [offline pilot](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/review/BATCH-085-OFFLINE-HUSTLE-HANDOFF.md). For v1 wire encoding, preserve the exact pinned [nine-field framing and golden digest](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/review/BATCH-086-HUSTLE-ADMISSION-HANDOFF.md), not an invented schema or the existing protected journal API.

## Activation, recovery and growth

Restore matching actual archive bytes and read back stable IDs, cut, pending attempts and receipts in isolation. Restored access is read-only unless an explicit separate writer handoff advances generation and fences the old device. A permitted new writer is not authority to retransmit an old-origin payload. No silent rollback after a committed target effect: stop writes and verify compatible readers or roll forward using original owner observations. Preserve financial and personal evidence under current disclosure rules.

A profile revision keeps the same verified owner, Book and original operations. A different company/owner starts a separate Book; no automatic stock, debt, permissions or active writer transfer. Do not use association or entitlement changes to change ownership.

## Migration and recovery: one transition, explicit proof

These are proposed interfaces, not repository symbols. Use Safe Rust with native transactions and concurrency. Books owns descriptor eligibility; Tenancy owns scope; Access Control and Security provide current authorization; the existing store owns durable migration state and fencing. Ledger, Accounting and each domain remain authoritative for their original effects.

**Classify before acting.** A descriptor revision retains the same owner, Book ID and writer authority. A same-Book device or store recovery retains owner and Book ID but starts read-only. A different owner requires a separately opened Book and its own authorization. An explicitly permitted export or read-only reference does not transfer operational balances, stock, grants, debts or existing writers. Do not use protected-Book detachment or legacy tier aliases to reassign ownership.

**Input and retry contract.** Bind a scoped migration ID to kind, source and target Book/owner identities, source cut, reader/writer build and schema revisions, descriptor revisions, policy revision, expected writer generation and the exact admitted record classes. Materialize a canonical plan with an immutable digest; treat same ID and different plan as a typed Conflict. Return a scoped checkpoint or typed Held, Conflict or Unknown. A lost reply requires lookup using the original key and does not imply failure. Compare-and-set each durable state; recheck current authorization at its protected effect boundary. No process-local lock may substitute for store enforcement across writers.

| State | Required evidence | On stop or restart |
|---|---|---|
| Planned | Authoritative owner/scope and explicitly approved descriptor or archive scope; expected schema and eligible backend. | Unrecognized scope, mapping or stale approval is Held without writes. |
| Captured | Store proves consistent cut with inventory of stable IDs, original operations and owner receipts. Materialize a final checkpoint or quiesce before comparison. | If multiple stores cannot produce a jointly consistent cut, stop. Keep the source authoritative. |
| RestoredReadOnly | Exact archive bytes and inventory verified; authenticated scoped restore into isolation with dispatch and posting disabled. | Mismatch leaves original intact; incomplete copy becomes a resumable checkpoint, never a successful restore. |
| Verified | Independent reader compares Book ID, exact typed values, source IDs/digests, issued document revisions, owner receipts and unresolved operation state at that cut. | Reject missing, extra or remapped records; matching counts and totals are insufficient. |
| Activated | Descriptor-only change uses expected revision. Writer handoff is separate: atomically advances the authoritative generation and rejects stale writers at every effect boundary. | If any writer bypasses the fence or the old generation cannot be fenced, remain read-only. Do not automatically replay an old-origin Unknown request. |
| Closed | Record durable owner receipts, final cut, retained history and authorized writer state for current audit scope. | After committed target effects, stop affected writers on error. Serve only proven compatible reads, or roll forward. A schema downgrade is not an undo for business effects. |

**Compare without changing meaning.** Check exact currency, units and basis separately; compare immutable original bytes by digest and normalized state by an authorized reader. Distinguish zero, null, missing, withheld and incomplete. Never emit unauthorized raw evidence or identifiers in summaries. Stream in deterministic order under a resource budget; exhausted time, storage or memory leaves the result incomplete, never truncated-and-certified.

**Compatibility fence.** The pinned database planner maps a negative schema version to the initialization plan, defaults unknown schema-mode settings to Apply and rejects versions above known steps. Preserve legacy entry-point behavior; the protected coordinator must explicitly authorize schema mode and establish actual schema identity before admitting Apply. The legacy backup checksum identifies backup metadata, not verified archive bytes or a completed restore. The existing offline tier allowlist is not an identity or eligibility registry. See [source reconciliation](../books/BOOKS-DESIGN.md#revision-11-profile-reconciliation) and [acceptance](../books/PROFILE-ACCEPTANCE.md).

---

## Revision 12: effect receipts and safe retries

[Legacy server push](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/offline-sync/src/sync.rs#L691) counts a repeated entry ID as already stored without qualifying equality of its payload. In [legacy Flutter sync](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/books/data/book_sync_service.dart#L978), a successful push clears the batch pending flag and applies the returned book sequence; the pull reconciles individual sequences later. Preserve both legacy behaviors on their existing routes. Do not promote their batch result, sequence, last-write-wins claim, or local saved state into proof of protected admission, exact replay, settlement or ledger posting.

**Inputs and records.** Design fields below are logical shapes, not shipped API symbols. Before the first offer, persist the original scoped operation key, canonical immutable payload/digest, adapter/version, original writer generation and explicit intended effect. Derive current tenant, Book, principal and effect scope from authoritative server context. Bind a fresh current authorization decision to each effect at its owner boundary. Include effect kind and exact immutable input in the digest; exclude retry counters, trace IDs and current access tokens. Preserve the existing canonical wire recipe for any qualified protocol, rather than re-encoding on retry. Local rows must distinguish raw capture from durable protected proof and retain exact typed precision; capture storage without a qualified encryption key cannot offer a protected local success.

| Evidence state | Owner and transition | Forbidden inference |
|---|---|---|
| LocallySaved | Local store atomically writes the original bytes, stable key and deferred intent, if any. | Registered device, uploaded draft or journal. |
| AdmissionUnknown | Client sent or may have sent original operation, but lacks an owner receipt. Resolve by that key under current authorized read. | Rejected, new operation, or retry with rewritten fields. |
| DraftAccepted | Draft owner atomically commits inert draft and its scoped receipt with a uniqueness fence. Lookup returns same result for same digest, only to current permitted reader. | Posting, stock issuance, repayment application, communicated document or physical movement. |
| RefusedNoEffect | Pre-admission refusal from qualified owner or complete owner lookup proving no effect at the applicable cut. Existing earlier effects on a different step remain. | Equating any HTTP failure or incomplete lookup to denial. |
| OwnerApplied | Named domain commits its distinct command outcome and original source lineage. Repeated domain application uses its own stable effect key. | Treating application of receipt/obligation as a ledger or bank effect. |
| LedgerPosted | Independent scoped ledger receipt for the exact approved financial request. It must commit with journal/evidence, not with local or transport flags alone. | Cross-scope disclosure or settlement by Vimbai. |

A state belongs to an operation step, not the whole workflow. A refused post does not erase a saved draft. A read denied after revocation does not negate the previously committed effect. Persist distinct observations rather than lowering a proven effect to a weaker status when display permission changes.

**Concurrency and replay.** The receiving store enforces one durable outcome for each scoped effect key. Equivalent attempts converge to one result; altered digest conflicts with no mutation. Where the same approved source intent can arrive under a fresh transport key, the effect owner's unique business relationship (for example one authorized application of an external receipt allocation) is a separate invariant. If a write or reply is lost, check the authoritative owner before deciding whether an authorized equivalent retry is safe. Reject stale writer generation at the effect boundary. After a read-only restore, do not retransmit queued operations just because the replacement can read them. No fallback to the legacy batch route or protected journal endpoint. Frontends must correlate original Book, origin, key, immutable digest and event/effect kind before changing the projection. UI liveness is not evidence of durable financial success.

**Release order.** First qualify local persistence and replay, then one inert admission route, then each domain application and finally optional financial posting. Use read-only shadow comparison without publishing or delivering shadow effects. A failed qualification disables only the new capability, preserving authorized legacy readers and durable originals. Use [profile acceptance](../books/PROFILE-ACCEPTANCE.md) and [accounting evidence](../../domains/accounting/ACCOUNTING-CONTRACT.md).


### Revision 66: Recovery evidence

Pinned source rust/crates/platform/offline-sync/OFFLINE-SYNC-CONTRACT.md (blob 98757e6c3d234623225cdd6830780dcd2f5eb4ee): The repository carries a separate Offline Sync design and contract alongside the compiled sync and conflict files.

Proposed: Record the exact producer receipt required per stage and reject committed financial labels when only sync evidence exists.

Acceptance: DBX01 (NotRun): Commit succeeds, then response is lost. Expected: Recover original receipt and one posting. Failed authoritative lookup keeps OutcomeUnknown; no second posting. DBX13 (NotRun): Deliver durable receive evidence for sequences 1 and 3, with no verified/application evidence for 2. Expected: Received contiguous progress is 1; preserve explicit gap. No applied or reconciled progress is inferred.
