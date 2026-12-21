# regulation.rs design contract

**Contract:** TRUST10-031 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/compliance/src/regulation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve approved jurisdiction, edition, interval and applicability independently of display locale.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RegulatoryApplicabilityUnresolved withholds affirmative status. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-031-A1

Two overlapping unresolved editions refuse selection. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Distinguish legacy dashboard display from qualified coverage

### Ownership

This file owns read-only bookkeeping of configured regulatory-record coverage, separate from independent compliance conclusions.

### Does not own

This file does not own defining or enforcing law, regulator submissions, obligations, penalties or accounting effects.

### Invariants

Pinned compliance_dashboard requires company_id and returns 100.0 for no stored regulations. Keep that legacy display in its original version; a qualified reporting view distinguishes unavailable evidence from an independently verified empty population and receipt from actual regulator acceptance. Neither zero row count nor transport acknowledgement proves compliance.

### Integration

~~~text
BookScope, CompanyId and scoped evidence coverage cut
   ↓
Distinguish legacy dashboard display from qualified coverage
   ↓
Authorized compliance dashboard adapter
~~~

### Scalability

Page qualified company rows by stable scope; display missing-source coverage separately.

### Determinism

Keep exact configuration edition and receipt provenance; legacy percent and qualified coverage are independent.

### Resource safety

Before row retrieval check current authorized Book scope and avoid foreign report counts.

### Errors

NoSourceCoverage or AcceptanceUnconfirmed never promoted to pass.

### Serialization

Versioned company, report scope, legacy display metric and explicit coverage/acceptance evidence.

### Testing

**Proposed; NotRun.** Original profile TFX04 has local rendering success without submission receipt: report remains draft or approved locally. Rev176 R contrasts legacy empty 100 with missing coverage, then substitutes transport-only acknowledgement; both qualified conclusions remain unresolved.


## Canonical future module surface reconciliation (NotRun)

Planned companion `rust/crates/domains/compliance/src/regulation/mod.rs.md` is reconciled into this existing flat module companion; the pinned active source remains the sole module root. Exact planned child design contracts: `lifecycle/mod.rs.md`, `queries/mod.rs.md`, `regulation.rs.md`, `regulation_category.rs.md`, `regulation_identity.rs.md`, `regulation_reference.rs.md`, `regulation_registry.rs.md`, `regulation_relationship.rs.md`, `regulation_scope.rs.md`, `regulation_status.rs.md`, `regulation_version.rs.md`, `sources/mod.rs.md`. Expose 12 planned local rule catalogue interfaces without inferring legal applicability from a rule label. No nested root is created; no implementation or compatibility migration is performed.

### Preserved archived future design (NotRun)

### Ownership

This file owns the regulation module surface contract for Compliance `regulation`. The planned target `src/regulation/mod.rs` appears in the [pinned master](../COMPLIANCE-DESIGN.md) at source line 438.

### Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

### Invariants

Policy, applicable obligation, authority and owner interpretation remain distinct. Version source and temporal scope; do not provide actual regulatory or legal conclusions from a profile, label or fixture. Conflict or absent source requires review. Expose mapped local interfaces: `lifecycle/`, `queries/`, `regulation.rs`, `regulation_category.rs`, `regulation_identity.rs`, `regulation_reference.rs`, `regulation_registry.rs`, `regulation_relationship.rs`, `regulation_scope.rs`, `regulation_status.rs`, `regulation_version.rs`, `sources/`. Importing them does not activate policy or perform an external action. Keep the [existing flat module](regulation.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved policy records and qualified institutional scope
   ↓
regulation module surface
   ↓
scoped obligation review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

### Scalability

No semantic limit is imposed on eligible regulation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ApplicabilityUnknown`, `SourceNotQualified`, `InterpretationConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `AuthorityRef`, `RequirementId`, `FrameworkEdition`, `Scope`, `EffectiveTime`, `InterpretationRef`, `ApplicabilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [K](../COMPLIANCE-ACCEPTANCE-162.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


### File-specific proposed acceptance (NotRun)

Toy two framework editions have same display label and distinct sources; unknown scope of the second leaves applicability pending, no rule activated or legal conclusion.

Original acceptance trace: `rust/crates/domains/compliance/COMPLIANCE-ACCEPTANCE-162.md#k`.
