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


## Canonical future module surface reconciliation (NotRun)

Planned companion `rust/crates/domains/compliance/src/risks/mod.rs.md` is reconciled into this existing flat module companion; the pinned active source remains the sole module root. Exact planned child design contracts: `compliance_risk_reference.rs.md`, `compliance_risk_signal.rs.md`, `control_risk_mapping.rs.md`, `legacy_risk_adapter.rs.md`, `non_compliance_consequence.rs.md`, `obligation_risk_mapping.rs.md`, `regulatory_exposure.rs.md`, `residual_risk_reference.rs.md`, `risk_assessment_reference.rs.md`, `risk_assessment_request.rs.md`, `risk_treatment_reference.rs.md`. Expose 11 planned administrative risk references without conflating a signal with an independently reviewed finding. No nested root is created; no implementation or compatibility migration is performed.

### Preserved archived future design (NotRun)

### Ownership

This file owns the risks module surface contract for Compliance `risks`. The planned target `src/risks/mod.rs` appears in the [pinned master](../COMPLIANCE-DESIGN.md) at source line 1183.

### Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

### Invariants

Administrative defensive evidence only. A signal or screening result is not a finding, alert auto-enforcement, permission, instruction to evade or operational attack. No exploit development or probes, criminal facilitation, weapons or hazardous activity guidance, or automated adverse decisions. Expose mapped local interfaces: `compliance_risk_reference.rs`, `compliance_risk_signal.rs`, `control_risk_mapping.rs`, `legacy_risk_adapter.rs`, `non_compliance_consequence.rs`, `obligation_risk_mapping.rs`, `regulatory_exposure.rs`, `residual_risk_reference.rs`, `risk_assessment_reference.rs`, `risk_assessment_request.rs`, `risk_treatment_reference.rs`. Importing them does not activate policy or perform an external action. Keep the [existing flat module](risks.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified compliance observations and source owner facts
   ↓
risks module surface
   ↓
defensive case documentation and authorized review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

### Scalability

No semantic limit is imposed on eligible risks module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ReviewPending`, `SourceUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `Scope`, `RuleEdition`, `OwnerRef`, `ObservationRef`, `ReviewStatus`, `DisclosureClass`, `ResultEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [P](../COMPLIANCE-ACCEPTANCE-162.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


### File-specific proposed acceptance (NotRun)

Toy risk signal S1 has no supplied assessment outcome; keep queue item pending and preserve original pointer, no authority or adverse action recorded.

Original acceptance trace: `rust/crates/domains/compliance/COMPLIANCE-ACCEPTANCE-162.md#p`.
