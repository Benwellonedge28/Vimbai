# organisation.rs

**Contract:** TRUST5-120 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/src/organisation.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Represent organisation identifiers and relationships with identity and revision separated from name; verify ancestry and scope before mutating links.

## Boundary

Tenancy owns scoped lifecycle and membership, not access policy or legal/economic ownership.

## Failure

OrganisationLinkInvalid refuses cyclic or foreign-scope insertions without mutation.

## Acceptance fixture TRUST5-120-A1

Race A-under-B against B-under-A and verify at most one valid parent edge.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 105 readiness rider: Preserve ownership and role distinctions

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `b3bdfa0d0412ef31ab5d9914d82a2413de7ee91b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Tenancy owns organizations and affiliation.

**Typed input and preconditions:** Scoped OrganizationIds, BookId, stable membership/ownership edges, ExpectedEpoch and conflicting aliases..

**Required result:** Retain original ownership and independent role/state per organization; require explicit resolving entry for contradictory ownership before activation.

**Failure/no-effect boundary:** Never auto-merge by ownership-like label, slug or normalized display name.

**Acceptance cases (NotRun):**

- B105-15-A: Actor admin in O1 and member in O2 retains both distinct states.
- B105-15-B: Duplicate display slugs survive without union; competing ownership edges block target activation.


## Organisation attachment with expected predecessor and recoverable result

### Ownership

This file owns authorised affiliation transition on the Tenancy side.

### Does not own

This file does not own transferring Book ownership, remapping grants or admitting accounting effects.

### Invariants

Legacy attach checks administrator and Book owner then changes organisation ID. Qualified attach verifies both decisions at one expected predecessor and does not overwrite another affiliation. Detach verifies the expected relationship and never creates new grants. Original operation lookup recovers an unknown response; competing changes cannot both win.

### Integration

~~~text
Organisation administrator evidence and current Book owner consent
   ↓
Organisation attachment with expected predecessor and recoverable result
   ↓
Books affiliation history and in-scope readers
~~~

### Scalability

Resumable per-Book transitions, preserving multi-tenant isolation across batch requests.

### Determinism

Pin previous and proposed organisation IDs, ownership revision and operation identity.

### Resource safety

Guard concurrent changes and keep state unchanged on unresolved source or approval.

### Errors

AffiliationConflict, StaleRevision, UnverifiedConsent.

### Serialization

Scoped Book and organisation IDs, old/new revision, authorization links and original receipt.

### Testing

**Proposed; NotRun.** Attach commits and reply drops; lookup yields one relationship. Concurrent attach to a different organisation cannot silently supersede it.
