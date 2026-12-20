# standards.rs design contract

**Contract:** TRUST7-052 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/standards.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve configured profile and effective edition, preserve exact policies in reports/plans.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AccountingProfileUnavailable cannot substitute another active profile. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-052-A1

Explicitly requested absent edition refuses despite matching report name. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Applicability edition distinct from catalog activation

### Ownership

This file owns selection of approved effective Accounting policy edition for a purpose.

### Does not own

This file does not own creating or interpreting legal requirements beyond the source edition, or posting.

### Invariants

Legacy activate_standard adds a named catalog item to organization configuration. Qualified lookup requires approved edition, entity and effective purpose/date. Catalog presence or matching display label is insufficient. If overlapping active rules lack an explicit authority decision do not choose by input order; restart with approved successor while preserving historical pinned results.

### Integration

~~~text
Configured organization and approved policy edition
   ↓
Applicability edition distinct from catalog activation
   ↓
Recognition rules and reporting
~~~

### Scalability

Resolve bounded effective candidate sets while preventing a partial search claiming unique applicability.

### Determinism

Entity, purpose, approved cut and edition precedence determine results; pin them on each historical decision.

### Resource safety

Retain legacy labels and immutable approvals; do not activate unknown configuration automatically.

### Errors

PendingConfiguration, ApplicabilityConflict, EditionOutOfScope.

### Serialization

Entity/purpose IDs, catalog label, approved edition/interval, decision and result state.

### Testing

**Proposed; NotRun.** Catalog label exists but no eligible approved edition for the organization/date: PendingConfiguration. New activation never backdates an earlier recorded result.
