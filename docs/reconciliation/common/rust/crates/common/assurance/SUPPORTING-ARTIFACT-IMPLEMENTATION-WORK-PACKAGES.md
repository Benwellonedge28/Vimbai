# Batch 187 — Supporting artifact implementation work packages

Design only. Inherited pinned Cargo.toml evidence: blob e18af7884027933ae32f74721af173324037c3f8. No fresh source retrieval or Rust execution. All fixture expectations are proposed, not results.

## FC-401 — `COMMON-DESIGN.md`

- **Responsibility:** Maintain normative design for COMMON-DESIGN.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Comprehensive design specification for `common/`; 1. Repository verification and institutional purpose; 2. Observed source and migration ownership; 3. Proposed expanded structure; 4. Exact numerical and monetary architecture
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval

**Inherited artifact contract:**

Acceptance case: all 487 IDs and paths match public register; preserve 300 OVL, 20 CO and 36 DA identifiers; distinguish design from implementation.

Artifact contract: Require independent review and reproducible evidence before admission.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Reconcile all canonical paths and original finding IDs, preserve historical evidence and distinguish proposed from admitted contracts; verify archive manifest and independent review.

**Dependency routing:**

| FC-401 | `COMMON-DESIGN.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-402 — `Cargo.toml`

- **Responsibility:** Declare approved package targets and dependencies
- **Inputs:** Reviewed ADRs, target list and dependency versions
- **Outputs:** Cargo manifest
- **Invariant:** No unapproved workspace dependency or unsafe first-party code
- **Failure:** Unresolved dependency or target conflict
- **Semantic prerequisite:** ADR-001/003 and R1
- **Acceptance:** Cargo metadata and locked builds resolve approved targets; no duplicate test registration

**Inherited artifact contract:**

Acceptance case: workspace inheritance; resolve dependencies with locked build; no reverse dependency on domains or Ledger Core; qualify feature combinations.

Artifact contract: Require independent review and reproducible evidence before admission.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Inspect current workspace manifest and lockfile; qualify dependencies, feature combinations, nested test and benchmark registration, supported targets and forbidden reverse dependencies. Record locked Cargo metadata and build results.

**Dependency routing:**

| FC-402 | `Cargo.toml` | 1 | 1 |  |  | Cargo metadata and locked builds resolve approved targets; no duplicate test registration |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-403 — `benches/accumulation.rs`

- **Responsibility:** Measure accumulation scaling under configurable workloads
- **Inputs:** Validated inputs, size/precision sweep and resource budget
- **Outputs:** Timing and resource measurements with environment metadata
- **Invariant:** Assert correct result before timing; no fabricated thresholds
- **Failure:** Incorrect result or exhausted workload reported separately
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified accumulation interfaces
- **Acceptance:** partitioned exact sums equal serial sum; failed update preserves prior state

**Inherited artifact contract:**

Acceptance case: sum signed exact values across partition permutations; compare with rational oracle.

Artifact contract: Measure latency distribution, throughput and peak memory over caller-selected increasing workloads; validate output against oracle outside timed section; record hardware, build, dataset and baseline; no invented threshold.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust benchmark for: sum signed exact values across partition permutations; compare with rational oracle. Verify correctness outside timing, sweep caller-selected sizes and record latency distribution, throughput, peak memory, target and baseline. Register actual Cargo bench target and qualify any harness dependency.

**Dependency routing:**

| FC-403 | `benches/accumulation.rs` | 1 | 1 |  |  | partitioned exact sums equal serial sum; failed update preserves prior state |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-404 — `benches/allocation.rs`

- **Responsibility:** Measure allocation scaling under configurable workloads
- **Inputs:** Validated inputs, size/precision sweep and resource budget
- **Outputs:** Timing and resource measurements with environment metadata
- **Invariant:** Assert correct result before timing; no fabricated thresholds
- **Failure:** Incorrect result or exhausted workload reported separately
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified allocation interfaces
- **Acceptance:** signed allocation conserves exact total; deterministic residual tie handling

**Inherited artifact contract:**

Acceptance case: allocate 2 quanta to three equal weights: stable IDs A,B,C receive 1,1,0; negative target mirrors sign.

Artifact contract: Measure latency distribution, throughput and peak memory over caller-selected increasing workloads; validate output against oracle outside timed section; record hardware, build, dataset and baseline; no invented threshold.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust benchmark for: allocate 2 quanta to three equal weights: stable IDs A,B,C receive 1,1,0; negative target mirrors sign. Verify correctness outside timing, sweep caller-selected sizes and record latency distribution, throughput, peak memory, target and baseline. Register actual Cargo bench target and qualify any harness dependency.

**Dependency routing:**

| FC-404 | `benches/allocation.rs` | 1 | 1 |  |  | signed allocation conserves exact total; deterministic residual tie handling |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-405 — `benches/encoding.rs`

- **Responsibility:** Measure encoding scaling under configurable workloads
- **Inputs:** Validated inputs, size/precision sweep and resource budget
- **Outputs:** Timing and resource measurements with environment metadata
- **Invariant:** Assert correct result before timing; no fabricated thresholds
- **Failure:** Incorrect result or exhausted workload reported separately
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified encoding interfaces
- **Acceptance:** duplicate fields reject; null, absent and zero remain distinct

**Inherited artifact contract:**

Acceptance case: duplicate JSON keys rejected before collapse; canonical bytes stable across map order; unknown edition fails.

Artifact contract: Measure latency distribution, throughput and peak memory over caller-selected increasing workloads; validate output against oracle outside timed section; record hardware, build, dataset and baseline; no invented threshold.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust benchmark for: duplicate JSON keys rejected before collapse; canonical bytes stable across map order; unknown edition fails. Verify correctness outside timing, sweep caller-selected sizes and record latency distribution, throughput, peak memory, target and baseline. Register actual Cargo bench target and qualify any harness dependency.

**Dependency routing:**

| FC-405 | `benches/encoding.rs` | 1 | 1 |  |  | duplicate fields reject; null, absent and zero remain distinct |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-406 — `benches/hashing.rs`

- **Responsibility:** Measure hashing scaling under configurable workloads
- **Inputs:** Validated inputs, size/precision sweep and resource budget
- **Outputs:** Timing and resource measurements with environment metadata
- **Invariant:** Assert correct result before timing; no fabricated thresholds
- **Failure:** Incorrect result or exhausted workload reported separately
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified hashing interfaces
- **Acceptance:** chunked and single-pass digest agree for same bytes

**Inherited artifact contract:**

Acceptance case: streamed digest equals one-shot for empty and block-boundary inputs; record algorithm edition.

Artifact contract: Measure latency distribution, throughput and peak memory over caller-selected increasing workloads; validate output against oracle outside timed section; record hardware, build, dataset and baseline; no invented threshold.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust benchmark for: streamed digest equals one-shot for empty and block-boundary inputs; record algorithm edition. Verify correctness outside timing, sweep caller-selected sizes and record latency distribution, throughput, peak memory, target and baseline. Register actual Cargo bench target and qualify any harness dependency.

**Dependency routing:**

| FC-406 | `benches/hashing.rs` | 1 | 1 |  |  | chunked and single-pass digest agree for same bytes |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-407 — `benches/identifiers.rs`

- **Responsibility:** Measure identifiers scaling under configurable workloads
- **Inputs:** Validated inputs, size/precision sweep and resource budget
- **Outputs:** Timing and resource measurements with environment metadata
- **Invariant:** Assert correct result before timing; no fabricated thresholds
- **Failure:** Incorrect result or exhausted workload reported separately
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified identifiers interfaces
- **Acceptance:** same local ID in different namespaces remains distinct

**Inherited artifact contract:**

Acceptance case: distinct namespaces and revisions remain distinct; collision is explicit, not silently overwritten.

Artifact contract: Measure latency distribution, throughput and peak memory over caller-selected increasing workloads; validate output against oracle outside timed section; record hardware, build, dataset and baseline; no invented threshold.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust benchmark for: distinct namespaces and revisions remain distinct; collision is explicit, not silently overwritten. Verify correctness outside timing, sweep caller-selected sizes and record latency distribution, throughput, peak memory, target and baseline. Register actual Cargo bench target and qualify any harness dependency.

**Dependency routing:**

| FC-407 | `benches/identifiers.rs` | 1 | 1 |  |  | same local ID in different namespaces remains distinct |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-408 — `benches/monetary.rs`

- **Responsibility:** Measure monetary scaling under configurable workloads
- **Inputs:** Validated inputs, size/precision sweep and resource budget
- **Outputs:** Timing and resource measurements with environment metadata
- **Invariant:** Assert correct result before timing; no fabricated thresholds
- **Failure:** Incorrect result or exhausted workload reported separately
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified monetary interfaces
- **Acceptance:** USD plus EUR rejects; 0.0000001 preserved internally

**Inherited artifact contract:**

Acceptance case: 9007199254740993.123456 survives exact lexical round trip; null differs from zero.

Artifact contract: Measure latency distribution, throughput and peak memory over caller-selected increasing workloads; validate output against oracle outside timed section; record hardware, build, dataset and baseline; no invented threshold.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust benchmark for: 9007199254740993.123456 survives exact lexical round trip; null differs from zero. Verify correctness outside timing, sweep caller-selected sizes and record latency distribution, throughput, peak memory, target and baseline. Register actual Cargo bench target and qualify any harness dependency.

**Dependency routing:**

| FC-408 | `benches/monetary.rs` | 1 | 1 |  |  | USD plus EUR rejects; 0.0000001 preserved internally |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-409 — `benches/numerical.rs`

- **Responsibility:** Measure numerical scaling under configurable workloads
- **Inputs:** Validated inputs, size/precision sweep and resource budget
- **Outputs:** Timing and resource measurements with environment metadata
- **Invariant:** Assert correct result before timing; no fabricated thresholds
- **Failure:** Incorrect result or exhausted workload reported separately
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified numerical interfaces
- **Acceptance:** solver convergence bounds verified; nonconvergence reported

**Inherited artifact contract:**

Acceptance case: root brackets and residual bounds retained; exhausted iteration budget yields typed failure.

Artifact contract: Measure latency distribution, throughput and peak memory over caller-selected increasing workloads; validate output against oracle outside timed section; record hardware, build, dataset and baseline; no invented threshold.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust benchmark for: root brackets and residual bounds retained; exhausted iteration budget yields typed failure. Verify correctness outside timing, sweep caller-selected sizes and record latency distribution, throughput, peak memory, target and baseline. Register actual Cargo bench target and qualify any harness dependency.

**Dependency routing:**

| FC-409 | `benches/numerical.rs` | 1 | 1 |  |  | solver convergence bounds verified; nonconvergence reported |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-410 — `conformance/PORTABLE-CONFORMANCE.md`

- **Responsibility:** Maintain normative design for PORTABLE-CONFORMANCE.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with PC-01 — Vector envelope; PC-02 — Independent oracle; PC-03 — Harness ownership; PC-04 — Portable execution; PC-05 — Negative and metamorphic tests
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval

**Inherited artifact contract:**

Acceptance case: reject unknown vector schema; report every case ID and oracle edition; missing vectors fail qualification; document cross-target comparison and independent execution.

Artifact contract: Require independent review and reproducible evidence before admission.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: reject unknown vector schema; report every case ID and oracle edition; missing vectors fail qualification; document cross-target comparison and independent execution. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-410 | `conformance/PORTABLE-CONFORMANCE.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-411 — `examples/exact_money.rs`

