# OWNERSHIP

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md), §57. Does not replace the master or qualify runtime behavior.

## Ownership and behavior

Books supplies owner and affiliation references; Tenancy owns organisation and membership. Bind exact Book revision, organisation and authorized ownership transition under the controlling one-organisation policy.

## Acceptance and stop condition

Collection membership grants neither ownership nor permission. A second organisation attachment or unqualified detachment leaves prior authority intact.


## Book owner and organisational affiliation are distinct

### Ownership

This file owns Books-side verified identity and affiliation references.

### Does not own

This file does not own tenant membership, inherited capability or moving a Book at label match.

### Invariants

A Book may have stable owner and separately current organisation affiliation. Preserve former affiliation history when authorised detachment occurs. Two same-named owners or organisations cannot substitute scoped identities. Affiliation enables lookup by authority but grants nothing; an unverified detach must not remove prior qualified affiliation.

### Integration

~~~text
Books ownership evidence and Tenancy affiliation decisions
   ↓
Book owner and organisational affiliation are distinct
   ↓
Book directory and scoped authorization lookup
~~~

### Scalability

Maintain scoped indexes and bounded historical queries without treating collection membership as authority.

### Determinism

Use opaque stable IDs and effective revision, not display name or order.

### Resource safety

Disclose only currently authorized records and use conditional updates on affiliation changes.

### Errors

AffiliationConflict, OwnerEvidenceUnavailable, ScopedBookNotFound.

### Serialization

Book, owner and affiliation IDs, effective revision and separate decision references.

### Testing

**Proposed; NotRun.** Two tenants share a Book title. A detached pending transition cannot expose either record to the other tenant or erase previous affiliation.
