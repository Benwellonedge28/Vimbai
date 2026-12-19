# Recovery

**Contract:** TRUST3-TN-22 · **Owner lane:** Tenancy · **Status:** Proposed; runtime verification NotRun.

**Source:** [48. Complete documentation architecture, line 1736](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1736). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Restore latest verified namespace snapshot then replay contiguous committed operations under an unpublished generation. Check scope, membership and association invariants before opening.

## Authority and compatibility

Tenancy supplies scoped membership, organisational facts and associations. It does not issue authentication proof, replace access policy, alter legal ownership, or post money.

Preserve exact scoped IDs and historical revisions across upgrades; ambiguous migration mappings remain inactive and cannot grant broader access.

## Failure and recovery contract

RecoveryEvidenceGap refuses readiness on a missing operation sequence or unreadable integrity record.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-TN-22-A1)

Restore snapshot during an interrupted suspension; active or suspended follows the recovered commit decision, never a mixed state.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.

## Replacement-device authority

### Ownership

Tenancy supplies current Book association, active role and membership scope for recovery admission. The [protected recovery membership path](../src/access.rs) is the pinned baseline for recovery preflight and returns evidence fences over Book and membership records.

### Does not own

Tenancy does not verify archive bytes, reissue credentials, choose a Book profile, install device keys, commit a journal or activate a storage writer. [Books recovery](../../books/docs/RECOVERY.md#replacement-device-recovery-and-book-identity) and [Offline Sync](../../offline-sync/docs/RECOVERY.md#replacement-device-reconciliation) consume but do not replace current access decisions.

### Invariants

- For an organisation-owned Book, protected recovery requires current, active membership in that organisation with security administration authority. The ordinary legacy Book-membership fallback remains unchanged, and is **not** accepted as protected recovery approval. For an unattached Book, use the eligible current Book membership and administration authority.
- Evaluate the request for the exact Book, acting subject, recovery operation, and replacement device. A grant attached to the original device or copied from the archive does not grant the replacement device any role. Restoring data does not un-revoke an old device.
- Preflight permits continued review, not activation. The activation owner must revalidate applicable Tenancy evidence and independent Security/device decisions at the effect boundary. A membership, role, association or Security decision change after preflight invalidates admission; stop without restoring the old grant.
- Even valid recovery admission is not permission to resubmit a queued journal. The applicable operation owner separately decides each open protected intent.

### Integration

~~~text
Books restore plan + authenticated current actor
   ↓
Tenancy protected recovery scope and membership preflight
   ↓
Security/device decision + activation owner fencing
~~~

### Scalability

No semantic limit is imposed on organisation or Book membership records. Resolve the exact subject and Book revision under a scoped read budget; a partial result may not broaden access.

### Determinism

Use current authoritative Book and membership evidence, not the restored snapshot. Evaluate the same explicit input versions under the same policy edition; changes require fresh preflight and effect admission.

### Resource safety

Use safe Rust and minimal scoped evidence. Do not expose raw membership records or private organisation metadata to a rejected caller. Ops diagnostics keep only permitted reason codes and correlation references.

### Errors

Represent missing evidence or callback uncertainty as pending, not permit. Distinguish authority revoked, stale preflight, wrong Book/cross-organisation and missing current authority internally while keeping the existing caller-visible denial compatibility.

### Serialization

The handoff references Book ID, association if present, acting subject, target device, recovery operation, current Book/membership fence references and decision edition. It is evidence for one scoped admission decision, not a bearer credential or durable grant.

### Testing

**Proposed; NotRun.** Restore a Book archive with an old active membership row after authoritative revocation; the old device remains revoked and the new device cannot write on archive evidence alone. For an organisation-owned Book with a still-active legacy Book row, verify that protected recovery is refused without altering the ordinary fallback. Revoke current authority between preflight and activation and verify there is no activation receipt or new writer.
