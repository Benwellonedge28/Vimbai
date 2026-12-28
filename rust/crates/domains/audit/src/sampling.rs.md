# sampling.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| An attribute sample is the textbook size for a half that may be wrong, rounded up and made smaller for a small population | `an_attribute_sample_is_the_textbook_size` |
| A value sample grows with the errors that are expected and with a smaller tolerance, and is never below thirty. Until 2026-12-27 it was worked out upside down: more expected errors gave a smaller sample | `a_value_sample_grows_with_the_errors_that_are_expected` |
| A confidence between two factors takes the higher one | `the_confidence_factor_grows_with_the_confidence` |
| The margin of error is that of the sample drawn, and the confidence reads 95%, not 9500% | `a_draw_says_what_it_really_found_out` |
| A stratified draw takes at random from each band, and what one band cannot fill comes from the others | `a_stratified_draw_looks_hardest_at_the_high_risks` |
| A rate that is missing, unreadable or out of range is refused by name | `a_rate_that_is_missing_or_makes_no_sense_is_refused_by_name` |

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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/audit/src/sampling.rs` to the master-planned future façade `rust/crates/domains/audit/src/sampling/mod.rs` (master `rust/crates/domains/audit/AUDIT-DESIGN.md:1039`). The current flat module remains the single active implementation. Current source SHA-256: `f3f0487ad1743a099e16cd28ea5637fdac3f5d6d506dc79bc46f655349aa1fb1`, predecessor design SHA-256: `59cafdfd63e92982cd7756d8cb809d511b8dcbfc584511534589452e59c18a20`. The current owner contract describes: This file owns reproducible eligible population and sample output evidence.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 13 of 13 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `sampling.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `confidence_factor` (L32), `sample_size` (L41), `band` (L61), `draw_sample` (L125).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
sampling flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`sampling_request.rs.md`](sampling/sampling_request.rs.md) (SHA-256 `3854c015761b533215a665b7a0ad62f9371af688fc98299f15942b0c476d3444`).
- [`sampling_plan.rs.md`](sampling/sampling_plan.rs.md) (SHA-256 `96a881215beb54838b12cdc38c3f34a2013de76127b9d5b8dc74dd043d315928`).
- [`sampling_objective.rs.md`](sampling/sampling_objective.rs.md) (SHA-256 `77cb0359dfc853776d49d024cc2cf69633904be8b888619101d5197474591faf`).
- [`sampling_method.rs.md`](sampling/sampling_method.rs.md) (SHA-256 `e0acbc038c5008750f7d49f543e024b31fefa0b64a74d6e9c133398c551e2ca6`).
- [`sampling_context.rs.md`](sampling/sampling_context.rs.md) (SHA-256 `ca959c8eb643c2d15340727d71fc087d1d889f566418f00658e0b2de0480ebe7`).
- [`sampling_population.rs.md`](sampling/sampling_population.rs.md) (SHA-256 `f8dac1b8108de9b2255a98715cdfb945cdcc6a0dd680f2b8553951dcb2d3d535`).
- [`sampling_unit.rs.md`](sampling/sampling_unit.rs.md) (SHA-256 `fe2c3c346b4cf1558270e718167a207d8605b6ce67ae2b782a21095817ecb3f4`).
- [`sampling_risk.rs.md`](sampling/sampling_risk.rs.md) (SHA-256 `82a2c62143ff10f3877bab08045b58bbeae8f4f99134a14848da748634936cc2`).
- [`confidence_level.rs.md`](sampling/confidence_level.rs.md) (SHA-256 `cfd1f541d9c87e71e5bcca4bdf878ace9d1d463ae8ba5d220c54ccce141242dc`).
- [`expected_deviation.rs.md`](sampling/expected_deviation.rs.md) (SHA-256 `a68c87e62c08b7a0e15d861c70978c481a81aceac2640a00c5bdcaa8c777c70a`).
- [`tolerable_deviation.rs.md`](sampling/tolerable_deviation.rs.md) (SHA-256 `f49114cc7b71b798525e1e3b7c0b757b09f5a6185290aa16cb47d32f229bf5e6`).
- [`expected_misstatement.rs.md`](sampling/expected_misstatement.rs.md) (SHA-256 `d2e8de90d52c36f22a89e2413a06c57ab633304b084c4aabf5ede40d9a460b67`).
- [`tolerable_misstatement.rs.md`](sampling/tolerable_misstatement.rs.md) (SHA-256 `ef9cd3da69d9bddeeccbdda1d5041e35842ea2de79b3fd17a7f1087ca6109401`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-4431 (NotRun).** Compare the pinned `confidence_factor` declaration at source line 32 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `the_confidence_factor_is_one_of_two_numbers`, `an_attribute_sample_sizes_itself_from_the_factor_and_is_capped_at_the_population`, `a_value_sample_keeps_the_shipped_formula_and_its_clamp`, `an_attribute_draw_counts_the_items_it_took`, `a_plain_draw_is_random_but_the_same_seed_draws_the_same_items`, `a_stratified_draw_takes_whole_bands_and_can_beat_its_nominal_size`, `a_population_with_no_tolerance_is_refused_rather_than_divided_by_zero`, `an_empty_population_answers_a_one_item_interval_and_no_sample`, `the_bands_are_seventy_and_forty` No source migration, build, or runtime acceptance was performed.