- **Responsibility:** Demonstrate exact monetary operations
- **Inputs:** Explicit currency identity and decimal strings
- **Outputs:** Runnable example with checked results
- **Invariant:** No float or implicit conversion
- **Failure:** Invalid amount or incompatible currency
- **Semantic prerequisite:** specifications/MONETARY-SEMANTICS.md
- **Acceptance:** 0.1 plus 0.2 equals 0.3; cross-currency addition rejects

**Inherited artifact contract:**

Acceptance case: 9007199254740993.123456 survives exact lexical round trip; null differs from zero; demonstrate typed errors and no float conversion.

Artifact contract: Require independent review and reproducible evidence before admission.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement compilable Safe Rust example for: 9007199254740993.123456 survives exact lexical round trip; null differs from zero; demonstrate typed errors and no float conversion. Use authoritative public interfaces, propagate errors, and verify output against independent expected values.

**Dependency routing:**

| FC-411 | `examples/exact_money.rs` | 2 | 2 | FC-414 |  | 0.1 plus 0.2 equals 0.3; cross-currency addition rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-412 — `specifications/CANONICAL-ENCODING.md`

- **Responsibility:** Maintain normative design for CANONICAL-ENCODING.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with 1. Versioned encoding contract; 2. Proposed decimal and integer grammar; 3. Text and structure; 4. Digest boundary; 5. Failure and resource model
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval

**Inherited artifact contract:**

Acceptance case: duplicate JSON keys rejected before collapse; canonical bytes stable across map order; unknown edition fails.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: duplicate JSON keys rejected before collapse; canonical bytes stable across map order; unknown edition fails. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-412 | `specifications/CANONICAL-ENCODING.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-413 — `specifications/EXACT-NUMERIC-SEMANTICS.md`

- **Responsibility:** Maintain normative design for EXACT-NUMERIC-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Representation and equality; Arithmetic; Approximation and quantization; Resource and reproducibility; Acceptance vectors
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval

**Inherited artifact contract:**

Acceptance case: signed rational arithmetic; 1/3 + 2/3 = 1; division by zero is typed failure.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: signed rational arithmetic; 1/3 + 2/3 = 1; division by zero is typed failure. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-413 | `specifications/EXACT-NUMERIC-SEMANTICS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-414 — `specifications/MONETARY-SEMANTICS.md`

- **Responsibility:** Maintain normative design for MONETARY-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Value and identity; Operations; Allocation; Boundaries and historical compatibility; Acceptance vectors
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval

**Inherited artifact contract:**

