# balance_sheet.rs design contract

**Contract:** TRUST7-035 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/balance_sheet.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Render from same verified cut, policy edition and chart mapping; retain adjustments and consolidation evidence.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PositionCutInconsistent blocks certification. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-035-A1

Assets at revision A and liabilities at later B cannot form certified statement. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Scope legacy tolerance separately

### Ownership

This file owns Exact classified financial position projection.

### Does not own

This file does not own Posting differences.

### Invariants

Legacy cent tolerance is not backend acceptance of exact identities nor permission to fill a difference.

### Integration

~~~text
Independent covered positions
   ↓
Scope legacy tolerance separately
   ↓
Authorized readers
~~~

### Scalability

Page by classification and account.

### Determinism

Pin period cut and exact profile.

### Resource safety

No inferred equity plug.

### Errors

UnexplainedDifference, CoverageIncomplete.

### Serialization

Exact group totals and owner refs.

### Testing

**Proposed; NotRun.** Same totals with mismatched account IDs fail qualification.
