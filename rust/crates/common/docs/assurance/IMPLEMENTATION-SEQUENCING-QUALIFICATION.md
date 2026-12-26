# Common implementation sequencing and migration qualification

Batch 58 | Proposed design; not implemented. Evidence baseline: repository commit a8b5ac33941a5a008718c45c6771f0d78de503d3, inspected in Batches 50–54. No fresh source retrieval or executable tests in this batch.

## Wave contracts

### W00 — Baseline

Scope: Workspace manifests, lockfile, public symbol inventory.

Prerequisite: verified snapshot.

Acceptance: Reproduce baseline builds and record failures; enumerate all direct and transitive consumers.

Failure/rollback: No migration until baseline evidence exists. Retain prior qualified interface and evidence; do not mark the wave accepted.

### W01 — Exact foundations

Scope: money.rs, numbers.rs, typed error contracts.

Prerequisite: accepted relevant earlier wave contracts; see dependency graph below.

Acceptance: Test exact JSON parsing, division by zero, allocation conservation and rounding.

Failure/rollback: Keep existing Money identity; reject invalid inputs on new interfaces. Retain prior qualified interface and evidence; do not mark the wave accepted.

### W02 — Integrity and time

Scope: hash.rs, ids.rs, clock.rs, dates.rs, canonical encoding.

Prerequisite: accepted relevant earlier wave contracts; see dependency graph below.

Acceptance: Historical digest vectors, invalid dates, clock failure and cross-process ID tests.

Failure/rollback: Preserve historical bytes and identifiers. Retain prior qualified interface and evidence; do not mark the wave accepted.

### W03 — Reference primitives

Scope: currency, units, jurisdiction, calendar, internationalisation.

Prerequisite: accepted relevant earlier wave contracts; see dependency graph below.

Acceptance: Versioned snapshots, denomination transitions, dimensional checks and offline replay.

Failure/rollback: No silent reference substitution. Retain prior qualified interface and evidence; do not mark the wave accepted.

### W04 — Reference semantics

Scope: classification, standards, commodities.

Prerequisite: accepted relevant earlier wave contracts; see dependency graph below.

Acceptance: Crosswalk ambiguity, adoption dates, commodity grades and unit provenance.

Failure/rollback: No inferred equivalence or retroactive policy replacement. Retain prior qualified interface and evidence; do not mark the wave accepted.

### W05 — Numerical models

Scope: financial_math, statistics, normal.rs.

Prerequisite: accepted relevant earlier wave contracts; see dependency graph below.

Acceptance: Independent oracle, tail accuracy, solver convergence and typed invalid-domain tests.

Failure/rollback: Keep approximation outside authoritative money. Retain prior qualified interface and evidence; do not mark the wave accepted.

### W06 — Economic semantics

Scope: contracts, economic_events, financial_instruments.

Prerequisite: accepted relevant earlier wave contracts; see dependency graph below.

Acceptance: Versioned obligations, occurrence evidence, payoff and settlement fixtures.

Failure/rollback: No domain posting or legal enforcement in Common. Retain prior qualified interface and evidence; do not mark the wave accepted.

### W07 — Measurement

Scope: market_data, valuation, actuarial.

Prerequisite: accepted relevant earlier wave contracts; see dependency graph below.

Acceptance: As-of selection, reproducible measurement, contingent projection and missing-input tests.

Failure/rollback: No invented quotes or assumptions. Retain prior qualified interface and evidence; do not mark the wave accepted.

### W08 — Consumer migration

Scope: Ledger Core, Ledger Services, accounting, wire, treasury FX and remaining consumers.

Prerequisite: accepted relevant earlier wave contracts; see dependency graph below.

Acceptance: Call-site inventory, old/new differential fixtures and compatibility tests.

Failure/rollback: Do not modify Ledger Core in this design batch; future changes require separate review. Retain prior qualified interface and evidence; do not mark the wave accepted.

### W09 — Collective conformance

Scope: Portable conformance and TV-01–12.

Prerequisite: accepted relevant earlier wave contracts; see dependency graph below.

Acceptance: Run supported target matrix, fuzzing, concurrency, resource and independent verification.

Failure/rollback: Unresolved failures block qualification. Retain prior qualified interface and evidence; do not mark the wave accepted.

### W10 — Adoption

Scope: Release evidence and compatibility retirement.

Prerequisite: accepted relevant earlier wave contracts; see dependency graph below.

Acceptance: Verify deployment rollback, historical replay and consumer sign-off.

Failure/rollback: No destructive migration; retire only after verified absence of consumers. Retain prior qualified interface and evidence; do not mark the wave accepted.

## Dependency graph and execution
W00 → W01 → W02; W01/W02 → W03 → W04 → W05 → W06 → W07. W08 may migrate individual consumers after their specific dependencies qualify. W09 requires all applicable W01–W08 evidence; W10 requires W09 and release approval. W04 includes commodities explicitly. Parallel work is allowed only with stable versioned contracts; this is a proposed ordering, not a verified Cargo graph.

## Migration transaction
Inventory each symbol and consumer, record old and new contract versions, capture fixtures, implement compatibility facade, run differential checks, switch one consumer cohort, monitor discrepancies, and retire only after all consumers are accounted for. Preserve original persisted records and digest formats. Roll back code or feature selection without reversing posted financial facts. Any data migration requires separate reviewed reversible or forward-recovery plan.

## Evidence and acceptance
For each wave record commit, resolved Cargo graph, FC identifiers, OVL findings, test command, target, fixture digest, result, reviewer and unresolved risks. Missing evidence is not a pass. Existing 300 OVL, 487 FC, 20 CO and 36 DA registers remain authoritative; exact per-file wave mapping is pending. No D4 promotion from document coverage alone.


## Batch 59 - provisional file-wave index

See `assurance/FILE-WAVE-TRACEABILITY.md` under Common for all 487 candidate paths and 300 original findings. Path-family scheduling is provisional; exact OVL-to-FC links and resolved symbol dependencies remain open. No readiness promotion.


## Batch 74 — build and release qualification

Workspace admission precedes feature and target checks; W09 conformance and W10 adoption require BR evidence, not document completion. See assurance/BUILD-RELEASE-QUALIFICATION.md.


## Batch 75 — Migration qualification

W08 requires MR-01–10; W09 requires differential evidence; W10 requires MR-11/12. See `assurance/MIGRATION-LEGACY-RETIREMENT-QUALIFICATION.md` relative to Common root.