Acceptance case: 9007199254740993.123456 survives exact lexical round trip; null differs from zero.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: 9007199254740993.123456 survives exact lexical round trip; null differs from zero. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-414 | `specifications/MONETARY-SEMANTICS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-415 — `specifications/RESOURCE-AND-FAILURE-MODEL.md`

- **Responsibility:** Maintain normative design for RESOURCE-AND-FAILURE-MODEL.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with RFM-01 — Budget contract; RFM-02 — Numerical growth; RFM-03 — Streaming and cancellation; RFM-04 — Failure atomicity; RFM-05 — Concurrency and isolation
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval

**Inherited artifact contract:**

Acceptance case: caller budget exhausted returns typed failure; no partial success or hidden fixed cap.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: caller budget exhausted returns typed failure; no partial success or hidden fixed cap. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-415 | `specifications/RESOURCE-AND-FAILURE-MODEL.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-416 — `test_vectors/arithmetic/vectors.json`

- **Responsibility:** Portable independent oracle dataset for arithmetic
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** 0.1 + 0.2 equals 0.3; division by zero fails

**Inherited artifact contract:**

Acceptance case: signed rational arithmetic; 1/3 + 2/3 = 1; division by zero is typed failure.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: signed rational arithmetic; 1/3 + 2/3 = 1; division by zero is typed failure. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-416 | `test_vectors/arithmetic/vectors.json` | 1 | 1 |  |  | 0.1 + 0.2 equals 0.3; division by zero fails |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-417 — `test_vectors/compatibility/vectors.json`

- **Responsibility:** Portable independent oracle dataset for compatibility
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** historical bytes remain unchanged; unknown edition rejects

**Inherited artifact contract:**

Acceptance case: legacy 2.675 binary rounding differs from exact decimal ties-even 2.68; retain explicitly labelled legacy result.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: legacy 2.675 binary rounding differs from exact decimal ties-even 2.68; retain explicitly labelled legacy result. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-417 | `test_vectors/compatibility/vectors.json` | 1 | 1 |  |  | historical bytes remain unchanged; unknown edition rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-418 — `test_vectors/cryptographic/vectors.json`

- **Responsibility:** Portable independent oracle dataset for cryptographic
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** known digest vectors match independent oracle; unknown algorithm rejects

**Inherited artifact contract:**

Acceptance case: SHA-256 empty bytes = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; streaming equals one-shot.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: SHA-256 empty bytes = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; streaming equals one-shot. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-418 | `test_vectors/cryptographic/vectors.json` | 1 | 1 |  |  | known digest vectors match independent oracle; unknown algorithm rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-419 — `test_vectors/manifest.json`

- **Responsibility:** Bind every vector dataset to identity and digest
- **Inputs:** Canonical dataset paths, editions and exact bytes
- **Outputs:** Complete manifest
- **Invariant:** Unique case and dataset IDs; no missing dataset
- **Failure:** Digest mismatch or unknown schema
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md
- **Acceptance:** Reject omitted, duplicate or altered dataset

**Inherited artifact contract:**

Acceptance case: enumerate each vector path, schema edition, digest and oracle provenance; reject missing, duplicate or tampered entries.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Bind every fixture path, schema edition, digest and oracle provenance; reject missing, duplicate, extra or mismatched entries before execution.

**Dependency routing:**

| FC-419 | `test_vectors/manifest.json` | 2 | 2 | FC-410 |  | Reject omitted, duplicate or altered dataset |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-420 — `test_vectors/monetary/vectors.json`

- **Responsibility:** Portable independent oracle dataset for monetary
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** USD plus EUR rejects; 0.0000001 preserved internally

**Inherited artifact contract:**

Acceptance case: 9007199254740993.123456 survives exact lexical round trip; null differs from zero.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: 9007199254740993.123456 survives exact lexical round trip; null differs from zero. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-420 | `test_vectors/monetary/vectors.json` | 1 | 1 |  |  | USD plus EUR rejects; 0.0000001 preserved internally |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-421 — `test_vectors/temporal/vectors.json`

- **Responsibility:** Portable independent oracle dataset for temporal
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** adjacent half-open intervals do not double count; ambiguous local time rejects

**Inherited artifact contract:**

Acceptance case: 2000-02-29 valid; 2100-02-29 invalid; effective cutoff excludes later recorded revisions.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: 2000-02-29 valid; 2100-02-29 invalid; effective cutoff excludes later recorded revisions. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-421 | `test_vectors/temporal/vectors.json` | 1 | 1 |  |  | adjacent half-open intervals do not double count; ambiguous local time rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-422 — `tests/allocation/cases.rs`

- **Responsibility:** Execute allocation positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** signed allocation conserves exact total; deterministic residual tie handling

**Inherited artifact contract:**

Acceptance case: allocate 2 quanta to three equal weights: stable IDs A,B,C receive 1,1,0; negative target mirrors sign.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: allocate 2 quanta to three equal weights: stable IDs A,B,C receive 1,1,0; negative target mirrors sign. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-422 | `tests/allocation/cases.rs` | 1 | 1 |  |  | signed allocation conserves exact total; deterministic residual tie handling |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-423 — `tests/arithmetic/cases.rs`

- **Responsibility:** Execute arithmetic positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** 0.1 + 0.2 equals 0.3; division by zero fails

**Inherited artifact contract:**

Acceptance case: signed rational arithmetic; 1/3 + 2/3 = 1; division by zero is typed failure.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: signed rational arithmetic; 1/3 + 2/3 = 1; division by zero is typed failure. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-423 | `tests/arithmetic/cases.rs` | 1 | 1 |  |  | 0.1 + 0.2 equals 0.3; division by zero fails |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-424 — `tests/compatibility/cases.rs`

- **Responsibility:** Execute compatibility positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** historical bytes remain unchanged; unknown edition rejects

**Inherited artifact contract:**

Acceptance case: legacy 2.675 binary rounding differs from exact decimal ties-even 2.68; retain explicitly labelled legacy result.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: legacy 2.675 binary rounding differs from exact decimal ties-even 2.68; retain explicitly labelled legacy result. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-424 | `tests/compatibility/cases.rs` | 1 | 1 |  |  | historical bytes remain unchanged; unknown edition rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-425 — `tests/concurrency/cases.rs`

- **Responsibility:** Execute concurrency positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** failed concurrent update cannot publish partial state; partition sums equal exact serial sum

**Inherited artifact contract:**

Acceptance case: parallel independent calls equal serial outputs; cancellation does not publish partial result.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: parallel independent calls equal serial outputs; cancellation does not publish partial result. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-425 | `tests/concurrency/cases.rs` | 1 | 1 |  |  | failed concurrent update cannot publish partial state; partition sums equal exact serial sum |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-426 — `tests/conformance.rs`

- **Responsibility:** Register foundational nested cases once
- **Inputs:** Foundation case modules and manifest
- **Outputs:** Cargo-discoverable harness
- **Invariant:** No duplicate execution or omitted case
- **Failure:** Missing module or failed assertion
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md
- **Acceptance:** Enumerate every foundational group and reject missing cases

**Inherited artifact contract:**

Acceptance case: reject unknown vector schema; report every case ID and oracle edition; missing vectors fail qualification.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: reject unknown vector schema; report every case ID and oracle edition; missing vectors fail qualification. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-426 | `tests/conformance.rs` | 2 | 2 | FC-410 |  | Enumerate every foundational group and reject missing cases |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-427 — `tests/conformance/cases.rs`

- **Responsibility:** Execute conformance positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** missing or duplicate case ID blocks coverage

