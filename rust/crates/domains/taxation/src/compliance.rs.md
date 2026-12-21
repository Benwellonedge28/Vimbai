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


---

## Candidate 112: planned canonical flat-root migration design

# Ownership

This file owns the compliance module surface contract for Taxation `compliance`. The planned target `src/compliance/mod.rs` appears in the [pinned master](../TAXATION-DESIGN.md) at source line 2124.

Future planned module rust/crates/domains/taxation/src/compliance/mod.rs represented here in existing flat source companion; no parallel root or runtime migration. [Pinned master](../TAXATION-DESIGN.md) line 2124.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Sufficiency, presence, integrity and authority are separate. Require current scoped permission and approved revision; prior grant or correct format does not qualify protected disclosure. Incomplete populations or unknown obligations cannot prove full compliance. Expose mapped local interfaces: `compliance_assessment.rs`, `compliance_requirement.rs`, `integration/`, `monitoring/`, `status/`, `tax_compliance_context.rs`. Importing them does not activate policy or perform an external action. Keep the [existing flat module](compliance.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: The compliance composition facade preserves separately supplied status observations, source references and review cuts without producing legal determinations or runtime actions. Exact direct child designs: `compliance_assessment.rs.md`, `compliance_requirement.rs.md`, `integration/mod.rs.md`, `monitoring/mod.rs.md`, `status/mod.rs.md`, `tax_compliance_context.rs.md`.

# Integration

```text
current scoped approved policy and original evidence
   ↓
compliance module surface
   ↓
authorized tax controls and review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible compliance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `EvidenceMissing`, `PolicyUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `Scope`, `ActorRef`, `IssuerRef`, `SourceRevision`, `ApprovalRef`, `EvidenceCoverage`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Three synthetic requirements each cite different owner evidence and scope; one missing outcome remains unknown, preserve direct child set and unchanged current flat source and no actual compliance action.

Apply [H](../TAXATION-ACCEPTANCE-162.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
