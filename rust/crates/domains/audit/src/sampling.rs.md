# sampling.rs

**Contract:** TRUST5-009 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/src/sampling.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Keep sampling pure with qualified exact population, parameters and method. Caller-level evidence workflow records outputs, not hidden sampler storage.

## Boundary

Audit preserves evidence, reviews and opinions; source owners retain original facts and accounting effects.

## Failure

SamplingPopulationIncomplete prevents draw.

## Acceptance fixture TRUST5-009-A1

99 verified members from required 100 refuse; exact supported sealed population reproduces draw under declared seed.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Order-independent audit sample manifest

### Ownership

This file owns reproducible eligible population and sample output evidence.

### Does not own

This file does not own engagement authority, legal conclusions or unrestricted inclusion of protected records.

### Invariants

Legacy draw can use positions or band input order. Qualified sampling freezes unique eligible row IDs on an authorized complete snapshot and names method and recorded randomness. Use a canonical population ordering for seeded evaluation, record allocation rules per stratum, and do not claim statistical inference for a targeted sample.

### Integration

~~~text
Authorized population snapshot and approved design
   ↓
Order-independent audit sample manifest
   ↓
Reviewers and sample tests
~~~

### Scalability

Stream or spill canonical IDs as needed; duplicate eligible IDs and missing pages invalidate the manifested population.

### Determinism

Design revision, method implementation version, seed or recorded draw manifest and stable IDs reproduce the sample.

### Resource safety

Only use permitted evidence or synthetic fixtures; evaluate budgets separately from valid analytical population size.

### Errors

PopulationIncomplete, DuplicateItem, InferenceUnsupported.

### Serialization

Population cut/size, selected IDs, stratum rule, probability basis, method and seed evidence without protected payloads.

### Testing

**Proposed; NotRun.** 10 unique eligible IDs with a fixture plan of four select four distinct IDs and reproduce after shuffling. A targeted draw never inherits its confidence interval.


## Canonical future module surface reconciliation (NotRun)

Planned companion `rust/crates/domains/audit/src/sampling/mod.rs.md` is reconciled into this existing flat module companion; the pinned active source remains the sole module root. Exact planned child design contracts: `confidence_level.rs.md`, `evaluation/mod.rs.md`, `evidence/mod.rs.md`, `expected_deviation.rs.md`, `expected_misstatement.rs.md`, `legacy/mod.rs.md`, `non_statistical/mod.rs.md`, `sampling_context.rs.md`, `sampling_method.rs.md`, `sampling_objective.rs.md`, `sampling_plan.rs.md`, `sampling_population.rs.md`, `sampling_request.rs.md`, `sampling_risk.rs.md`, `sampling_unit.rs.md`, `selection/mod.rs.md`, `statistical/mod.rs.md`, `stratification/mod.rs.md`, `tolerable_deviation.rs.md`, `tolerable_misstatement.rs.md`. Expose the 20 sampling interfaces while preserving uncertainty and explicitly supplied method classification. No nested root is created; no implementation or compatibility migration is performed.

### Preserved archived future design (NotRun)

### Ownership

This file owns the sampling module surface contract within Audit `sampling`. Planned target `src/sampling/mod.rs` appears in the [pinned master](../AUDIT-DESIGN.md) at source line 1039.

### Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

### Invariants

Record completeness, selection eligibility, explicitly approved statistical or nonstatistical method, and seed where used. Delegate mathematics to Statistics and preserve uncertainty. Missing amounts are not zero; a targeted sample cannot claim a statistical bound. Expose only the mapped child interfaces from this root: `confidence_level.rs`, `evaluation/`, `evidence/`, `expected_deviation.rs`, `expected_misstatement.rs`, `legacy/`, `non_statistical/`, `sampling_context.rs`, `sampling_method.rs`, `sampling_objective.rs`, `sampling_plan.rs`, `sampling_population.rs`, `sampling_request.rs`, `sampling_risk.rs`, `sampling_unit.rs`, `selection/`, `statistical/`, `stratification/`, `tolerable_deviation.rs`, `tolerable_misstatement.rs`. Importing them does not create an engagement or grant authority. Keep the [existing flat root](sampling.rs) active as the only root until a compatibility-tested atomic move. Existing public imports and wire responses must remain available.

### Integration

```text
qualified frozen population and approved method
   ↓
sampling module surface
   ↓
sample evaluation and engagement review
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

### Scalability

No semantic limit is imposed on eligible sampling module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

### Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

### Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

### Errors

Return `IncompletePopulation`, `UnsupportedMethod`, `ConfidenceInvalid`, `UnevaluableSample`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

### Serialization

Version `PopulationId`, `Snapshot`, `MethodEdition`, `SelectionSeed`, `SelectedIds`, `Currency`, `Confidence`, `EvaluationStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

### Testing

Apply [E](../AUDIT-ACCEPTANCE-150.md#e) and check the sampling module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.


### File-specific proposed acceptance (NotRun)

Toy targeted sample contains IDs A1 and A3 from four records; record nonstatistical method and unknown representativeness, no inferred confidence bound.

Original acceptance trace: `rust/crates/domains/audit/AUDIT-ACCEPTANCE-150.md#e`.