**Inherited artifact contract:**

Acceptance case: reject unknown vector schema; report every case ID and oracle edition; missing vectors fail qualification.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: reject unknown vector schema; report every case ID and oracle edition; missing vectors fail qualification. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-427 | `tests/conformance/cases.rs` | 1 | 1 |  |  | missing or duplicate case ID blocks coverage |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-428 — `tests/cross_component.rs`

- **Responsibility:** Verify composition of shared primitives and specialists
- **Inputs:** Qualified money, currency, units, calendar and mathematical interfaces
- **Outputs:** Composition assertions
- **Invariant:** No second implementation or duplicate unit tests
- **Failure:** Incompatible evidence or wrong composed result
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md
- **Acceptance:** Currency conversion and temporal discounting preserve exact evidence and reject incompatible inputs

**Inherited artifact contract:**

Acceptance case: Money→Wire→Money exact round trip; no reverse dependency on Ledger Core; distinguish invalid and missing.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: Money→Wire→Money exact round trip; no reverse dependency on Ledger Core; distinguish invalid and missing. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-428 | `tests/cross_component.rs` | 2 | 2 | FC-410 |  | Currency conversion and temporal discounting preserve exact evidence and reject incompatible inputs |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-429 — `tests/cryptography/cases.rs`

- **Responsibility:** Execute cryptography positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** known digest vectors match independent oracle; interrupted stream has no final digest

**Inherited artifact contract:**

Acceptance case: SHA-256 empty bytes = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; streaming equals one-shot.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: SHA-256 empty bytes = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; streaming equals one-shot. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-429 | `tests/cryptography/cases.rs` | 1 | 1 |  |  | known digest vectors match independent oracle; interrupted stream has no final digest |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-430 — `tests/determinism/cases.rs`

- **Responsibility:** Execute determinism positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** pinned input and edition produce identical canonical bytes across targets

**Inherited artifact contract:**

Acceptance case: permuted equivalent inputs and supported target builds produce same canonical result or documented bounded equivalence.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: permuted equivalent inputs and supported target builds produce same canonical result or documented bounded equivalence. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-430 | `tests/determinism/cases.rs` | 1 | 1 |  |  | pinned input and edition produce identical canonical bytes across targets |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-431 — `tests/encoding/cases.rs`

- **Responsibility:** Execute encoding positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** duplicate fields reject; null, absent and zero remain distinct

**Inherited artifact contract:**

Acceptance case: duplicate JSON keys rejected before collapse; canonical bytes stable across map order; unknown edition fails.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: duplicate JSON keys rejected before collapse; canonical bytes stable across map order; unknown edition fails. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-431 | `tests/encoding/cases.rs` | 1 | 1 |  |  | duplicate fields reject; null, absent and zero remain distinct |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-432 — `tests/identifiers/cases.rs`

- **Responsibility:** Execute identifiers positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** same local ID in different namespaces remains distinct

**Inherited artifact contract:**

Acceptance case: distinct namespaces and revisions remain distinct; collision is explicit, not silently overwritten.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: distinct namespaces and revisions remain distinct; collision is explicit, not silently overwritten. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-432 | `tests/identifiers/cases.rs` | 1 | 1 |  |  | same local ID in different namespaces remains distinct |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-433 — `tests/monetary/cases.rs`

- **Responsibility:** Execute monetary positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** USD plus EUR rejects; 0.0000001 preserved internally

**Inherited artifact contract:**

Acceptance case: 9007199254740993.123456 survives exact lexical round trip; null differs from zero.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: 9007199254740993.123456 survives exact lexical round trip; null differs from zero. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-433 | `tests/monetary/cases.rs` | 1 | 1 |  |  | USD plus EUR rejects; 0.0000001 preserved internally |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-434 — `tests/precision/cases.rs`

- **Responsibility:** Execute precision positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** 1/3 remains rational or explicitly bounded; no silent rounding

**Inherited artifact contract:**

Acceptance case: 2.675 exact ties-even at scale 2 = 2.68; enclosure straddling boundary cannot claim unique quantisation.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: 2.675 exact ties-even at scale 2 = 2.68; enclosure straddling boundary cannot claim unique quantisation. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-434 | `tests/precision/cases.rs` | 1 | 1 |  |  | 1/3 remains rational or explicitly bounded; no silent rounding |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-435 — `tests/properties/cases.rs`

- **Responsibility:** Execute properties positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** exact associativity and allocation conservation; no approximate associativity assumption

**Inherited artifact contract:**

Acceptance case: signed conservation, inverse where defined, monotonicity and permutation invariance with recorded seeds.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: signed conservation, inverse where defined, monotonicity and permutation invariance with recorded seeds. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-435 | `tests/properties/cases.rs` | 1 | 1 |  |  | exact associativity and allocation conservation; no approximate associativity assumption |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-436 — `tests/resource_limits/cases.rs`

- **Responsibility:** Execute resource_limits positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** huge exponent under small budget rejects before expansion; cancellation leaves no success

**Inherited artifact contract:**

Acceptance case: caller budget exhausted returns typed failure; no partial success or hidden fixed cap.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: caller budget exhausted returns typed failure; no partial success or hidden fixed cap. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-436 | `tests/resource_limits/cases.rs` | 1 | 1 |  |  | huge exponent under small budget rejects before expansion; cancellation leaves no success |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-437 — `tests/secret.rs`

- **Responsibility:** Verify sensitive diagnostic handling
- **Inputs:** Synthetic secret-bearing input and error paths
- **Outputs:** Redaction assertions
- **Invariant:** No actual secrets or sensitive payloads in diagnostics
- **Failure:** Secret leakage or unredacted error
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md
- **Acceptance:** Synthetic marker absent from error/debug output where confidentiality required

**Inherited artifact contract:**

Acceptance case: missing secret differs from blank; no secret in diagnostics; legacy adapter migration requires Security ownership.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: missing secret differs from blank; no secret in diagnostics; legacy adapter migration requires Security ownership. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-437 | `tests/secret.rs` | 2 | 2 | FC-415 |  | Synthetic marker absent from error/debug output where confidentiality required |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-438 — `tests/specialists.rs`

- **Responsibility:** Register all sixteen specialist modules once
- **Inputs:** Specialist contract modules and manifest
- **Outputs:** Cargo-discoverable harness
- **Invariant:** Exactly one registration per specialist
- **Failure:** Missing or duplicate specialist
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md
- **Acceptance:** All sixteen groups discovered and executed

**Inherited artifact contract:**

Acceptance case: exercise each specialist public entry with qualified snapshot and missing evidence; no cross-owner fallback.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: exercise each specialist public entry with qualified snapshot and missing evidence; no cross-owner fallback. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-438 | `tests/specialists.rs` | 2 | 2 | FC-410 |  | All sixteen groups discovered and executed |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-439 — `tests/temporal/cases.rs`

- **Responsibility:** Execute temporal positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** adjacent half-open intervals do not double count; ambiguous local time rejects

**Inherited artifact contract:**

