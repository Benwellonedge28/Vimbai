# risks.rs design contract

**Contract:** TRUST10-032 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/compliance/src/risks.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Use scoped current control evidence and explicit uncertain severity/likelihood; no unknown-to-low default.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RiskEvidenceInsufficient leaves unresolved. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-032-A1

Missing material control test cannot lower risk grade. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Keep legacy risk-score display separate from routine assurance outcomes

### Ownership

This file owns read-only company risk dashboard presentation and evidence qualification.

### Does not own

This file does not own acting on alarms, punitive decisions, risk acceptance, control closure or external reporting.

### Invariants

Pinned risk dashboard exposes ranked risk summaries and zero-count displays for empty registers. Neither numerical risk score nor manager closure status proves independent retest. Keep historical ranking and recorded mitigation visible while qualified closure requires independently sourced evidence for the exact retested revision.

### Integration

~~~text
BookScope, CompanyId, current RiskCut and owner retest receipts
   ↓
Keep legacy risk-score display separate from routine assurance outcomes
   ↓
Authorized risk dashboard reviewer
~~~

### Scalability

Bound ranking inputs explicitly; report uncovered risk population separately from top ranking.

### Determinism

Freeze source revision and exact severity basis; compare retest against exact affected revision.

### Resource safety

Do not export hidden findings or turn a high-ranked score into an adverse action.

### Errors

EvidenceUnavailable or RetestFailed leaves assurance status open.

### Serialization

Versioned company scope, existing score shape, mitigating observations and separate retest attestation state.

### Testing

**Proposed; NotRun.** Original profile ASX06: recorded remediation does not close a case without independent retest. Rev176 M: preserve dashboard compatibility but keep finding open after manager says complete and the independent retest still fails.
