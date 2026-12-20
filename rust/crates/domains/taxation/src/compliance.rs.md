# compliance.rs design contract

**Contract:** TRUST8-117 · **Owner lane:** Taxation · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/src/compliance.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Evaluate scoped evidence against explicitly declared edition, distinguish prepared from acknowledged filing, no assumed submission.

## Boundary and compatibility

Taxation owns scoped evidence and configured assessment profile. Calculations supply qualified math and Accounting interprets results. No filing occurs in this design package. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

FilingReceiptUnavailable remains prepared. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-117-A1

A local readiness pass with absent official acknowledgment does not imply filing. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Coverage-qualified compliance summaries

### Ownership

This file owns coverage, status projection and reproducible summary basis.

### Does not own

This file does not own tax filing, judging legal compliance with missing data, or payroll/ledger effects.

### Invariants

Legacy summary returns 100 for no rows. A qualified empty population requires a current register snapshot, exact scoped period and explicit certified denominator of zero; report NoObligations without a percentage. No snapshot, incomplete pages or suppressed rows must not imply compliant. Only qualified status evidence may count in the numerator.

### Integration

~~~text
Scoped obligation register snapshot
   ↓
Coverage-qualified compliance summaries
   ↓
Compliance dashboard and authorized audit
~~~

### Scalability

Use paged coverage counters fixed to one snapshot; incomplete pages stay partial.

### Determinism

Pin denominator source and as-of date; calculate score only with a known nonzero denominator.

### Resource safety

Reject stale links and avoid disclosure of inaccessible obligation counts.

### Errors

CoverageUnknown, PartialCoverage and EmptyQualifiedPopulation are distinct.

### Serialization

Snapshot/revision, scope/period, authorized numerator/denominator and optional score.

### Testing

**Proposed; NotRun.** No snapshot gives CoverageUnknown; a known empty snapshot gives NoObligations; authorized three of four qualified obligations give 75%, not a perfect score when one page is missing.