Acceptance case: 2000-02-29 valid; 2100-02-29 invalid; effective cutoff excludes later recorded revisions.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: 2000-02-29 valid; 2100-02-29 invalid; effective cutoff excludes later recorded revisions. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-439 | `tests/temporal/cases.rs` | 1 | 1 |  |  | adjacent half-open intervals do not double count; ambiguous local time rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-440 — `specifications/currency/IDENTITY-AND-DENOMINATION.md`

- **Responsibility:** Maintain normative design for IDENTITY-AND-DENOMINATION.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational

**Inherited artifact contract:**

Acceptance case: unknown currency rejected; JPY minor scale 0 and USD scale 2 in qualified fixture; no default scale.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: unknown currency rejected; JPY minor scale 0 and USD scale 2 in qualified fixture; no default scale. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-440 | `specifications/currency/IDENTITY-AND-DENOMINATION.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-441 — `test_vectors/currency/vectors.json`

- **Responsibility:** Portable independent oracle dataset for currency
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational

**Inherited artifact contract:**

Acceptance case: unknown currency rejected; JPY minor scale 0 and USD scale 2 in qualified fixture; no default scale.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: unknown currency rejected; JPY minor scale 0 and USD scale 2 in qualified fixture; no default scale. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-441 | `test_vectors/currency/vectors.json` | 1 | 1 |  |  | historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-442 — `tests/currency/contracts.rs`

- **Responsibility:** Execute currency positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational

**Inherited artifact contract:**

Acceptance case: unknown currency rejected; JPY minor scale 0 and USD scale 2 in qualified fixture; no default scale.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: unknown currency rejected; JPY minor scale 0 and USD scale 2 in qualified fixture; no default scale. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-442 | `tests/currency/contracts.rs` | 1 | 1 |  |  | historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-443 — `specifications/financial_instruments/PAYOFF-SEMANTICS.md`

- **Responsibility:** Maintain normative design for PAYOFF-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; call at strike returns zero; missing fixing remains unresolved

**Inherited artifact contract:**

Acceptance case: call strike 100 expiry spot 130 payoff 30 before premium; missing observation is failure.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: call strike 100 expiry spot 130 payoff 30 before premium; missing observation is failure. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-443 | `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; call at strike returns zero; missing fixing remains unresolved |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-444 — `test_vectors/financial_instruments/vectors.json`

- **Responsibility:** Portable independent oracle dataset for financial_instruments
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** call at strike returns zero; missing fixing remains unresolved

**Inherited artifact contract:**

Acceptance case: call strike 100 expiry spot 130 payoff 30 before premium; missing observation is failure.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: call strike 100 expiry spot 130 payoff 30 before premium; missing observation is failure. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-444 | `test_vectors/financial_instruments/vectors.json` | 1 | 1 |  |  | call at strike returns zero; missing fixing remains unresolved |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-445 — `tests/financial_instruments/contracts.rs`

- **Responsibility:** Execute financial_instruments positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** call at strike returns zero; missing fixing remains unresolved

**Inherited artifact contract:**

Acceptance case: call strike 100 expiry spot 130 payoff 30 before premium; missing observation is failure.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: call strike 100 expiry spot 130 payoff 30 before premium; missing observation is failure. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-445 | `tests/financial_instruments/contracts.rs` | 1 | 1 |  |  | call at strike returns zero; missing fixing remains unresolved |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-446 — `specifications/units/DIMENSIONAL-ALGEBRA.md`

- **Responsibility:** Maintain normative design for DIMENSIONAL-ALGEBRA.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; 1 metre equals 100 centimetres; incompatible dimensions reject

**Inherited artifact contract:**

Acceptance case: 2 km = 2000 m; incompatible dimensions rejected; affine temperature conversion distinguished from differences.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: 2 km = 2000 m; incompatible dimensions rejected; affine temperature conversion distinguished from differences. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-446 | `specifications/units/DIMENSIONAL-ALGEBRA.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; 1 metre equals 100 centimetres; incompatible dimensions reject |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-447 — `test_vectors/units/vectors.json`

- **Responsibility:** Portable independent oracle dataset for units
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** 1 metre equals 100 centimetres; incompatible dimensions reject

**Inherited artifact contract:**

Acceptance case: 2 km = 2000 m; incompatible dimensions rejected; affine temperature conversion distinguished from differences.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: 2 km = 2000 m; incompatible dimensions rejected; affine temperature conversion distinguished from differences. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-447 | `test_vectors/units/vectors.json` | 1 | 1 |  |  | 1 metre equals 100 centimetres; incompatible dimensions reject |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-448 — `tests/units/contracts.rs`

- **Responsibility:** Execute units positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** 1 metre equals 100 centimetres; incompatible dimensions reject

**Inherited artifact contract:**

Acceptance case: 2 km = 2000 m; incompatible dimensions rejected; affine temperature conversion distinguished from differences.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: 2 km = 2000 m; incompatible dimensions rejected; affine temperature conversion distinguished from differences. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-448 | `tests/units/contracts.rs` | 1 | 1 |  |  | 1 metre equals 100 centimetres; incompatible dimensions reject |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-449 — `specifications/commodities/REFERENCE-SEMANTICS.md`

- **Responsibility:** Maintain normative design for REFERENCE-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; wet-to-dry conversion without moisture evidence rejects

**Inherited artifact contract:**

Acceptance case: 100 kg wet mass at 15% wet-basis moisture yields 85 kg dry and 15 kg water; missing basis rejected.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: 100 kg wet mass at 15% wet-basis moisture yields 85 kg dry and 15 kg water; missing basis rejected. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-449 | `specifications/commodities/REFERENCE-SEMANTICS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; wet-to-dry conversion without moisture evidence rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-450 — `test_vectors/commodities/vectors.json`

- **Responsibility:** Portable independent oracle dataset for commodities
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** wet-to-dry conversion without moisture evidence rejects

**Inherited artifact contract:**

Acceptance case: 100 kg wet mass at 15% wet-basis moisture yields 85 kg dry and 15 kg water; missing basis rejected.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: 100 kg wet mass at 15% wet-basis moisture yields 85 kg dry and 15 kg water; missing basis rejected. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-450 | `test_vectors/commodities/vectors.json` | 1 | 1 |  |  | wet-to-dry conversion without moisture evidence rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-451 — `tests/commodities/contracts.rs`

- **Responsibility:** Execute commodities positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** wet-to-dry conversion without moisture evidence rejects

**Inherited artifact contract:**

Acceptance case: 100 kg wet mass at 15% wet-basis moisture yields 85 kg dry and 15 kg water; missing basis rejected.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: 100 kg wet mass at 15% wet-basis moisture yields 85 kg dry and 15 kg water; missing basis rejected. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-451 | `tests/commodities/contracts.rs` | 1 | 1 |  |  | wet-to-dry conversion without moisture evidence rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-452 — `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md`

- **Responsibility:** Maintain normative design for AUTHORITY-AND-VALIDITY.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; overlapping authority claims remain distinct; historical as-known query unchanged

**Inherited artifact contract:**

