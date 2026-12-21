# Tenancy integration

**Contract:** TRUST3-BK-06 · **Owner lane:** Books · **Status:** Proposed; runtime verification NotRun.

**Source:** [57. Documentation architecture, line 1908](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md#L1908). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Submit Book and organisation references, require current association and membership evidence and independently check permission before use.

## Authority and compatibility

Books owns Book identity, lifecycle and metadata. Tenancy, Security, Documents and Ledger Core retain their authorities. The Hustle profile is declarative and non-custodial, never a second ledger.

Retain all named Book profiles and their legacy aliases; keep encrypted artefact interpretation versioned. No change to the carried-forward Books master.

## Failure and recovery contract

TenancyScopeMismatch; no access or affiliation write.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-BK-06-A1)

Org A membership cannot open Org B Book with the same name, and cached membership cannot replace revoked proof.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/books/docs/TENANCY_INTEGRATION.md:13](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/docs/TENANCY_INTEGRATION.md#L13).

Observed source: Pinned owner-local contract separates Books descriptor ownership from Tenancy, Security, Documents and Ledger Core authorities.

Required boundary: Association and membership observation references remain independently identifiable with their own source editions; reading a Book integration report neither creates an affiliation nor establishes authorization.

**File-specific proposed acceptance (NotRun):** Two synthetic Books share a display label and one references organisation O while the other records independent ownership. View retains their distinct identities and separate association-source references, and records unresolved evidence without inferring access or affiliation changes.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the Book-to-Tenancy interface and membership cutover. The original design below is preserved from the repository.

## Does not own

This file does not own upstream sources, grant issuance, journal durability, or independent settlement.

## Invariants

Revision 45 source observation at 2187ba166dcc (blob 6978596991f04e820d27c217adbec215c61c6d4c): Books documents a distinct Tenancy integration contract.

Proposed protected behavior: Bind association and membership revisions at operation admission; migration rollback cannot reintroduce qualified fallback.

Revision 21, source observation at 2187ba166dcc (Git blob 6978596991f04e820d27c217adbec215c61c6d4c): The pinned Book integration design names Tenancy boundaries; legacy routing and protected admission differ in the implementation.

Proposed protected behavior: Book lifecycle requests associate or succeed a Book via Tenancy, never direct metadata shortcuts. An independent-to-associated commit advances a Book authority generation; each pending write must re-admit under current scope. Historical memberships remain audit history and are not fallback grants.

Preserve existing behavior and public names unless separate migration evidence qualifies a change.

## Integration

```text
scoped owner evidence
   ↓
rust/crates/platform/books/docs/TENANCY_INTEGRATION.md
   ↓
authorized consumer
```

## Scalability

No semantic limit is imposed on eligible records or exact quantity precision. Bound working sets by explicit per-scope budgets.

## Determinism

Freeze policy and evidence versions; order scoped effects by stable identity.

## Resource safety

Use Safe Rust and native concurrency in the implementation. Do not keep database locks during external lookups.

## Errors

Refusal, stale revision, conflict and unknown outcome have separate meanings.

## Serialization

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

Protected representation: Encode old/new authority type, Book ID, expected revision and successful commit locator. A missing authority record is blocked rather than independent.

Keep typed scope, exact values and immutable evidence identifiers.

## Testing

Proposed acceptance IDs TA01, TA02, TA03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs BT01, BT02, BT05, BT07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Keep compatibility tests passing. Proposed cases are NotRun.


---
