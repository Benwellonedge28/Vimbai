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


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the relationship module surface contract for Banking `relationship`. The planned target `src/relationship/mod.rs` appears in the [pinned master](../BANKING-DESIGN.md) at source line 591.

Future planned module rust/crates/domains/banking/src/relationship/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../BANKING-DESIGN.md) line 591.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Bank account identity is scoped to provider, institution, instrument and Book. Keep aliases, historic account revisions and authorized roles separately; matching labels never join accounts. A relationship, identifier or bank connection does not grant permission to move funds or establish compliance. Expose declared child interfaces: `banking_relationship.rs`, `lifecycle/`, `portfolio/`, `relationship_agreement_reference.rs`, `relationship_contact.rs`, `relationship_definition.rs`, `relationship_history.rs`, `relationship_manager.rs`, `relationship_owner.rs`, `relationship_review.rs`, `relationship_scope.rs`, `relationship_service.rs`, `relationship_status.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](relationship.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: The existing flat relationship source remains the active root until an independently tested migration. The 13 planned direct child records preserve institution and account identities, lifecycle descriptors and portfolio observations. Exact direct child designs: `banking_relationship.rs.md`, `lifecycle/mod.rs.md`, `portfolio/mod.rs.md`, `relationship_agreement_reference.rs.md`, `relationship_contact.rs.md`, `relationship_definition.rs.md`, `relationship_history.rs.md`, `relationship_manager.rs.md`, `relationship_owner.rs.md`, `relationship_review.rs.md`, `relationship_scope.rs.md`, `relationship_service.rs.md`, `relationship_status.rs.md`.

# Integration

```text
qualified institution and account evidence
   ↓
relationship module surface
   ↓
authorized bank account registry and mapping
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible relationship module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccountAmbiguous`, `ScopeMismatch`, `MappingUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BankId`, `AccountId`, `BookScope`, `ExternalId`, `Revision`, `AccountClass`, `Currency`, `MandateRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture R1 shares display name with R2 but distinct institution identifier; manifest retains all direct children and separate lifecycle/portfolio outcomes with unchanged existing source behavior.

Apply [A](../BANKING-ACCEPTANCE-157.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