Acceptance case: two competing authority claims retained; effective interval end excluded; late revision excluded by knowledge cutoff.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: two competing authority claims retained; effective interval end excluded; late revision excluded by knowledge cutoff. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-452 | `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; overlapping authority claims remain distinct; historical as-known query unchanged |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-453 — `test_vectors/jurisdiction/vectors.json`

- **Responsibility:** Portable independent oracle dataset for jurisdiction
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** overlapping authority claims remain distinct; historical as-known query unchanged

**Inherited artifact contract:**

Acceptance case: two competing authority claims retained; effective interval end excluded; late revision excluded by knowledge cutoff.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: two competing authority claims retained; effective interval end excluded; late revision excluded by knowledge cutoff. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-453 | `test_vectors/jurisdiction/vectors.json` | 1 | 1 |  |  | overlapping authority claims remain distinct; historical as-known query unchanged |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-454 — `tests/jurisdiction/contracts.rs`

- **Responsibility:** Execute jurisdiction positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** overlapping authority claims remain distinct; historical as-known query unchanged

**Inherited artifact contract:**

Acceptance case: two competing authority claims retained; effective interval end excluded; late revision excluded by knowledge cutoff.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: two competing authority claims retained; effective interval end excluded; late revision excluded by knowledge cutoff. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-454 | `tests/jurisdiction/contracts.rs` | 1 | 1 |  |  | overlapping authority claims remain distinct; historical as-known query unchanged |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-455 — `specifications/calendar/TEMPORAL-CONVENTIONS.md`

- **Responsibility:** Maintain normative design for TEMPORAL-CONVENTIONS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; 1900 leap day rejects; ACT/365F one day equals 1/365

**Inherited artifact contract:**

Acceptance case: Gregorian leap rule: 2000 valid leap year, 2100 not; invalid day rejected.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: Gregorian leap rule: 2000 valid leap year, 2100 not; invalid day rejected. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-455 | `specifications/calendar/TEMPORAL-CONVENTIONS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; 1900 leap day rejects; ACT/365F one day equals 1/365 |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-456 — `test_vectors/calendar/vectors.json`

- **Responsibility:** Portable independent oracle dataset for calendar
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** 1900 leap day rejects; ACT/365F one day equals 1/365

**Inherited artifact contract:**

Acceptance case: Gregorian leap rule: 2000 valid leap year, 2100 not; invalid day rejected.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: Gregorian leap rule: 2000 valid leap year, 2100 not; invalid day rejected. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-456 | `test_vectors/calendar/vectors.json` | 1 | 1 |  |  | 1900 leap day rejects; ACT/365F one day equals 1/365 |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-457 — `tests/calendar/contracts.rs`

- **Responsibility:** Execute calendar positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** 1900 leap day rejects; ACT/365F one day equals 1/365

**Inherited artifact contract:**

Acceptance case: Gregorian leap rule: 2000 valid leap year, 2100 not; invalid day rejected.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: Gregorian leap rule: 2000 valid leap year, 2100 not; invalid day rejected. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-457 | `tests/calendar/contracts.rs` | 1 | 1 |  |  | 1900 leap day rejects; ACT/365F one day equals 1/365 |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-458 — `specifications/classification/SCHEME-SEMANTICS.md`

- **Responsibility:** Maintain normative design for SCHEME-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; code 001 preserves zeros; cyclic hierarchy rejects

**Inherited artifact contract:**

Acceptance case: code 001 distinct from 1; A→B→A rejected; directional mapping not equivalence.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: code 001 distinct from 1; A→B→A rejected; directional mapping not equivalence. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-458 | `specifications/classification/SCHEME-SEMANTICS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; code 001 preserves zeros; cyclic hierarchy rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-459 — `test_vectors/classification/vectors.json`

- **Responsibility:** Portable independent oracle dataset for classification
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** code 001 preserves zeros; cyclic hierarchy rejects

**Inherited artifact contract:**

Acceptance case: code 001 distinct from 1; A→B→A rejected; directional mapping not equivalence.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: code 001 distinct from 1; A→B→A rejected; directional mapping not equivalence. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-459 | `test_vectors/classification/vectors.json` | 1 | 1 |  |  | code 001 preserves zeros; cyclic hierarchy rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-460 — `tests/classification/contracts.rs`

- **Responsibility:** Execute classification positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** code 001 preserves zeros; cyclic hierarchy rejects

**Inherited artifact contract:**

Acceptance case: code 001 distinct from 1; A→B→A rejected; directional mapping not equivalence.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: code 001 distinct from 1; A→B→A rejected; directional mapping not equivalence. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-460 | `tests/classification/contracts.rs` | 1 | 1 |  |  | code 001 preserves zeros; cyclic hierarchy rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-461 — `specifications/standards/EDITION-AND-ADOPTION.md`

- **Responsibility:** Maintain normative design for EDITION-AND-ADOPTION.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; partial supersession retains unaffected provision

**Inherited artifact contract:**

Acceptance case: edition effective but not yet recorded excluded; missing adoption evidence not compliance pass.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: edition effective but not yet recorded excluded; missing adoption evidence not compliance pass. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-461 | `specifications/standards/EDITION-AND-ADOPTION.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; partial supersession retains unaffected provision |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-462 — `test_vectors/standards/vectors.json`

- **Responsibility:** Portable independent oracle dataset for standards
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** partial supersession retains unaffected provision

**Inherited artifact contract:**

Acceptance case: edition effective but not yet recorded excluded; missing adoption evidence not compliance pass.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: edition effective but not yet recorded excluded; missing adoption evidence not compliance pass. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-462 | `test_vectors/standards/vectors.json` | 1 | 1 |  |  | partial supersession retains unaffected provision |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-463 — `tests/standards/contracts.rs`

- **Responsibility:** Execute standards positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** partial supersession retains unaffected provision

**Inherited artifact contract:**

Acceptance case: edition effective but not yet recorded excluded; missing adoption evidence not compliance pass.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: edition effective but not yet recorded excluded; missing adoption evidence not compliance pass. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-463 | `tests/standards/contracts.rs` | 1 | 1 |  |  | partial supersession retains unaffected provision |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-464 — `specifications/market_data/OBSERVATION-PROVENANCE.md`

- **Responsibility:** Maintain normative design for OBSERVATION-PROVENANCE.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Identity and temporal model; Quote semantics; Eligibility and selection; Portability and acceptance
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view

**Inherited artifact contract:**

Acceptance case: same effective time competing quotes yield ambiguity absent qualified policy; future recorded correction excluded.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: same effective time competing quotes yield ambiguity absent qualified policy; future recorded correction excluded. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-464 | `specifications/market_data/OBSERVATION-PROVENANCE.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-465 — `test_vectors/market_data/vectors.json`

- **Responsibility:** Portable independent oracle dataset for market_data
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view

**Inherited artifact contract:**

Acceptance case: same effective time competing quotes yield ambiguity absent qualified policy; future recorded correction excluded.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: same effective time competing quotes yield ambiguity absent qualified policy; future recorded correction excluded. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-465 | `test_vectors/market_data/vectors.json` | 1 | 1 |  |  | bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-466 — `tests/market_data/contracts.rs`

- **Responsibility:** Execute market_data positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view

**Inherited artifact contract:**

Acceptance case: same effective time competing quotes yield ambiguity absent qualified policy; future recorded correction excluded.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: same effective time competing quotes yield ambiguity absent qualified policy; future recorded correction excluded. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-466 | `tests/market_data/contracts.rs` | 1 | 1 |  |  | bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-467 — `specifications/valuation/MEASUREMENT-MODELS.md`

- **Responsibility:** Maintain normative design for MEASUREMENT-MODELS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Measurement contract; Approaches; Measurement policy and uncertainty; Acceptance and failure
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved

**Inherited artifact contract:**

Acceptance case: one year cash flow 110 at 10% yields 100; missing assumption fails; model edition retained.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: one year cash flow 110 at 10% yields 100; missing assumption fails; model edition retained. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-467 | `specifications/valuation/MEASUREMENT-MODELS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-468 — `test_vectors/valuation/vectors.json`

