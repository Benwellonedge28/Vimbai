# company_accounting.rs design contract

**Contract:** TRUST7-039 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/company_accounting.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind legal entity, eligible Books, intent and qualified report profile; aggregation requires separate authority.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CompanyReportingScopeMismatch returns no foreign Book detail. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-039-A1

Equal company name in another tenant never contributes. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Shareholder registration is not cash subscription

### Ownership

This file owns Separate scope and equity evidence.

### Does not own

This file does not own Provider transfers and assumed voting rights.

### Invariants

Keep registry identity and issued capital independently qualified. Same shareholder display name across entities cannot establish ownership or contribution.

### Integration

~~~text
Company and accepted member evidence
   ↓
Shareholder registration is not cash subscription
   ↓
Equity reporting
~~~

### Scalability

Page by company and immutable member identifier.

### Determinism

Pin share class and effective cut.

### Resource safety

No inferred contribution.

### Errors

ScopeMismatch, OwnershipUnqualified.

### Serialization

Registry receipt and independent capital references.

### Testing

**Proposed; NotRun.** Configured backend must refuse equal totals with wrong register IDs.
