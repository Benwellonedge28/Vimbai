# Reference-data lifecycle and governance — Batch 67

Status: proposed design, not implemented. Scope: Common root and specialist reference semantics. No new crate or FC identifier is admitted. Existing temporal, security and canonical encoding contracts remain controlling.

## Shared contract

Proposed conceptual records (not verified Rust exports): ReferenceIdentity, EditionIdentity, ProvenanceClaim, Applicability, SnapshotManifest, SelectionEvidence. Specialist owners define payload semantics; Common owns shared value contracts; platform distribution/storage owns I/O and atomic publication; security owns trust roots and signature verification. Ledger Core owns authoritative recording. No network access or mutable global catalogue is required by pure lookup.

Lifecycle: acquire → stage → validate schema and digest → verify trust evidence → validate dependency closure → activate snapshot → supersede or revoke by dated evidence → retain for historical replay. Activation is all-or-nothing. Retention policy must preserve referenced evidence or return explicit unavailability; never fabricate history.

## RD-01 — Canonical identity

Requirement: Use namespace, issuing authority and stable identifier; display labels and aliases are not keys.

Failure disposition: Reject ambiguous aliases; preserve original identifier.

Acceptance: Two authorities issuing code X remain distinct.

Evidence required: versioned fixture, independent expected result, provider and consumer test identifiers, snapshot digest and execution record. Status: unexecuted.

## RD-02 — Immutable editions

Requirement: Identify each edition by schema version, content digest and issuer edition identifier; corrections create new editions.

Failure disposition: Reject digest mismatch or edition identifier reuse with changed bytes.

Acceptance: Old edition remains queryable after correction.

Evidence required: versioned fixture, independent expected result, provider and consumer test identifiers, snapshot digest and execution record. Status: unexecuted.

## RD-03 — Provenance

Requirement: Carry source URI or evidence identifier, publication time, retrieval time, digest and verification status; trust verification belongs to security owner.

Failure disposition: Unverified claims cannot satisfy authoritative lookup.

Acceptance: Tampered payload fails verification even with valid metadata.

Evidence required: versioned fixture, independent expected result, provider and consumer test identifiers, snapshot digest and execution record. Status: unexecuted.

## RD-04 — Catalogue scope

Requirement: Represent jurisdiction, applicability and effective interval separately from identity; permit overlapping claims without overwriting.

Failure disposition: Return ambiguity when selection policy cannot resolve overlap.

Acceptance: Global and local claims coexist.

Evidence required: versioned fixture, independent expected result, provider and consumer test identifiers, snapshot digest and execution record. Status: unexecuted.

## RD-05 — Distribution

Requirement: Define manifest and staged content validation; transport and persistence remain platform responsibilities.

Failure disposition: Incomplete bundles cannot activate.

Acceptance: Interrupted transfer leaves previous edition active.

Evidence required: versioned fixture, independent expected result, provider and consumer test identifiers, snapshot digest and execution record. Status: unexecuted.

## RD-06 — Offline availability

Requirement: Resolve against a pinned locally available snapshot with explicit freshness policy and recorded verification evidence.

Failure disposition: Missing or stale required evidence returns typed failure; never silently fetch.

Acceptance: Disconnected replay uses identical edition digest.

Evidence required: versioned fixture, independent expected result, provider and consumer test identifiers, snapshot digest and execution record. Status: unexecuted.

## RD-07 — Authority conflicts

Requirement: Use versioned caller-supplied authority precedence and applicability; retain rejected candidates and reasons.

Failure disposition: Equal precedence conflicting claims produce ambiguity.

Acceptance: Changing precedence changes selection evidence, not stored claims.

Evidence required: versioned fixture, independent expected result, provider and consumer test identifiers, snapshot digest and execution record. Status: unexecuted.

## RD-08 — Historical compatibility

Requirement: Resolve effective time and knowledge cutoff separately; pin edition and selection policy in result.

Failure disposition: No current-edition fallback for historical queries.

Acceptance: Later correction is excluded from earlier knowledge cutoff.

Evidence required: versioned fixture, independent expected result, provider and consumer test identifiers, snapshot digest and execution record. Status: unexecuted.

## RD-09 — Independent verification

Requirement: Publish canonical encoding rules and manifest digests; use independent verifier and fixture vectors.

Failure disposition: Unsupported schema or algorithm is explicit failure.

Acceptance: Independent verifier reproduces digest and selection.

Evidence required: versioned fixture, independent expected result, provider and consumer test identifiers, snapshot digest and execution record. Status: unexecuted.

## RD-10 — Schema extensibility

Requirement: Use versioned schemas and namespaced extensions; unknown required fields block interpretation; optional fields survive round trip.

Failure disposition: Reject incompatible required semantics.

Acceptance: New optional metadata does not change existing selection semantics.

Evidence required: versioned fixture, independent expected result, provider and consumer test identifiers, snapshot digest and execution record. Status: unexecuted.

## RD-11 — Revocation

Requirement: Represent revocation and supersession as dated evidence, not deletion; distinguish historical replay from current authorization.

Failure disposition: Revoked edition cannot satisfy current trust policy.

Acceptance: Historical replay retains original evidence and reports revocation status.

Evidence required: versioned fixture, independent expected result, provider and consumer test identifiers, snapshot digest and execution record. Status: unexecuted.

## RD-12 — Atomic activation

Requirement: Validate complete dependency closure and manifest before publishing a single snapshot handle; storage/runtime own atomic publication.

Failure disposition: Failed activation retains previous snapshot; readers never mix editions.

Acceptance: Concurrent readers observe either complete old or complete new snapshot.

Evidence required: versioned fixture, independent expected result, provider and consumer test identifiers, snapshot digest and execution record. Status: unexecuted.

## Source and migration

Prior pinned inspection a8b5ac33941a5a008718c45c6771f0d78de503d3 identified a static ISO currency table and currency precision fallback. This batch does not freshly inspect source. Preserve existing exports until consumers migrate; introduce explicit versioned lookup alongside legacy helpers, compare historical fixtures, then retire fallback only after consumer qualification. Do not infer that other specialist implementations exist.

## Release gate

Require all RD acceptance cases, offline and concurrent activation tests, security evidence, historical replay and consumer compatibility. No D4 promotion.


## Batch 70 — concurrency reconciliation

CD-03/CD-04 require immutable snapshot handles and durable compare-and-swap activation at Storage/Runtime boundary; CD-08 requires explicit rate revision precedence.

See `assurance/CONCURRENCY-DISTRIBUTED-QUALIFICATION.md` for acceptance and evidence.


## Batch 104 — Temporal and reference closure
22 existing FC contracts refined in `assurance/TEMPORAL-REFERENCE-PREREQUISITE-CLOSURE.md` (Common root). Strict date/instant separation, explicit clock failure and immutable as-known reference selection required. 148800 Python calendar reference comparisons passed; no Rust conformance or readiness promotion. No new admitted edges.