- **Responsibility:** Portable independent oracle dataset for valuation
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved

**Inherited artifact contract:**

Acceptance case: one year cash flow 110 at 10% yields 100; missing assumption fails; model edition retained.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: one year cash flow 110 at 10% yields 100; missing assumption fails; model edition retained. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-468 | `test_vectors/valuation/vectors.json` | 1 | 1 |  |  | 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-469 — `tests/valuation/contracts.rs`

- **Responsibility:** Execute valuation positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved

**Inherited artifact contract:**

Acceptance case: one year cash flow 110 at 10% yields 100; missing assumption fails; model edition retained.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: one year cash flow 110 at 10% yields 100; missing assumption fails; model edition retained. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-469 | `tests/valuation/contracts.rs` | 1 | 1 |  |  | 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-470 — `specifications/financial_math/FINANCIAL-MODELS.md`

- **Responsibility:** Maintain normative design for FINANCIAL-MODELS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Model contract; Time value and curves; Schedules and solvers; Qualification
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; zero rate factor equals 1; multiple IRR roots not silently collapsed

**Inherited artifact contract:**

Acceptance case: cash flows -100,230,-132 have IRRs 10% and 20%; do not silently select one.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: cash flows -100,230,-132 have IRRs 10% and 20%; do not silently select one. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-470 | `specifications/financial_math/FINANCIAL-MODELS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; zero rate factor equals 1; multiple IRR roots not silently collapsed |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-471 — `test_vectors/financial_math/vectors.json`

- **Responsibility:** Portable independent oracle dataset for financial_math
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** zero rate factor equals 1; multiple IRR roots not silently collapsed

**Inherited artifact contract:**

Acceptance case: cash flows -100,230,-132 have IRRs 10% and 20%; do not silently select one.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: cash flows -100,230,-132 have IRRs 10% and 20%; do not silently select one. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-471 | `test_vectors/financial_math/vectors.json` | 1 | 1 |  |  | zero rate factor equals 1; multiple IRR roots not silently collapsed |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-472 — `tests/financial_math/contracts.rs`

- **Responsibility:** Execute financial_math positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** zero rate factor equals 1; multiple IRR roots not silently collapsed

**Inherited artifact contract:**

Acceptance case: cash flows -100,230,-132 have IRRs 10% and 20%; do not silently select one.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: cash flows -100,230,-132 have IRRs 10% and 20%; do not silently select one. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-472 | `tests/financial_math/contracts.rs` | 1 | 1 |  |  | zero rate factor equals 1; multiple IRR roots not silently collapsed |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-473 — `specifications/actuarial/LIFE-CONTINGENT-MODELS.md`

- **Responsibility:** Maintain normative design for LIFE-CONTINGENT-MODELS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Assumption evidence; Survival and multi-state projection; Expected benefits and annuities; Qualification and assurance
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; certain survival reduces to ordinary annuity; invalid probability rejects

**Inherited artifact contract:**

Acceptance case: survival 0.9 then 0.8 yields 0.72; competing decrements exceeding one rejected.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: survival 0.9 then 0.8 yields 0.72; competing decrements exceeding one rejected. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-473 | `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; certain survival reduces to ordinary annuity; invalid probability rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-474 — `test_vectors/actuarial/vectors.json`

- **Responsibility:** Portable independent oracle dataset for actuarial
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** certain survival reduces to ordinary annuity; invalid probability rejects

**Inherited artifact contract:**

Acceptance case: survival 0.9 then 0.8 yields 0.72; competing decrements exceeding one rejected.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: survival 0.9 then 0.8 yields 0.72; competing decrements exceeding one rejected. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-474 | `test_vectors/actuarial/vectors.json` | 1 | 1 |  |  | certain survival reduces to ordinary annuity; invalid probability rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-475 — `tests/actuarial/contracts.rs`

- **Responsibility:** Execute actuarial positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** certain survival reduces to ordinary annuity; invalid probability rejects

**Inherited artifact contract:**

Acceptance case: survival 0.9 then 0.8 yields 0.72; competing decrements exceeding one rejected.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: survival 0.9 then 0.8 yields 0.72; competing decrements exceeding one rejected. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-475 | `tests/actuarial/contracts.rs` | 1 | 1 |  |  | certain survival reduces to ordinary annuity; invalid probability rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-476 — `specifications/economic_events/OCCURRENCE-SEMANTICS.md`

- **Responsibility:** Maintain normative design for OCCURRENCE-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects

**Inherited artifact contract:**

Acceptance case: same occurrence ID with conflicting payload yields conflict; observation and effective times distinct.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: same occurrence ID with conflicting payload yields conflict; observation and effective times distinct. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-476 | `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-477 — `test_vectors/economic_events/vectors.json`

- **Responsibility:** Portable independent oracle dataset for economic_events
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects

**Inherited artifact contract:**

Acceptance case: same occurrence ID with conflicting payload yields conflict; observation and effective times distinct.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: same occurrence ID with conflicting payload yields conflict; observation and effective times distinct. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-477 | `test_vectors/economic_events/vectors.json` | 1 | 1 |  |  | equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-478 — `tests/economic_events/contracts.rs`

- **Responsibility:** Execute economic_events positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects

**Inherited artifact contract:**

Acceptance case: same occurrence ID with conflicting payload yields conflict; observation and effective times distinct.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: same occurrence ID with conflicting payload yields conflict; observation and effective times distinct. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-478 | `tests/economic_events/contracts.rs` | 1 | 1 |  |  | equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-479 — `specifications/contracts/TERM-SEMANTICS.md`

- **Responsibility:** Maintain normative design for TERM-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; unknown condition does not activate obligation; original revision retained

**Inherited artifact contract:**

Acceptance case: amendment cycle rejected; original revision remains addressable; unresolved contingency not zero.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: amendment cycle rejected; original revision remains addressable; unresolved contingency not zero. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-479 | `specifications/contracts/TERM-SEMANTICS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; unknown condition does not activate obligation; original revision retained |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-480 — `test_vectors/contracts/vectors.json`

- **Responsibility:** Portable independent oracle dataset for contracts
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** unknown condition does not activate obligation; original revision retained

**Inherited artifact contract:**

Acceptance case: amendment cycle rejected; original revision remains addressable; unresolved contingency not zero.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: amendment cycle rejected; original revision remains addressable; unresolved contingency not zero. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-480 | `test_vectors/contracts/vectors.json` | 1 | 1 |  |  | unknown condition does not activate obligation; original revision retained |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-481 — `tests/contracts/contracts.rs`

- **Responsibility:** Execute contracts positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** unknown condition does not activate obligation; original revision retained

