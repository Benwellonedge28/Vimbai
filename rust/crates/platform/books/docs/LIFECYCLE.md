# LIFECYCLE

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md), §57. Does not replace the master or qualify runtime behavior.

## Ownership and behavior

Stage provisioning privately until required components and owner policy agree. Publish Active only against the current transition revision. Restriction, closure, archiving and disposal retain history according to owner evidence.

## Acceptance and stop condition

Concurrent close and activate cannot both advance the same revision. Lifecycle state does not imply a financial period closure or permission to delete history.


## Profile change versus separate legal-owner Book creation

### Ownership

This file owns authorized state transition and history retention for the same Book identity.

### Does not own

This file does not own transferring assets, obligations, permissions or changing legal owner by profile alone.

### Invariants

Profile change with same verified owner keeps Book ID, history and existing authorization boundaries. A new separate company is a separately provisioned Book with its own opening requirements; transfer candidates need separate scope and authority per asset or obligation. Pending provisioning does not make the new Book writable.

### Integration

~~~text
Verified same-owner change or new-entity identity
   ↓
Profile change versus separate legal-owner Book creation
   ↓
Books provisioning and tenant attach
~~~

### Scalability

Resume lifecycle by original operation across provisioned component stages; do not wrap history into a rewritten profile record.

### Determinism

Use expected Book revision, old/new profile and owner identity as immutable transition input.

### Resource safety

Apply current ownership evidence before activation; separate provisional records do not grant access.

### Errors

OwnerMismatch, LifecyclePreconditionChanged, TransferNotAuthorized.

### Serialization

Old/new profile, stable Book and owner IDs, operation and separate birth/transition outcomes.

### Testing

**Proposed; NotRun.** Hustle changes profile for the same owner without losing history. A new Company starts separate and receives no automatic debts, assets or members.
