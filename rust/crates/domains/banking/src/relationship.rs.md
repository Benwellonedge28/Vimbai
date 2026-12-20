# relationship.rs design contract

**Contract:** TRUST9-043 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/relationship.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Connect scoped provider/account via explicit qualified consent, retaining effective revisions and source ownership.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankRelationshipConflict prohibits widening scope. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-043-A1

Revoked link stops new ingestion while old qualified records remain independently authorized. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Institution relationship names are display aliases

### Ownership

This file owns scoped Banking relationship and external account link identity.

### Does not own

This file does not own provider account custody or granting access.

### Invariants

Maintain stable relationship identity when bank or account display names change. Qualified provider mapping binds scoped opaque account reference to institution and connection edition; masked text, equal provider labels or active relationship alone cannot link another Book. Rebind only with separate evidence and preserve historical association.

### Integration

~~~text
Banking relationship revision and confirmed external mapping
   ↓
Institution relationship names are display aliases
   ↓
Bank feed lookup and Treasury views
~~~

### Scalability

Index by stable scoped owner keys, and review ambiguous aliases without prefix or fuzzy matching.

### Determinism

Pin relation, Book, connection generation and exact issuer references.

### Resource safety

Return minimal denied outcomes without account labels or existence from foreign scope.

### Errors

RelationshipScopeMismatch, MappingUnverified, AliasAmbiguous.

### Serialization

Scoped relationship, institution and connection IDs, mapping edition and display alias references.

### Testing

**Proposed; NotRun.** Same masked account appears in Books A and B. Rename A's alias; both original identities remain distinct and B cannot learn or select A.