**Inherited artifact contract:**

Acceptance case: amendment cycle rejected; original revision remains addressable; unresolved contingency not zero.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: amendment cycle rejected; original revision remains addressable; unresolved contingency not zero. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-481 | `tests/contracts/contracts.rs` | 1 | 1 |  |  | unknown condition does not activate obligation; original revision retained |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-482 — `specifications/statistics/STATISTICAL-MODELS.md`

- **Responsibility:** Maintain normative design for STATISTICAL-MODELS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Observation and probability contract; Estimation and uncertainty; Reproducible sampling; Qualification
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; population variance of 1 and 3 equals 1; empty sample rejects

**Inherited artifact contract:**

Acceptance case: weights 1/4 and 3/4 sum to one; negative weight rejected; normal tail at -10 must not silently become exact zero.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: weights 1/4 and 3/4 sum to one; negative weight rejected; normal tail at -10 must not silently become exact zero. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-482 | `specifications/statistics/STATISTICAL-MODELS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; population variance of 1 and 3 equals 1; empty sample rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-483 — `test_vectors/statistics/vectors.json`

- **Responsibility:** Portable independent oracle dataset for statistics
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** population variance of 1 and 3 equals 1; empty sample rejects

**Inherited artifact contract:**

Acceptance case: weights 1/4 and 3/4 sum to one; negative weight rejected; normal tail at -10 must not silently become exact zero.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: weights 1/4 and 3/4 sum to one; negative weight rejected; normal tail at -10 must not silently become exact zero. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-483 | `test_vectors/statistics/vectors.json` | 1 | 1 |  |  | population variance of 1 and 3 equals 1; empty sample rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-484 — `tests/statistics/contracts.rs`

- **Responsibility:** Execute statistics positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** population variance of 1 and 3 equals 1; empty sample rejects

**Inherited artifact contract:**

Acceptance case: weights 1/4 and 3/4 sum to one; negative weight rejected; normal tail at -10 must not silently become exact zero.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: weights 1/4 and 3/4 sum to one; negative weight rejected; normal tail at -10 must not silently become exact zero. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-484 | `tests/statistics/contracts.rs` | 1 | 1 |  |  | population variance of 1 and 3 equals 1; empty sample rejects |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-485 — `specifications/internationalisation/PRESENTATION.md`

- **Responsibility:** Maintain normative design for PRESENTATION.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged

**Inherited artifact contract:**

Acceptance case: 1234.50 formats as 1.234,50 under qualified German fixture; parse returns exact value; ambiguous separator rejected.

Artifact contract: Normatively define input domain, output, invariants, typed failures, edition and resource semantics; link corresponding source interfaces and verification artifacts.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Specify normative inputs, outputs, invariants, failure and edition rules for: 1234.50 formats as 1.234,50 under qualified German fixture; parse returns exact value; ambiguous separator rejected. Link each rule to a vector and Rust test or record a justified review-only obligation; resolve conflicts explicitly.

**Dependency routing:**

| FC-485 | `specifications/internationalisation/PRESENTATION.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-486 — `test_vectors/internationalisation/vectors.json`

- **Responsibility:** Portable independent oracle dataset for internationalisation
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged

**Inherited artifact contract:**

Acceptance case: 1234.50 formats as 1.234,50 under qualified German fixture; parse returns exact value; ambiguous separator rejected.

Artifact contract: Encode versioned fixture with input, expected result/error, units, precision and provenance; use exact strings for decimal values; validate manifest digest before execution.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Encode stable case IDs, exact decimal strings where applicable, input, expected typed outcome and independent oracle for: 1234.50 formats as 1.234,50 under qualified German fixture; parse returns exact value; ambiguous separator rejected. Include invalid and boundary variants; bind digest to FC-419; execute through Rust conformance harness.

**Dependency routing:**

| FC-486 | `test_vectors/internationalisation/vectors.json` | 1 | 1 |  |  | ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.

## FC-487 — `tests/internationalisation/contracts.rs`

- **Responsibility:** Execute internationalisation positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged
- **MC-25 — Single numerical owner:** Common root owns generic arithmetic and transcendental algorithms; specialists delegate. No competing decimal type.
- **MC-26 — Approximation evidence:** Every approximate result records method/version, input digest, precision, enclosure or justified error estimate, and convergence status. Estimates are not certified bounds.
- **MC-27 — Resource and failure:** Caller supplies resource budget; deterministic work accounting; exhausted budget returns incomplete outcome, never success or zero.
- **MC-28 — Monetary boundary:** Quantise only under explicit policy; preserve currency and residual; existing six-decimal journal interchange remains until approved amendment.
- **MC-29 — Model ownership:** Common owns reusable primitives; Calculations owns approved specialist measurement; domains own facts and decisions; Accounting recognition; ledger-core commitment.
- **MC-30 — Historical reproducibility:** Pin data, assumptions, calendar, method and precision versions; no implicit current time or network; historical evidence remains immutable.
- **MC-31 — Independent tests:** Use exact rational reference cases, independently derived bounds, metamorphic properties and adversarial cases; no float oracle for authoritative results.
- **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.
- **MC-33 — Observation versus approval:** Market Data records evidence; Banking approves posting rates; Currency converts. Reject market quote substituted for approval.
- **MC-34 — Historical knowledge:** Separate effective and knowledge times; pin editions. Replay must exclude later revisions.
- **MC-35 — Single mathematical engine:** Valuation delegates generic numerical, probability and discount algorithms; no duplicate production pricing model pending ownership approval.
- **MC-36 — Measurement versus recognition:** Valuation returns evidence, Accounting selects recognition and ledger-core validates committed effects. No direct journal writer.
- **MC-37 — Precision and uncertainty:** No floats; distinguish numerical enclosure from model uncertainty; explicit quantisation with refusal on unresolved rounding.
- **MC-38 — Offline evidence:** Pure selection and measurement consume supplied snapshots; Integrations and Reference Data own transport; missing evidence is typed failure.
- **MC-39 — Resource and determinism:** Explicit budgets and stable ordering; exhaustion cannot produce certified result; no hardcoded business capacity.
- **MC-40 — Qualification:** Independent vectors, historical replay and consumer migration required; no implied Cargo package approval or D4 claim.

**Inherited artifact contract:**

Acceptance case: 1234.50 formats as 1.234,50 under qualified German fixture; parse returns exact value; ambiguous separator rejected.

Artifact contract: Implement positive, negative and boundary assertions with independent expected values; report case IDs and failures; no ignored failure or silent fallback.

Admission: pending actual artifact implementation, execution or review as applicable; no dependency edge or readiness promotion.

**Implementation change:** Implement Rust regression for: 1234.50 formats as 1.234,50 under qualified German fixture; parse returns exact value; ambiguous separator rejected. Assert typed outcomes and unchanged state on rejection where applicable. Register nested test modules in an actual Cargo integration test target; verify discovery with cargo test -- --list. Record independent oracle and fixture edition; do not count ignored cases as passed.

**Dependency routing:**

| FC-487 | `tests/internationalisation/contracts.rs` | 1 | 1 |  |  | ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged |

**Completion evidence:** artifact digest, source commit, fixture and oracle provenance, exact command and result where executable, reviewer decision. Pending.
