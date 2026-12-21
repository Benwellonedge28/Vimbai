# Book types

**Contract:** TRUST3-BK-04 · **Owner lane:** Books · **Status:** Proposed; runtime verification NotRun.

**Source:** [57. Documentation architecture, line 1903](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md#L1903). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Resolve configured type through versioned registry and validate profile and template compatibility. Return descriptor, not permission. Treat Hustle as a profile, not a legal entity type.

## Authority and compatibility

Books owns Book identity, lifecycle and metadata. Tenancy, Security, Documents and Ledger Core retain their authorities. The Hustle profile is declarative and non-custodial, never a second ledger.

Retain all named Book profiles and their legacy aliases; keep encrypted artefact interpretation versioned. No change to the carried-forward Books master.

## Failure and recovery contract

UnknownBookType; no catalog default.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-BK-04-A1)

A registered custom descriptor resolves; unknown legacy type is not mapped to Personal.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Six independent launch-profile identities

### Ownership

This file owns profile resolution for Personal, Household, Community, Hustle, Sole Trader and Company.

### Does not own

This file does not own legal entity determination, member grants or paid entitlement.

### Invariants

Create versioned canonical IDs for all six profiles. Preserve legacy Group and Nonprofit records with original identities. Legacy Business without source evidence stays unresolved, not Company or Sole Trader by default. Hustle retains distinct obligations and intended workflows but does not create a new ledger.

### Integration

~~~text
Legacy Book and versioned profile catalogue
   ↓
Six independent launch-profile identities
   ↓
Books chooser and provisioning
~~~

### Scalability

Profile extensions may be registered without changing the meaning of existing IDs or their position in a list.

### Determinism

Resolve by stable ID and evidence edition, never name or menu order.

### Resource safety

Preserve isolated unresolved records, reject unsupported migration without deleting history.

### Errors

ProfileUnknown, AliasAmbiguous, UnsupportedEdition.

### Serialization

Book ID, current and original profile IDs, evidence and catalogue revision.

### Testing

**Proposed; NotRun.** Create one fixture for each launch profile, preserve Group and Nonprofit history, and leave an ambiguous Business record unresolved.
