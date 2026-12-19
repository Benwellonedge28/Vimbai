# Recovery

**Contract:** TRUST3-BK-16 · **Owner lane:** Books · **Status:** Proposed; runtime verification NotRun.

**Source:** [57. Documentation architecture, line 1923](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md#L1923). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Resolve verified backup and authority, restore into isolation and check all required parts before reactivation.

## Authority and compatibility

Books owns Book identity, lifecycle and metadata. Tenancy, Security, Documents and Ledger Core retain their authorities. The Hustle profile is declarative and non-custodial, never a second ledger.

Retain all named Book profiles and their legacy aliases; keep encrypted artefact interpretation versioned. No change to the carried-forward Books master.

## Failure and recovery contract

RecoveryProofIncomplete blocks active registry swap.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-BK-16-A1)

Newer backup lacks required chunk; old qualified state is unchanged and fallback requires independent authorization.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.

## Replacement-device recovery and Book identity

### Ownership

Books owns the Book identity, profile reference, isolated registry target and the publication decision for a verified restore plan. This addition specializes the [Book restoration modes](RESTORATION.md) for replacing a device. It does not change their existing full, selective or independent-copy semantics.

### Does not own

Backup byte verification and the durable single-writer fence stay with their storage owners. [Tenancy](../../tenancy/docs/RECOVERY.md#replacement-device-authority) provides current scope evidence. [Offline Sync](../../offline-sync/docs/RECOVERY.md#replacement-device-reconciliation) owns pending-queue recovery. Security and Ledger Services own protected admission and financial commitment evidence.

### Invariants

- Recovery of the same Book preserves `book_id`, its authorised organisation association, original cut, later authoritative history, and the persisted profile identity. A replacement device has a **new device identity**. An explicitly authorised independent copy has a different Book identity and cannot inherit source grants or pending effects.
- Preserve Personal, Household, Community, Hustle, Sole Trader and Company, as well as existing legacy tier and alias history. Keep the persisted wire tier separately from the reviewed profile mapping. In particular, do not infer Company or Sole Trader from legacy Business, or silently relabel Group, Nonprofit or any unknown value. An unresolved mapping allows only otherwise-authorised historical inspection; it blocks qualified publication.
- Distinguish `Staged` (parts retained, no runtime visibility), `VerifiedReadOnly` (complete and as-of, readable only by a currently authorised reader), `ActivationPending` (approval or fence not yet proven), and `Active` (durable activation receipt at current generation). A verification receipt cannot authorize writes. The previously active registry stays unchanged until the activation owner positively establishes the new state.
- Publishing a restored Book does not rerun financial entries, automatically replay the queue or import old device credentials. A Book restored from an earlier cut must not overwrite newer committed data.

### Integration

~~~text
Authorized restore request + verified archive and current history
   ↓
Books restore plan and isolated registry target
   ↓
Independent Tenancy/Security approval + storage fence + Offline Sync reconciliation
~~~

Stage and verify first; compare original cut with current owner history; reconcile blockers; then separately request fenced activation. If a publish reply is lost, resolve the **original activation operation** and current writer before presenting any device as active. No competing activation while its outcome is unknown.

### Scalability

No semantic limit is imposed on legitimate Books, history or pending records. Stage streaming, checkpointed components under configured budgets; an incomplete component is visible as incomplete, not omitted from a verified restore.

### Determinism

Pin Book ID, source cut, profile/mapping edition, exact required components and target device ID. The same plan may resume at its verified checkpoint; changed inputs require a new reviewed plan rather than modifying the old one.

### Resource safety

Use safe Rust and isolated staging. Release unused staging material only under authorised retention; preserve unresolved-effect evidence. Do not derive current authority from archived credentials, membership rows, or cached permissions.

### Errors

`RecoveryProofIncomplete` leaves the previously active Book unchanged. `ProfileMappingUnresolved` preserves historical identity without qualifying activation. `NewerHistoryUnresolved` and `ActivationOutcomeUnknown` block publication and further competing writer admission.

### Serialization

The logical restore plan contains Book ID, source cut, archive verification reference, legacy tier, profile/mapping edition if qualified, target device ID, restore operation ID, and separate authority/activation receipt references. An absent receipt means no proof; it must not deserialize as success. Do not embed private keys or raw authorisation documents.

### Testing

**Proposed; NotRun.** Verify all six profiles plus Group, Business and Nonprofit legacy fixtures. With an old archive and a later committed entry, expect the same Book identity, read-only staged history and no overwrite of the later entry. Verify one missing required component changes neither the active registry nor another Book. Capture the actual read-only and subsequent activation status, including the activation owner's independent evidence.
