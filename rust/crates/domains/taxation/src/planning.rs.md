# planning.rs design contract

**Contract:** TRUST8-119 · **Owner lane:** Taxation · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/src/planning.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Classify hypothetical scenarios independently of obligations, recording input scope, edition, exclusions and uncertainty.

## Boundary and compatibility

Taxation owns scoped evidence and configured assessment profile. Calculations supply qualified math and Accounting interprets results. No filing occurs in this design package. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PlanningScenarioIncomplete cannot qualify assessed amount. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-119-A1

Unapproved forecast cannot be disclosed as assessed or filed obligation. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Tax planning assumption separation

### Ownership

This file owns candidate tax planning comparisons and unresolved conflict readback.

### Does not own

This file does not own legal determinations, accepted filings, assessment, posting or refunds.

### Invariants

Legacy plan aggregates caller-provided savings and costs and caps projected tax at zero. Qualified comparisons must identify overlapping claims and unresolved competing frameworks instead of summing both; the zero floor cannot create refund evidence.

### Integration

~~~text
Scoped strategy assumptions and qualified policy context
   ↓
Tax planning assumption separation
   ↓
Tax planning comparison readers
~~~

### Scalability

Track disjoint contributions and conflicts by scoped claim ID; incomplete reads cannot produce an approved total.

### Determinism

Fix input snapshot, fiscal period and selected framework edition; issue a new candidate for changed context.

### Resource safety

Require independent qualified context before reusing results; arithmetic neither files a return nor authorizes a refund.

### Errors

FrameworkUnresolved; ClaimOverlap; BasisUnavailable.

### Serialization

Record candidate ID, versions, exact base and assumptions and distinct unresolved claims; no accepted filing or refund state is encoded here.

### Testing

**Proposed; NotRun.** Two strategies claim the same USD 10 benefit under competing fixture frameworks. Return an unresolved conflict, never USD 20 accepted savings. If a verified scenario exceeds the current USD 10 bill, a displayed zero is not a USD refund.

Provenance: pinned owner source, line 125; original design case `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#D`.
