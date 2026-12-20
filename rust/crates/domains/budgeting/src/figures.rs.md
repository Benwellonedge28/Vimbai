# figures.rs design contract

**Contract:** TRUST7-065 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/figures.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Preserve exact amount, currency, scenario and provenance for every figure.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BudgetFigureCurrencyMismatch prevents aggregation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-065-A1

Equal digits in two currencies cannot create consolidated value without approved conversion. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Exact budgeting figure admission

### Ownership

This file owns Exact budgeting figure admission as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Pinned shared figures parser returns zero for absent or unreadable rates, while rounded serializes an exact decimal as a fixed two-place display string. Preserve legacy adapters, but a qualified read must carry KnownZero, Absent and Invalid distinctly, plus original precision and field provenance.

### Integration

~~~text
Budgeting owner evidence
   ↓
Exact budgeting figure admission
   ↓
Exact budgeting figure admission consumer with a pinned Book scope
~~~

### Scalability

Admit bounded source rows and exact-unit work before processing; keep explicit incomplete coverage

### Determinism

Pin scope, policy version and source ordering; original source IDs survive replay

### Resource safety

Use checked arithmetic and cancellation without partial qualified publication

### Errors

Missing or mismatched evidence yields a typed unresolved state without downstream business effects

### Serialization

Version amount, currency, unit, snapshot and provenance separately from compatibility presentation

### Testing

**Proposed; NotRun.** With USD100 basis, approved exact string 0 is a known zero factor; absent growth and supplied malformed growth are respectively MissingAssumption and InvalidRate, with no qualified scenario. Exact 0.005 preserves 0.005 for calculations even if presentation displays a rounded value.
