**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI TESTS

### Comprehensive independent verification, financial integrity, system conformance, resilience and scalability design

| Property                     | Specification                                  |
| ---------------------------- | ---------------------------------------------- |
| Repository                   | Benwellonedge28/Vimbai                         |
| Target directory             | rust/tests/                                    |
| Master design document       | TESTS-DESIGN.md                                |
| Normative contract           | TESTS-CONTRACT.md                              |
| Architectural classification | Independent system verification infrastructure |
| Implementation language      | Safe Rust                                      |
| Development strategy         | Expand existing test infrastructure            |
| Target design readiness      | D4                                             |
| Verified repository commit   | 2094d4abfa8d7ea1b2efb986602b52fec6b6d301       |

### PART I — EXISTING REPOSITORY BASELINE

### 1\. Verified existing directory structure

I accessed the actual Vimbai repository through the Repository Manager and retrieved the complete recursive inventory of `rust/tests/`.

An important architectural distinction is that `rust/tests/` is currently a directory containing three separate Rust crates, not a single crate. This separation should be preserved and expanded.

The verified directory contains 24 entries: 15 files and nine subdirectories.

```text
rust/tests/
├── financial-integrity/
│   ├── Cargo.toml
│   ├── src/
│   │   └── lib.rs
│   └── tests/
│       ├── invariants.rs
│       ├── parity.rs
│       └── properties.rs
│
├── fixtures/
│   └── parity/
│       ├── README.md
│       ├── absorption-costing.json
│       └── treasury-analytics.json
│
├── scale/
│   ├── Cargo.toml
│   ├── src/
│   │   └── lib.rs
│   └── tests/
│       ├── concurrency.rs
│       └── magnitudes.rs
│
└── support/
    ├── Cargo.toml
    └── src/
        └── lib.rs
```

### 2\. Existing implementation size

| Existing file                           | Verified size |
| --------------------------------------- | ------------- |
| financial-integrity/tests/invariants.rs | 74,164 bytes  |
| financial-integrity/tests/properties.rs | 10,942 bytes  |
| financial-integrity/tests/parity.rs     | 4,729 bytes   |
| support/src/lib.rs                      | 7,494 bytes   |
| scale/src/lib.rs                        | 4,042 bytes   |
| scale/tests/concurrency.rs              | 4,884 bytes   |
| scale/tests/magnitudes.rs               | 4,454 bytes   |

Vimbai already possesses a substantial independent financial verification foundation.

The appropriate approach is not to replace these tests or create a competing financial implementation. It is to strengthen the existing suites, extend their coverage and introduce additional independent verification crates for system-wide guarantees.

### 3\. Verified crate identities

I read all three existing Cargo manifests.

| Directory            | Actual Cargo package       | Responsibility                                              |
| -------------------- | -------------------------- | ----------------------------------------------------------- |
| financial-integrity/ | vimbai_financial_integrity | Independent financial and ledger verification               |
| scale/               | vimbai_scale               | Monetary magnitude and concurrent operation verification    |
| support/             | vimbai_test_support        | Shared test infrastructure, currently PostgreSQL namespaces |

All three packages are private and inherit applicable workspace version, edition, licence and author information.

### 3.1 Financial integrity dependencies

The existing `vimbai_financial_integrity` package has no ordinary production dependencies. Its development dependencies include:

* `vimbai-ledger-core`

* `vimbai_common`

* `vimbai_service_accounting`

* `vimbai_store`

* `vimbai_service_treasury`

* `vimbai_service_costing`

* `vimbai_test_support`

* `serde_json`

* `tempfile`

This is an appropriate architectural foundation: the independent verification crate depends on the components it verifies, rather than those components depending on their verifier.

### 3.2 Scale dependencies

The existing `vimbai_scale` package depends on Common, Ledger Core, Database and `serde_json`.

Its library provides reusable test workload helpers.

### 3.3 Test support dependencies

The existing `vimbai_test_support` package depends on PostgreSQL's Rust client.

It provides temporary database namespaces for tests that require an actual PostgreSQL server.

### 4\. Existing financial integrity guarantees

The introductory source of `financial-integrity/tests/invariants.rs` explicitly identifies five independently verified Ledger Core guarantees:

| Guarantee                 | Existing verification objective                                  |
| ------------------------- | ---------------------------------------------------------------- |
| Double-entry integrity    | Unbalanced entries must be refused                               |
| Immutability              | Posted entries cannot be edited or deleted                       |
| Reversal integrity        | Reversals must correctly mirror original entries                 |
| Tamper evidence           | Altering posted lines breaks hash-chain verification             |
| Exact monetary comparison | Differences hidden by floating-point arithmetic must be detected |

The existing source deliberately uses public interfaces rather than reaching into Ledger Core internals.

This independence shall remain a binding architectural requirement.

### 5\. Existing scale verification

I read the complete existing scale library and both integration test files.

The current tests include:

| Scenario                      | Existing workload                 |
| ----------------------------- | --------------------------------- |
| Concurrent writers            | 16 writers × 25 records           |
| Higher contention             | 100 writers × 5 records           |
| Concurrent monetary totals    | 24 writers × 10 records           |
| Book isolation                | Concurrent writes into two Books  |
| Large concurrent amounts      | 32 writers using 30-digit amounts |
| Large monetary storage        | 40-digit monetary value           |
| Large monetary aggregation    | 20,000 values                     |
| Exact double-entry validation | 30-digit amounts                  |
| Allocation conservation       | 1,000 weighted parts              |

These are useful correctness tests.

However, the concurrency tests currently use `MemoryGraph`. They do not independently establish equivalent behaviour under real PostgreSQL contention, SQLite process concurrency, distributed execution or network interruption.

The source also explicitly distinguishes correctness under concurrency from throughput benchmarking.

That distinction shall be preserved.

### 6\. Existing parity verification

The repository already contains historical fixtures for:

```text
fixtures/parity/
├── absorption-costing.json
└── treasury-analytics.json
```

These fixtures record results captured from retired Python services.

The repository's existing fixture policy establishes that historical evidence must not be silently changed to match new Rust output.

This is particularly important for financial software.

If an expected financial result changes, the change must be supported by an explicit correction, compatibility decision or authoritative accounting requirement.

Historical parity is evidence of compatibility, not necessarily evidence that the original calculation was correct.

### 7\. Existing test support

I read the complete `support/src/lib.rs`.

The current implementation provides:

* `TestSchema::open()`

* `TestSchema::dsn()`

* `TestSchema::schema()`

* Temporary PostgreSQL namespaces.

* Automatic namespace cleanup through `Drop`.

* Namespace naming based on process identity and time.

* Eight bounded creation attempts.

* Exponential retry delays beginning at 120 milliseconds.

* Optional PostgreSQL execution through `VIMBAI_TEST_POSTGRES`.

* Tests for namespace uniqueness and concurrent namespace creation.

This existing infrastructure should be expanded rather than replaced.

### 8\. Verified weaknesses and improvement opportunities

| Existing implementation                                        | Required improvement                                              |
| -------------------------------------------------------------- | ----------------------------------------------------------------- |
| PostgreSQL tests return early when configuration is absent     | Record explicit skipped or blocked evidence                       |
| Namespace creation retries broadly across errors               | Classify transient and permanent failures                         |
| PostgreSQL connection failure may print the full DSN           | Redact credentials and sensitive connection details               |
| Namespace identifiers are interpolated into SQL                | Validate or safely quote identifiers                              |
| Namespace cleanup errors are ignored                           | Record cleanup failures and orphan resources                      |
| Base DSN recovered through string splitting                    | Preserve structured connection configuration                      |
| Namespace uniqueness relies on process and clock assumptions   | Establish collision-safe run identities                           |
| Scale concurrency helper is specific to MemoryGraph            | Support real backend and process-level workloads                  |
| Concurrent record count used as a primary assertion            | Verify every expected record identity and value                   |
| Some scale tests construct expected values through f64         | Use exact decimal or integer construction                         |
| Scale aggregation expectation uses production Money operations | Add genuinely independent reference evidence                      |
| big_amount() assumes valid digit counts and fitting offsets    | Validate generator parameters and prevent truncation collisions   |
| Property generator uses bounded u64 arithmetic                 | Expand arbitrary-precision input generation                       |
| Parity tests call domain functions directly                    | Add separate published-route compatibility tests                  |
| Fixed workloads                                                | Retain regression baselines while allowing configurable expansion |

These findings are grounded in the source ranges inspected. They do not establish that every existing financial test is defective.

### PART II — PURPOSE AND ARCHITECTURAL POSITION

### 9\. Purpose of `rust/tests/`

The `rust/tests/` directory shall become Vimbai's authoritative independent system verification infrastructure.

Its purpose is to establish whether Vimbai actually satisfies its architectural, financial, security, operational and interoperability guarantees across supported execution environments.

It shall verify Vimbai from the perspective of its consumers, rather than merely confirming that individual internal functions return expected values.

Vimbai must be verifiable across:

* Individuals and households.

* Sole traders and multinational companies.

* Communities and nonprofit organisations.

* Governments and international institutions.

* Offline mobile devices.

* Self-hosted installations.

* Distributed infrastructure.

* Federated organisations.

* Large concurrent financial workloads.

* Different currencies, jurisdictions and accounting frameworks.

The same fundamental financial and security guarantees must hold regardless of deployment size.

### 10\. Fundamental verification objectives

| Objective        | Required guarantee                                               |
| ---------------- | ---------------------------------------------------------------- |
| Correctness      | Operations produce financially and operationally correct results |
| Atomicity        | Operations cannot leave prohibited partial effects               |
| Consistency      | Authoritative invariants remain satisfied                        |
| Isolation        | Concurrent operations do not corrupt each other                  |
| Durability       | Committed effects survive applicable failures                    |
| Immutability     | Historical financial facts cannot be improperly rewritten        |
| Determinism      | Equivalent authoritative inputs produce equivalent results       |
| Idempotency      | Repeated requests do not duplicate effects                       |
| Traceability     | Financial and operational effects remain attributable            |
| Recoverability   | Interrupted operations can be safely reconciled                  |
| Security         | Unauthorised operations are refused                              |
| Privacy          | Sensitive information remains protected                          |
| Scalability      | Correctness survives increasing workload                         |
| Resilience       | Failures remain contained                                        |
| Interoperability | Supported systems exchange information correctly                 |
| Portability      | Supported deployment environments preserve semantics             |
| Sovereignty      | Independent installations retain their authority                 |
| Compatibility    | Supported historical contracts remain usable                     |

### 11\. Architectural position

XTASK · CI · Developers

Verification orchestration and readiness assessment

### rust/tests/

Independent verification, reference evidence, workloads and failure scenarios

Common and Calculations

Ledger Core and Ledger Services

Financial and operational domains

Application and Runtime

Platform and Adapters

Production applications

Production components are subjects of verification. They must not depend on independent verification suites at runtime.

### 12\. Responsibility boundaries

| Component               | Authoritative responsibility   | Independent tests responsibility               |
| ----------------------- | ------------------------------ | ---------------------------------------------- |
| Common                  | Shared primitives              | Verify externally observable guarantees        |
| Ledger Core             | Financial recording invariants | Challenge and verify those invariants          |
| Ledger Services         | Ledger queries and services    | Verify consistency with committed facts        |
| Accounting              | Accounting treatment           | Verify recognition and financial outcomes      |
| Calculations            | Authoritative formulas         | Compare against independent reference evidence |
| Security                | Security policy and decisions  | Verify enforcement and resistance to bypass    |
| Database                | Physical persistence           | Verify durability and backend conformance      |
| Runtime                 | Production execution           | Verify scheduling, concurrency and recovery    |
| Application             | Cross-component orchestration  | Verify complete operation lifecycles           |
| Documents               | Document lifecycle             | Verify integrity and financial integration     |
| Offline Sync            | Replication and reconciliation | Verify convergence and authority boundaries    |
| Events                  | Event infrastructure           | Verify delivery and duplicate handling         |
| XTASK                   | Engineering orchestration      | Consume test results                           |
| Production applications | User-facing execution          | Verify public interfaces end to end            |

### 13\. Tests versus XTASK

| Capability                       | rust/tests/          | rust/xtask/               |
| -------------------------------- | -------------------- | ------------------------- |
| Financial invariant scenarios    | Owns                 | Coordinates               |
| Independent reference evidence   | Owns                 | Verifies availability     |
| Test workload generation         | Owns                 | Selects workloads         |
| Failure injection                | Owns test mechanisms | Coordinates execution     |
| Repository architecture scanning | No                   | Owns                      |
| Documentation governance         | No                   | Owns                      |
| CI coverage verification         | Supplies evidence    | Owns                      |
| Test result generation           | Owns                 | Aggregates                |
| Readiness assessment             | Supplies evidence    | Coordinates assessment    |
| Release verification             | Supplies evidence    | Coordinates release gates |

XTASK and the independent tests must cooperate without duplicating one another.

### 14\. Tests versus crate-local tests

Vimbai shall maintain multiple verification levels.

| Level                              | Authoritative location                |
| ---------------------------------- | ------------------------------------- |
| Unit tests                         | Inside the component being tested     |
| Internal implementation tests      | Inside the owning crate               |
| Component integration tests        | Owning crate's tests/                 |
| Cross-component conformance        | rust/tests/                           |
| Independent financial verification | rust/tests/financial-integrity/       |
| System security verification       | Proposed independent security suite   |
| End-to-end verification            | Proposed independent end-to-end suite |
| System scalability                 | rust/tests/scale/                     |
| Repository governance              | rust/xtask/                           |

Independent tests shall not absorb every existing unit test.

### PART III — COMPREHENSIVE EXPANDED DIRECTORY STRUCTURE

### 15\. Proposed root architecture

```text
rust/tests/
├── AGENTS.md
├── README.md
├── CHANGELOG.md
├── TESTS-DESIGN.md
├── TESTS-CONTRACT.md
│
├── support/                     # Existing, expanded
├── financial-integrity/         # Existing, expanded
├── scale/                       # Existing, expanded
│
├── reference/                   # Independent test oracles
├── conformance/                 # Cross-component contracts
├── end-to-end/                  # Complete operation lifecycles
├── security/                    # Independent security verification
├── resilience/                  # Failure and recovery
├── concurrency/                 # Concurrent correctness
├── distributed/                 # Multi-node verification
├── offline/                     # Disconnected operation
├── federation/                  # Sovereign system interaction
├── interoperability/            # External and internal contracts
├── compatibility/               # Historical compatibility
├── migration/                   # Controlled migration
├── performance/                 # Measured performance
├── resources/                   # Resource-constrained operation
├── property/                    # Cross-system generated properties
├── fuzz/                        # Malformed and adversarial inputs
├── simulation/                  # Deterministic system simulation
├── acceptance/                  # System acceptance scenarios
│
├── fixtures/                    # Existing, expanded
├── scenarios/
├── workloads/
├── specifications/
├── contracts/
├── configuration/
├── docs/
└── runbooks/
```

The additional directories and packages are proposed, not existing repository components.

The existing three package identities shall be preserved. New suite packages should be introduced only when their independent responsibilities justify separate compilation and execution boundaries.

No empty crate shall be created merely to complete this directory tree.

### PART IV — SHARED TEST INFRASTRUCTURE

### 16\. Expanded `support/` crate

Preserve the existing package:

```toml
[package]
name = "vimbai_test_support"
publish = false
```

Proposed structure:

```text
support/
├── Cargo.toml
├── README.md
├── SUPPORT-DESIGN.md
├── SUPPORT-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   │
│   ├── foundation/
│   ├── configuration/
│   ├── environment/
│   ├── isolation/
│   ├── lifecycle/
│   ├── database/
│   ├── application/
│   ├── runtime/
│   ├── identity/
│   ├── tenancy/
│   ├── fixtures/
│   ├── generators/
│   ├── clocks/
│   ├── assertions/
│   ├── observations/
│   ├── fault_injection/
│   ├── network/
│   ├── processes/
│   ├── scheduling/
│   ├── resources/
│   ├── cleanup/
│   ├── evidence/
│   ├── reporting/
│   └── errors/
│
├── tests/
├── benches/
└── docs/
```

### 17\. Test foundation

```text
foundation/
├── mod.rs
├── test_identity.rs
├── run_identity.rs
├── scenario_identity.rs
├── workload_identity.rs
├── test_context.rs
├── capability.rs
├── prerequisite.rs
├── outcome.rs
├── observation.rs
└── evidence_reference.rs
```

Each test run must possess a unique identity.

Test identities shall distinguish individual test cases, concurrent executions, machines, processes, source revisions and configurations.

### 18\. Configuration

```text
configuration/
├── mod.rs
├── test_configuration.rs
├── configuration_loader.rs
├── environment_binding.rs
├── validation.rs
├── execution_profile.rs
├── backend_selection.rs
├── workload_selection.rs
├── resource_budget.rs
├── timeout_policy.rs
├── retry_policy.rs
└── effective_configuration.rs
```

The existing `VIMBAI_TEST_POSTGRES` environment variable shall remain compatible.

Additional configuration shall govern test execution, not production business behaviour.

### 19\. Environment

```text
environment/
├── mod.rs
├── environment_context.rs
├── capability_discovery.rs
├── prerequisite_discovery.rs
├── environment_validation.rs
├── temporary_directory.rs
├── environment_variables.rs
├── secret_reference.rs
├── credential_redaction.rs
├── environment_isolation.rs
└── environment_report.rs
```

A missing prerequisite shall produce a meaningful test outcome.

It shall not be silently interpreted as proof of correctness.

### 20\. Isolation

```text
isolation/
├── mod.rs
├── isolation_context.rs
├── namespace.rs
├── namespace_identity.rs
├── filesystem_isolation.rs
├── process_isolation.rs
├── network_isolation.rs
├── database_isolation.rs
├── tenant_isolation.rs
├── resource_isolation.rs
└── isolation_verification.rs
```

One test's data, process state, credentials or database contents must not determine another test's outcome.

### 21\. Database test infrastructure

Expand the existing PostgreSQL namespace implementation.

```text
database/
├── mod.rs
├── backend_capabilities.rs
├── database_fixture.rs
├── database_lifecycle.rs
│
├── memory/
│   ├── mod.rs
│   ├── fixture.rs
│   └── reset.rs
│
├── sqlite/
│   ├── mod.rs
│   ├── temporary_database.rs
│   ├── connection_fixture.rs
│   ├── persistent_fixture.rs
│   ├── restart_fixture.rs
│   └── cleanup.rs
│
├── postgresql/
│   ├── mod.rs
│   ├── test_schema.rs
│   ├── connection_configuration.rs
│   ├── namespace_creation.rs
│   ├── namespace_validation.rs
│   ├── namespace_cleanup.rs
│   ├── transient_error.rs
│   ├── connection_retry.rs
│   ├── concurrent_connections.rs
│   └── orphan_detection.rs
│
├── legacy/
│   ├── mod.rs
│   └── migration_fixture.rs
│
└── verification/
    ├── mod.rs
    ├── namespace_isolation.rs
    ├── backend_identity.rs
    └── cleanup_verification.rs
```

### 21.1 PostgreSQL safety requirements

The test harness must:

* Refuse unauthorised production database connections.

* Use dedicated test credentials with limited privileges.

* Create collision-safe namespaces.

* Validate SQL identifiers.

* Preserve connection configuration structurally.

* Redact credentials from all diagnostics.

* Retry only appropriately classified transient failures.

* Record failed cleanup.

* Prevent deletion outside the test's owned namespace.

* Support explicit cleanup following interrupted test runs.

Automatic cleanup through `Drop` may remain as a fallback, but important cleanup outcomes should also be observable through explicit finalisation.

### 22\. Application and Runtime fixtures

```text
application/
├── mod.rs
├── application_fixture.rs
├── api_server_fixture.rs
├── local_runtime_fixture.rs
├── sync_server_fixture.rs
├── worker_fixture.rs
├── request_builder.rs
├── response_capture.rs
└── application_lifecycle.rs

runtime/
├── mod.rs
├── runtime_fixture.rs
├── execution_context.rs
├── workload_fixture.rs
├── cancellation_fixture.rs
├── restart_fixture.rs
├── checkpoint_fixture.rs
└── runtime_observation.rs
```

These fixtures shall instantiate or communicate with authoritative production implementations.

They shall not implement alternative applications or runtimes.

### 23\. Identity and tenancy fixtures

```text
identity/
├── mod.rs
├── synthetic_identity.rs
├── identity_fixture.rs
├── credential_fixture.rs
├── role_fixture.rs
├── attribute_fixture.rs
├── delegation_fixture.rs
└── identity_observation.rs

tenancy/
├── mod.rs
├── organisation_fixture.rs
├── book_fixture.rs
├── membership_fixture.rs
├── authority_fixture.rs
├── multiple_organisations.rs
├── multiple_books.rs
└── tenancy_observation.rs
```

End-to-end tests must use real authentication and authorisation paths where those guarantees are being tested.

Synthetic privileged contexts may be used for lower-level tests only when their scope is explicitly identified.

### 24\. Test generators

```text
generators/
├── mod.rs
├── deterministic_seed.rs
├── generator_version.rs
├── reproducible_random.rs
│
├── monetary/
│   ├── mod.rs
│   ├── decimal_string.rs
│   ├── magnitude.rs
│   ├── precision.rs
│   ├── allocation_weights.rs
│   └── currency_amount.rs
│
├── financial/
│   ├── mod.rs
│   ├── journal_lines.rs
│   ├── balanced_entries.rs
│   ├── unbalanced_entries.rs
│   ├── transaction_sequence.rs
│   └── accounting_scenario.rs
│
├── operational/
│   ├── mod.rs
│   ├── document_sequence.rs
│   ├── inventory_movements.rs
│   ├── workflow_sequence.rs
│   └── event_sequence.rs
│
├── malformed/
│   ├── mod.rs
│   ├── invalid_decimal.rs
│   ├── invalid_identifier.rs
│   ├── invalid_encoding.rs
│   └── invalid_structure.rs
│
└── shrinking/
    ├── mod.rs
    ├── reduction.rs
    ├── minimal_counterexample.rs
    └── reproduction.rs
```

The existing seeded xorshift generator may be consolidated here if consumer reconciliation confirms that it is appropriate.

Random test generation must not be used for production cryptographic randomness.

### 25\. Clocks

```text
clocks/
├── mod.rs
├── fixed_clock.rs
├── controlled_clock.rs
├── monotonic_clock_fixture.rs
├── clock_skew.rs
├── clock_jump.rs
├── timezone_fixture.rs
├── calendar_fixture.rs
└── temporal_observation.rs
```

Tests must be able to reproduce:

* Period boundaries.

* Leap years.

* Timezone transitions.

* Clock rollback.

* Clock skew between devices.

* Credential expiration.

* Lease expiration.

* Scheduled operation execution.

* Historical financial reporting.

Clock manipulation must use supported test interfaces rather than changing production financial semantics.

### 26\. Assertions and observations

```text
assertions/
├── mod.rs
├── exact_value.rs
├── structural_equality.rs
├── monetary_assertion.rs
├── identity_assertion.rs
├── collection_assertion.rs
├── invariant_assertion.rs
├── no_side_effect.rs
├── eventual_condition.rs
└── diagnostic_context.rs

observations/
├── mod.rs
├── state_snapshot.rs
├── operation_observation.rs
├── financial_observation.rs
├── storage_observation.rs
├── event_observation.rs
├── security_observation.rs
├── state_difference.rs
└── observation_comparison.rs
```

Assertions shall compare expected and observed behaviour.

They must not silently normalise incorrect financial results into passing results.

### PART V — INDEPENDENT REFERENCE IMPLEMENTATIONS

### 27\. Proposed `reference/` crate

Suggested package identity: `vimbai_test_reference`.

```text
reference/
├── Cargo.toml
├── README.md
├── REFERENCE-DESIGN.md
├── REFERENCE-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── decimal/
│   ├── financial/
│   ├── ledger/
│   ├── accounting/
│   ├── valuation/
│   ├── actuarial/
│   ├── operational/
│   ├── temporal/
│   ├── state_models/
│   ├── canonical_vectors/
│   └── comparison/
│
├── tests/
└── docs/
```

### 28\. Why independent reference evidence is necessary

A test that calculates its expected result using the same implementation being tested may reproduce the same defect on both sides of the assertion.

For example, the existing scale suite delegates its aggregation helper to `Money::sum`, while some expected totals are calculated using other production `Money` operations.

That provides useful consistency verification, but it is not fully independent mathematical verification.

The reference subsystem shall provide limited, independently derived expectations.

### Reference versus production implementation

| Production                           | Test reference                                         |
| ------------------------------------ | ------------------------------------------------------ |
| Performs actual financial operations | Calculates or stores expected test results             |
| Handles production state             | Uses isolated test state                               |
| Optimised for supported workloads    | Prioritises simplicity and independent correctness     |
| Authoritative for execution          | Authoritative only for the applicable test expectation |
| Available to production applications | Prohibited from production dependency graphs           |

A small test-only mathematical oracle is not a second Ledger Core.

It becomes prohibited duplication if it develops into another production financial engine.

### 29\. Reference decimal verification

```text
decimal/
├── mod.rs
├── canonical_decimal.rs
├── integer_coefficient.rs
├── decimal_scale.rs
├── exact_addition.rs
├── exact_subtraction.rs
├── exact_comparison.rs
├── allocation_reference.rs
├── rounding_vectors.rs
└── magnitude_vectors.rs
```

Reference arithmetic should use independently reviewed algorithms, trusted external vectors or exact hand-derived expectations.

No production financial component shall consume these implementations.

### 30\. Financial reference evidence

```text
financial/
├── mod.rs
├── balance_vectors.rs
├── cash_flow_vectors.rs
├── interest_vectors.rs
├── discounting_vectors.rs
├── depreciation_vectors.rs
├── allocation_vectors.rs
├── exchange_rate_vectors.rs
└── reconciliation_vectors.rs
```

### 31\. Ledger reference models

```text
ledger/
├── mod.rs
├── journal_expectation.rs
├── account_balance_model.rs
├── posting_state_model.rs
├── reversal_expectation.rs
├── idempotency_expectation.rs
├── sequence_expectation.rs
└── integrity_vectors.rs
```

These models shall remain deliberately limited.

They shall not expose a production posting API, maintain production journals or implement alternative ledger storage.

### 32\. Accounting and actuarial reference evidence

```text
accounting/
├── mod.rs
├── recognition_vectors.rs
├── accrual_vectors.rs
├── prepayment_vectors.rs
├── impairment_vectors.rs
├── inventory_vectors.rs
├── consolidation_vectors.rs
├── statement_vectors.rs
└── standards_evidence.rs

actuarial/
├── mod.rs
├── mortality_vectors.rs
├── survival_vectors.rs
├── annuity_vectors.rs
├── pension_vectors.rs
├── insurance_liability_vectors.rs
├── discounting_vectors.rs
├── sensitivity_vectors.rs
└── assumption_provenance.rs
```

Every standards-based or actuarial fixture must identify applicable assumptions, valuation dates, methodology and authoritative references.

### PART VI — FINANCIAL INTEGRITY

### 33\. Expanded `financial-integrity/` crate

Preserve `vimbai_financial_integrity`.

```text
financial-integrity/
├── Cargo.toml
├── README.md
├── FINANCIAL-INTEGRITY-DESIGN.md
├── FINANCIAL-INTEGRITY-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── invariant_registry.rs
│   ├── financial_scenario.rs
│   ├── evidence_binding.rs
│   └── verification_context.rs
│
├── tests/
│   ├── invariants.rs
│   ├── parity.rs
│   ├── properties.rs
│   │
│   ├── monetary/
│   ├── ledger/
│   ├── accounting/
│   ├── reporting/
│   ├── reconciliation/
│   ├── domains/
│   ├── standards/
│   ├── actuarial/
│   ├── temporal/
│   └── regression/
│
└── docs/
```

The three existing test targets shall be preserved during incremental decomposition.

### 34\. Monetary integrity

```text
tests/monetary/
├── mod.rs
├── exact_arithmetic.rs
├── arbitrary_precision.rs
├── decimal_serialization.rs
├── wire_precision.rs
├── rounding.rs
├── allocation_conservation.rs
├── currency_precision.rs
├── negative_amounts.rs
├── zero_amounts.rs
├── exchange_conversion.rs
├── aggregation_order.rs
└── overflow_resistance.rs
```

Required verification shall include:

* Monetary values beyond floating-point precision.

* Values exceeding ordinary fixed-width integer capacity.

* Exact decimal serialization.

* Applicable six-decimal wire boundaries.

* Currency-specific presentation and rounding.

* Exact allocation conservation.

* Repeated conversion and aggregation.

* Rejection of values that cannot be represented under the applicable contract.

Storage precision, calculation precision, wire precision and display precision must be tested separately.

### 35\. Ledger integrity

```text
tests/ledger/
├── mod.rs
│
├── atomicity/
│   ├── mod.rs
│   ├── journal_commit.rs
│   ├── line_commit.rs
│   ├── account_creation.rs
│   ├── posting_identity.rs
│   └── partial_failure.rs
│
├── consistency/
│   ├── mod.rs
│   ├── double_entry.rs
│   ├── account_ownership.rs
│   ├── balance_consistency.rs
│   ├── currency_consistency.rs
│   └── journal_consistency.rs
│
├── isolation/
│   ├── mod.rs
│   ├── concurrent_posting.rs
│   ├── concurrent_reversal.rs
│   ├── period_close_race.rs
│   └── concurrent_reading.rs
│
├── durability/
│   ├── mod.rs
│   ├── committed_entry_survival.rs
│   ├── restart_survival.rs
│   ├── backup_restoration.rs
│   └── acknowledged_commit.rs
│
├── immutability/
│   ├── mod.rs
│   ├── edit_refusal.rs
│   ├── deletion_refusal.rs
│   ├── historical_preservation.rs
│   └── correction_history.rs
│
├── determinism/
│   ├── mod.rs
│   ├── canonical_entry.rs
│   ├── canonical_hash.rs
│   ├── deterministic_replay.rs
│   └── backend_equivalence.rs
│
├── idempotency/
│   ├── mod.rs
│   ├── duplicate_request.rs
│   ├── concurrent_duplicate.rs
│   ├── conflicting_payload.rs
│   └── uncertain_commit.rs
│
├── traceability/
│   ├── mod.rs
│   ├── source_reference.rs
│   ├── actor_reference.rs
│   ├── reversal_reference.rs
│   ├── document_reference.rs
│   └── hash_chain.rs
│
└── recoverability/
    ├── mod.rs
    ├── interrupted_posting.rs
    ├── uncertain_outcome.rs
    ├── reconciliation.rs
    └── verified_restoration.rs
```

### 36\. Fundamental ledger acceptance matrix

Atomicity

No prohibited partial financial commitment

Consistency

Every committed entry satisfies applicable invariants

Isolation

Concurrent operations preserve valid financial outcomes

Durability

Acknowledged commitments survive specified failures

Immutability

Posted facts remain preserved

Determinism

Equivalent canonical inputs produce equivalent results

Idempotency

One operation identity cannot create repeated effects

Traceability

Every financial effect remains attributable

Recoverability

Interrupted and uncertain operations can be reconciled

Each guarantee requires actual evidence at the applicable execution boundary.

Passing a Ledger Core unit test does not establish that the database, API, application and distributed deployment preserve that guarantee.

### 37\. Accounting integrity

```text
tests/accounting/
├── mod.rs
│
├── recognition/
│   ├── mod.rs
│   ├── asset_recognition.rs
│   ├── liability_recognition.rs
│   ├── revenue_recognition.rs
│   ├── expense_recognition.rs
│   └── equity_recognition.rs
│
├── measurement/
│   ├── mod.rs
│   ├── initial_measurement.rs
│   ├── subsequent_measurement.rs
│   ├── impairment.rs
│   ├── revaluation.rs
│   └── derecognition.rs
│
├── adjustments/
│   ├── mod.rs
│   ├── accruals.rs
│   ├── prepayments.rs
│   ├── depreciation.rs
│   ├── amortisation.rs
│   ├── provisions.rs
│   └── corrections.rs
│
├── periods/
│   ├── mod.rs
│   ├── open_period.rs
│   ├── closed_period.rs
│   ├── period_close.rs
│   ├── authorised_adjustment.rs
│   └── historical_reporting.rs
│
└── reconciliation/
    ├── mod.rs
    ├── general_ledger.rs
    ├── subsidiary_ledger.rs
    ├── control_accounts.rs
    └── financial_statement_consistency.rs
```

### 38\. Continuous financial reporting

```text
tests/reporting/
├── mod.rs
├── trial_balance.rs
├── financial_position.rs
├── income_statement.rs
├── comprehensive_income.rs
├── cash_flow.rs
├── changes_in_equity.rs
├── consolidated_statements.rs
├── comparative_reporting.rs
├── interim_reporting.rs
├── historical_as_of.rs
├── restated_reporting.rs
├── report_snapshot_consistency.rs
└── continuous_reporting.rs
```

The independent tests shall verify Vimbai's requirement that users can view applicable financial statements at any time without waiting for the end of a reporting period.

A committed transaction must become visible according to the applicable reporting consistency contract.

Provisional, pending and forecast amounts must not be misrepresented as committed financial facts.

### 39\. Financial domain verification

```text
tests/domains/
├── mod.rs
├── assets/
│   ├── acquisition.rs
│   ├── depreciation.rs
│   ├── impairment.rs
│   └── disposal.rs
├── liabilities/
│   ├── recognition.rs
│   ├── settlement.rs
│   └── measurement.rs
├── receivables/
│   ├── recognition.rs
│   ├── settlement.rs
│   └── impairment.rs
├── payables/
│   ├── recognition.rs
│   ├── settlement.rs
│   └── reconciliation.rs
├── invoicing/
├── payments/
├── banking/
├── treasury/
├── investment/
├── equity/
├── ownership/
├── payroll/
├── taxation/
├── budgeting/
├── costing/
├── inventory/
├── manufacturing/
├── insurance/
├── pensions/
├── risk/
├── partnerships/
├── npo/
├── environmental/
├── transport/
└── projects/
```

These suites shall verify cross-component financial outcomes. Detailed domain-specific algorithms remain tested within their owning crates.

Some listed domains are proposed Vimbai components whose current implementation status has not been established in this inspection.

### 40\. Accounting standards verification

```text
tests/standards/
├── mod.rs
├── ifrs/
│   ├── presentation.rs
│   ├── inventories.rs
│   ├── cash_flows.rs
│   ├── financial_instruments.rs
│   ├── revenue.rs
│   ├── leases.rs
│   ├── employee_benefits.rs
│   ├── insurance_contracts.rs
│   └── consolidation.rs
│
├── ipsas/
│   ├── presentation.rs
│   ├── public_sector_assets.rs
│   ├── revenue.rs
│   ├── transfers.rs
│   └── public_sector_reporting.rs
│
└── jurisdictions/
    ├── mod.rs
    ├── local_frameworks.rs
    ├── statutory_reporting.rs
    ├── tax_policy_binding.rs
    └── effective_date_selection.rs
```

Tests must identify the applicable standards version and jurisdiction.

Passing selected standards fixtures must not be represented as comprehensive legal or accounting compliance certification.

### PART VII — SYSTEM CONFORMANCE

### 41\. Proposed `conformance/` crate

```text
conformance/
├── Cargo.toml
├── CONFORMANCE-DESIGN.md
├── CONFORMANCE-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── conformance_suite.rs
│   ├── capability_matrix.rs
│   ├── contract_binding.rs
│   └── conformance_result.rs
│
└── tests/
    ├── common/
    ├── database/
    ├── wire/
    ├── ledger/
    ├── application/
    ├── runtime/
    ├── security/
    ├── events/
    ├── documents/
    └── offline_sync/
```

### 42\. Cross-backend conformance

```text
tests/database/
├── mod.rs
├── record_lifecycle.rs
├── relationship_integrity.rs
├── scope_isolation.rs
├── transaction_semantics.rs
├── monetary_round_trip.rs
├── journal_commitment.rs
├── idempotency.rs
├── pagination.rs
├── streaming.rs
├── snapshot_consistency.rs
├── migration_equivalence.rs
└── backend_comparison.rs
```

One authoritative storage contract

MemoryGraph

SQLite

PostgreSQL

Compare applicable observable guarantees

Financial correctness, isolation, persistence and recovery

Existing database adapter conformance tests should remain authoritative for adapter-specific semantics.

The independent suite shall verify that those semantics survive integration with Accounting, Ledger Core, Application and other consumers.

### PART VIII — END-TO-END VERIFICATION

### 43\. Proposed `end-to-end/` crate

```text
end-to-end/
├── Cargo.toml
├── END-TO-END-DESIGN.md
├── END-TO-END-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── scenario_runner.rs
│   ├── operation_sequence.rs
│   ├── observation_binding.rs
│   └── scenario_result.rs
│
└── tests/
    ├── financial/
    ├── commercial/
    ├── organisational/
    ├── documents/
    ├── workflows/
    ├── automation/
    ├── offline/
    ├── integration/
    └── reporting/
```

### 44\. Complete financial transaction verification

User request

API or local interface

Identity and security

Authentication and authorisation

Application

Operation orchestration

Financial domain

Recognition and treatment

Ledger Core

Authoritative financial invariants

Database

Durable commitment

Events and services

Applicable downstream processing

Reporting

Consistent financial visibility

Independent verifier

Compare expected and observed effects

Every applicable transaction scenario shall verify:

* The request is accepted or refused correctly.

* Security decisions are enforced.

* The correct Book and organisation are affected.

* Business state changes correctly.

* Financial recognition is correct.

* Ledger commitment occurs exactly as required.

* Related documents and events remain attributable.

* Financial reports reflect the committed outcome.

* Retries do not duplicate the transaction.

* Failures do not create prohibited partial effects.

### 45\. Financial lifecycle scenarios

```text
tests/financial/
├── mod.rs
├── income/
│   ├── income_recording.rs
│   ├── income_receipt.rs
│   └── income_correction.rs
├── expenses/
│   ├── expense_recording.rs
│   ├── expense_payment.rs
│   └── expense_reversal.rs
├── sales/
│   ├── quotation_to_invoice.rs
│   ├── invoice_to_receipt.rs
│   ├── credit_note.rs
│   └── sales_return.rs
├── procurement/
│   ├── requisition_to_order.rs
│   ├── order_to_receipt.rs
│   ├── receipt_to_invoice.rs
│   └── supplier_settlement.rs
├── assets/
├── liabilities/
├── payroll/
├── taxation/
├── inventory/
├── manufacturing/
├── investment/
├── treasury/
├── insurance/
├── pensions/
└── period_end/
```

### 46\. Illustrative end-to-end scenario

A company sells goods for $100 on credit. Their carrying cost is $60. The customer subsequently pays $100.

### Expected financial effects

Illustrative perpetual-inventory accounting, excluding tax.

| Account       | Debit | Credit |
| ------------- | ----- | ------ |
| Receivables   | $100  | —      |
| Revenue       | —     | $100   |
| Cost of sales | $60   | —      |
| Inventory     | —     | $60    |
| Cash          | $100  | —      |
| Receivables   | —     | $100   |
| Total         | $260  | $260   |

Revenue

### $100

Gross profit

### $40

Cash increase

### $100

Remaining receivable

### $0

The independent test shall establish these expected effects and compare them with actual production results.

It shall not implement sales recognition or inventory costing itself.

### PART IX — INDEPENDENT SECURITY VERIFICATION

### 47\. Proposed `security/` crate

```text
security/
├── Cargo.toml
├── SECURITY-VERIFICATION-DESIGN.md
├── SECURITY-VERIFICATION-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── security_scenario.rs
│   ├── adversarial_context.rs
│   ├── security_observation.rs
│   └── security_evidence.rs
│
└── tests/
    ├── authentication/
    ├── authorisation/
    ├── zero_trust/
    ├── tenancy/
    ├── book_isolation/
    ├── financial_security/
    ├── delegation/
    ├── approvals/
    ├── cryptographic/
    ├── data_protection/
    ├── privacy/
    ├── offline_security/
    ├── synchronisation_security/
    ├── resource_security/
    ├── incident_response/
    └── recovery/
```

### 48\. Authentication

```text
authentication/
├── mod.rs
├── valid_identity.rs
├── invalid_identity.rs
├── expired_credentials.rs
├── revoked_credentials.rs
├── credential_replay.rs
├── session_expiration.rs
├── multifactor_requirements.rs
└── service_identity.rs
```

### 49\. Authorisation and zero trust

```text
authorisation/
├── mod.rs
├── rbac_enforcement.rs
├── abac_enforcement.rs
├── combined_policy.rs
├── permission_revocation.rs
├── privilege_escalation.rs
├── conflicting_policies.rs
├── missing_evidence.rs
└── enforcement_bypass.rs

zero_trust/
├── mod.rs
├── untrusted_client_assertions.rs
├── authoritative_context.rs
├── permit.rs
├── deny.rs
├── approval_required.rs
├── step_up_required.rs
├── indeterminate.rs
├── not_applicable.rs
└── obligation_enforcement.rs
```

The verifier must exercise actual authoritative Security, Identity, RBAC and ABAC integrations.

The exact interfaces shall be reconciled with the applicable Security contract when its implementation is available in the repository.

### 50\. Organisation and Book isolation

```text
tenancy/
├── mod.rs
├── cross_organisation_read.rs
├── cross_organisation_write.rs
├── membership_revocation.rs
├── organisation_authority.rs
├── last_owner_protection.rs
└── tenant_failure_isolation.rs

book_isolation/
├── mod.rs
├── cross_book_read.rs
├── cross_book_write.rs
├── cross_book_reference.rs
├── cross_book_event.rs
├── cross_book_document.rs
├── cross_book_cache.rs
└── book_authority.rs
```

A user authorised to access one Book must not automatically gain access to another Book.

### 51\. Financial security

```text
financial_security/
├── mod.rs
├── unauthorised_posting.rs
├── unauthorised_reversal.rs
├── journal_mutation.rs
├── forged_financial_reference.rs
├── amount_tampering.rs
├── approval_bypass.rs
├── posting_replay.rs
├── conflicting_operation_identity.rs
└── financial_evidence_integrity.rs
```

Security verification must include both refusal and absence of prohibited financial side effects.

### 52\. Privacy and cryptographic verification

```text
privacy/
├── mod.rs
├── diagnostic_redaction.rs
├── sensitive_field_access.rs
├── export_authority.rs
├── data_minimisation.rs
├── retention_policy.rs
└── unauthorised_disclosure.rs

cryptographic/
├── mod.rs
├── known_answer_vectors.rs
├── signature_verification.rs
├── tampered_content.rs
├── key_rotation.rs
├── key_revocation.rs
├── encrypted_storage.rs
└── encrypted_export.rs
```

Cryptographic tests shall use recognised test vectors and supported verification interfaces.

The test suite shall not introduce production cryptographic algorithms.

### PART X — CONCURRENCY

### 53\. Proposed `concurrency/` crate

The existing `scale/tests/concurrency.rs` establishes a useful baseline.

The expanded architecture should distinguish concurrent correctness from workload magnitude.

```text
concurrency/
├── Cargo.toml
├── CONCURRENCY-DESIGN.md
├── CONCURRENCY-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── operation_history.rs
│   ├── concurrent_scenario.rs
│   ├── schedule_binding.rs
│   ├── history_checker.rs
│   └── concurrency_evidence.rs
│
└── tests/
    ├── ledger/
    ├── database/
    ├── application/
    ├── runtime/
    ├── financial_domains/
    ├── security/
    ├── events/
    ├── isolation/
    └── distributed_binding/
```

### 54\. Ledger concurrency

```text
tests/ledger/
├── mod.rs
├── simultaneous_postings.rs
├── simultaneous_reversals.rs
├── duplicate_posting_race.rs
├── posting_and_period_close.rs
├── posting_and_account_creation.rs
├── posting_and_permission_revocation.rs
├── posting_and_reporting.rs
├── predecessor_contention.rs
└── conflicting_transaction.rs
```

### Concurrent duplicate example

### 55\. Concurrent history verification

Tests must capture more than the final record count.

Required observations include:

* Operation invocation and completion.

* Operation identity.

* Applicable authority.

* Expected and actual effects.

* Commit identity.

* Read observations.

* Conflicting operations.

* Rejected operations.

* Recovery outcomes.

Where the production contract promises serializable or linearizable behaviour, the observed history must be checked against that specific guarantee.

Not every distributed or offline operation is required to be globally linearizable.

### PART XI — RESILIENCE AND RECOVERY

### 56\. Proposed `resilience/` crate

```text
resilience/
├── Cargo.toml
├── RESILIENCE-DESIGN.md
├── RESILIENCE-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── failure_scenario.rs
│   ├── failure_plan.rs
│   ├── recovery_observation.rs
│   └── resilience_evidence.rs
│
└── tests/
    ├── process/
    ├── database/
    ├── transactions/
    ├── storage/
    ├── network/
    ├── events/
    ├── runtime/
    ├── organisations/
    ├── backup/
    ├── restoration/
    └── disaster_recovery/
```

### 57\. Failure injection infrastructure

Shared mechanisms shall reside in `support/`.

```text
support/src/fault_injection/
├── mod.rs
├── fault_descriptor.rs
├── fault_plan.rs
├── fault_trigger.rs
├── fault_scope.rs
├── fault_observation.rs
│
├── storage/
│   ├── mod.rs
│   ├── write_failure.rs
│   ├── read_failure.rs
│   ├── storage_exhaustion.rs
│   └── interrupted_commit.rs
│
├── process/
│   ├── mod.rs
│   ├── interruption.rs
│   ├── termination.rs
│   └── restart.rs
│
├── network/
│   ├── mod.rs
│   ├── disconnection.rs
│   ├── latency.rs
│   ├── message_loss.rs
│   ├── duplication.rs
│   └── reordering.rs
│
└── verification/
    ├── mod.rs
    ├── fault_activation.rs
    └── fault_cleanup.rs
```

Fault injection must be confined to authorised test environments.

Production builds must not expose unrestricted test fault-injection capabilities.

### 58\. Transaction interruption scenarios

| Interruption point                    | Expected verification                     |
| ------------------------------------- | ----------------------------------------- |
| Before validation                     | No financial effect                       |
| During validation                     | No prohibited partial state               |
| Before transaction commit             | Safe rollback or recovery                 |
| During journal persistence            | Atomicity preserved                       |
| After commit, before response         | Original outcome recoverable              |
| After response, before event delivery | Applicable durable event intent preserved |
| During downstream processing          | No duplicate financial posting            |
| During recovery                       | Repeated recovery remains safe            |

### 59\. Organisation failure isolation

```text
tests/organisations/
├── mod.rs
├── tenant_storage_failure.rs
├── tenant_workload_failure.rs
├── tenant_resource_exhaustion.rs
├── tenant_event_failure.rs
├── tenant_integration_failure.rs
├── tenant_recovery.rs
└── unaffected_organisation.rs
```

Vimbai must verify its objective that failure within one organisation does not unnecessarily bring down unrelated organisations.

The suite must also distinguish tenant-local failures from genuinely shared infrastructure failures.

### 60\. Backup and restoration

```text
tests/backup/
├── mod.rs
├── consistent_backup.rs
├── incremental_backup.rs
├── encrypted_backup.rs
├── interrupted_backup.rs
└── backup_integrity.rs

tests/restoration/
├── mod.rs
├── complete_restoration.rs
├── point_in_time_restoration.rs
├── ledger_integrity_after_restore.rs
├── financial_reconciliation.rs
├── duplicate_prevention.rs
├── incompatible_backup.rs
└── restored_authority.rs
```

Restoring a backup must not silently repost historical transactions.

### PART XII — SCALABILITY

### 61\. Expanded existing `scale/` crate

Preserve `vimbai_scale`.

```text
scale/
├── Cargo.toml
├── README.md
├── SCALE-DESIGN.md
├── SCALE-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── workload/
│   ├── magnitude/
│   ├── population/
│   ├── financial/
│   ├── storage/
│   ├── streaming/
│   ├── aggregation/
│   ├── concurrency_binding/
│   └── evidence/
│
└── tests/
    ├── concurrency.rs
    ├── magnitudes.rs
    ├── monetary/
    ├── transactions/
    ├── organisations/
    ├── books/
    ├── documents/
    ├── reporting/
    ├── events/
    ├── offline/
    └── long_running/
```

### 62\. Magnitude verification

```text
tests/monetary/
├── mod.rs
├── increasing_integer_digits.rs
├── increasing_decimal_precision.rs
├── large_aggregations.rs
├── allocation_magnitude.rs
├── mixed_magnitude.rs
├── cancellation_precision.rs
└── magnitude_round_trip.rs
```

The existing 30-digit and 40-digit tests shall remain regression baselines.

Additional workloads shall increase magnitude according to configurable resources and supported financial contracts.

### 63\. Transaction volume

```text
tests/transactions/
├── mod.rs
├── increasing_journal_volume.rs
├── increasing_lines_per_entry.rs
├── increasing_account_population.rs
├── increasing_reference_population.rs
├── historical_query_volume.rs
├── pagination_completeness.rs
├── streaming_completeness.rs
└── reconciliation_volume.rs
```

### 64\. Configurable workload model

### Scale workload planner

Illustrative test workload sizing, not measured Vimbai capacity.

Number of Books

Transactions per Book

Average journal lines

Concurrent writers

Total transactions

### 1,000,000

Total journal lines

### 4,000,000

Selected writer concurrency: 16. Actual execution must respect available CPU, memory, storage and backend capacity.Copy workload configuration

### 65\. Scale verification principles

The suite shall not establish arbitrary business ceilings.

However, each execution must have explicit resource budgets and termination conditions.

A test that successfully processes one million transactions establishes evidence for that particular workload and environment. It does not establish unlimited capacity.

### PART XIII — PERFORMANCE AND RESOURCE VERIFICATION

### 66\. Proposed `performance/` crate

```text
performance/
├── Cargo.toml
├── PERFORMANCE-DESIGN.md
├── PERFORMANCE-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── measurement.rs
│   ├── environment_capture.rs
│   ├── workload_binding.rs
│   ├── latency_distribution.rs
│   ├── throughput.rs
│   └── performance_evidence.rs
│
└── benches/
    ├── monetary_arithmetic.rs
    ├── journal_validation.rs
    ├── journal_posting.rs
    ├── financial_reporting.rs
    ├── database_reads.rs
    ├── database_writes.rs
    ├── concurrent_transactions.rs
    ├── document_processing.rs
    ├── synchronisation.rs
    ├── event_processing.rs
    └── recovery.rs
```

### 67\. Performance metrics

| Metric       | Measurement                                  |
| ------------ | -------------------------------------------- |
| Throughput   | Completed operations per unit of time        |
| Latency      | Operation completion duration                |
| Tail latency | P95, P99 and applicable higher percentiles   |
| CPU          | Processor consumption                        |
| Memory       | Working set and peak allocation              |
| Storage      | Persistent and temporary storage consumption |
| Network      | Data transferred                             |
| Contention   | Locking and waiting behaviour                |
| Recovery     | Time to restore applicable service           |
| Backlog      | Pending work under sustained load            |

Performance tests shall preserve financial correctness assertions.

Higher throughput achieved by weakening durability or financial validation must not be represented as an equivalent performance improvement.

### 68\. Proposed `resources/` crate

```text
resources/
├── Cargo.toml
├── RESOURCES-DESIGN.md
├── RESOURCES-CONTRACT.md
│
└── tests/
    ├── cpu/
    │   ├── limited_parallelism.rs
    │   └── sustained_contention.rs
    ├── memory/
    │   ├── bounded_processing.rs
    │   ├── streaming.rs
    │   └── memory_pressure.rs
    ├── storage/
    │   ├── limited_capacity.rs
    │   └── exhausted_capacity.rs
    ├── network/
    │   ├── low_bandwidth.rs
    │   └── intermittent_connectivity.rs
    └── constrained_devices/
        ├── interrupted_execution.rs
        ├── low_resource_operation.rs
        └── resumable_workload.rs
```

This suite shall support Vimbai's objective of operating on resource-constrained devices as well as large infrastructure.

### PART XIV — OFFLINE VERIFICATION

### 69\. Proposed `offline/` crate

```text
offline/
├── Cargo.toml
├── OFFLINE-VERIFICATION-DESIGN.md
├── OFFLINE-VERIFICATION-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── device_fixture.rs
│   ├── offline_scenario.rs
│   ├── connectivity_schedule.rs
│   └── convergence_observation.rs
│
└── tests/
    ├── local_execution/
    ├── local_authority/
    ├── financial_commitment/
    ├── synchronisation/
    ├── conflicts/
    ├── recovery/
    ├── security/
    └── portability/
```

### 70\. Local execution

```text
tests/local_execution/
├── mod.rs
├── offline_book_creation.rs
├── offline_transaction.rs
├── offline_document.rs
├── offline_reporting.rs
├── offline_search.rs
├── offline_restart.rs
└── prolonged_disconnection.rs
```

### 71\. Offline authority

```text
tests/local_authority/
├── mod.rs
├── locally_authoritative_operation.rs
├── delegated_operation.rs
├── provisional_operation.rs
├── online_required_operation.rs
├── expired_delegation.rs
├── revoked_authority.rs
└── exhausted_delegated_capacity.rs
```

Offline-first must not be interpreted as unrestricted offline authority over globally shared resources.

The test suite must verify that operations are classified correctly according to the authoritative offline contract.

### 72\. Synchronisation

```text
tests/synchronisation/
├── mod.rs
├── initial_synchronisation.rs
├── incremental_synchronisation.rs
├── duplicate_message.rs
├── out_of_order_message.rs
├── missing_message.rs
├── interrupted_synchronisation.rs
├── resumed_synchronisation.rs
├── divergent_history.rs
├── financial_reconciliation.rs
└── convergence.rs
```

Tests must establish that valid financial effects converge without silently discarding conflicting historical facts.

### PART XV — DISTRIBUTED AND FEDERATED VERIFICATION

### 73\. Proposed `distributed/` crate

```text
distributed/
├── Cargo.toml
├── DISTRIBUTED-DESIGN.md
├── DISTRIBUTED-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── cluster_fixture.rs
│   ├── node_fixture.rs
│   ├── topology.rs
│   ├── distributed_scenario.rs
│   └── distributed_evidence.rs
│
└── tests/
    ├── membership/
    ├── authority/
    ├── coordination/
    ├── partitioning/
    ├── replication/
    ├── failover/
    ├── network_partitions/
    ├── distributed_transactions/
    └── recovery/
```

### 74\. Distributed authority verification

```text
tests/authority/
├── mod.rs
├── ownership_transfer.rs
├── authority_epoch.rs
├── stale_authority.rs
├── fencing.rs
├── lease_expiration.rs
├── conflicting_authority.rs
└── authority_recovery.rs
```

The suite shall verify the coordination guarantees actually promised by Vimbai's Runtime and storage architecture.

It shall not introduce its own production consensus protocol.

### 75\. Network partition verification

```text
tests/network_partitions/
├── mod.rs
├── isolated_node.rs
├── asymmetric_partition.rs
├── delayed_messages.rs
├── stale_reads.rs
├── competing_writers.rs
├── partition_recovery.rs
└── financial_reconciliation.rs
```

A network partition must not permit contradictory authoritative financial commitments where the applicable contract prohibits them.

### 76\. Proposed `federation/` crate

```text
federation/
├── Cargo.toml
├── FEDERATION-DESIGN.md
├── FEDERATION-CONTRACT.md
│
└── tests/
    ├── sovereign_installations/
    │   ├── independent_authority.rs
    │   ├── independent_configuration.rs
    │   └── independent_failure.rs
    ├── identity_exchange/
    ├── document_exchange/
    ├── financial_exchange/
    ├── contract_exchange/
    ├── cross_installation_security/
    ├── reconciliation/
    └── portability/
```

Federation tests must verify that independent Vimbai installations retain their own authority.

A failure or administrative decision in one installation must not automatically compromise another.

### PART XVI — INTEROPERABILITY AND COMPATIBILITY

### 77\. Proposed `interoperability/` crate

```text
interoperability/
├── Cargo.toml
├── INTEROPERABILITY-DESIGN.md
├── INTEROPERABILITY-CONTRACT.md
│
└── tests/
    ├── wire/
    │   ├── canonical_serialization.rs
    │   ├── decimal_round_trip.rs
    │   ├── identifier_round_trip.rs
    │   ├── version_negotiation.rs
    │   └── unknown_fields.rs
    ├── api/
    │   ├── published_addresses.rs
    │   ├── request_contracts.rs
    │   ├── response_contracts.rs
    │   └── error_contracts.rs
    ├── events/
    ├── documents/
    ├── external_systems/
    ├── import/
    ├── export/
    └── portability/
```

### 78\. Proposed `compatibility/` crate

```text
compatibility/
├── Cargo.toml
├── COMPATIBILITY-DESIGN.md
├── COMPATIBILITY-CONTRACT.md
│
└── tests/
    ├── historical_api/
    ├── historical_financial_results/
    ├── historical_documents/
    ├── historical_storage/
    ├── historical_events/
    ├── versioned_clients/
    ├── mixed_version_nodes/
    └── deprecation/
```

The existing financial parity tests shall remain in their current crate until a documented migration establishes whether shared compatibility infrastructure is justified.

### 79\. Historical fixture protection

The existing rule shall remain binding:

> A fixture is evidence, so this test never writes one.

Any approved correction must preserve the original fixture or its traceable historical revision, the reason for change and the applicable compatibility decision.

### PART XVII — MIGRATION VERIFICATION

### 80\. Proposed `migration/` crate

```text
migration/
├── Cargo.toml
├── MIGRATION-VERIFICATION-DESIGN.md
├── MIGRATION-VERIFICATION-CONTRACT.md
│
└── tests/
    ├── database/
    │   ├── fresh_install.rs
    │   ├── sequential_upgrade.rs
    │   ├── interrupted_upgrade.rs
    │   ├── repeated_upgrade.rs
    │   └── schema_equivalence.rs
    ├── legacy_services/
    ├── historical_financial_data/
    ├── external_accounting_systems/
    ├── paper_records/
    ├── documents/
    ├── organisation_migration/
    ├── book_migration/
    ├── reconciliation/
    └── rollback/
```

### 81\. Migration acceptance

The migration suite must verify:

* Historical monetary values remain exact.

* Opening balances reconcile.

* Account mappings preserve applicable meaning.

* Historical transactions are not posted twice.

* Document relationships remain traceable.

* Migration interruption is recoverable.

* Repeated migration does not duplicate effects.

* Unresolved discrepancies remain visible.

For OCR-assisted migration, extracted information must not become authoritative financial facts without the applicable validation and approval process.

### PART XVIII — PROPERTY, FUZZ AND SIMULATION VERIFICATION

### 82\. Proposed `property/` crate

```text
property/
├── Cargo.toml
├── PROPERTY-DESIGN.md
├── PROPERTY-CONTRACT.md
│
└── tests/
    ├── monetary/
    ├── ledger/
    ├── accounting/
    ├── allocation/
    ├── serialization/
    ├── state_transitions/
    ├── operation_sequences/
    ├── concurrency/
    ├── synchronisation/
    └── recovery/
```

Existing financial property tests should remain in `financial-integrity/`.

The proposed property crate should concentrate on generated properties that span multiple components.

### 83\. Important financial properties

| Property        | Required result                                        |
| --------------- | ------------------------------------------------------ |
| Double-entry    | Total debit equals total credit                        |
| Allocation      | Allocated parts reconcile to the original              |
| Reversal        | Applicable original and reversal effects net correctly |
| Idempotency     | Repeated operation does not repeat financial effect    |
| Serialization   | Supported round trip preserves exact meaning           |
| Reconciliation  | Unresolved differences remain explicit                 |
| Scope isolation | Unrelated Books cannot affect each other's balances    |
| Reporting       | Statements reconcile to applicable committed facts     |

### 84\. Proposed `fuzz/` crate

```text
fuzz/
├── Cargo.toml
├── FUZZ-DESIGN.md
├── FUZZ-CONTRACT.md
│
├── targets/
│   ├── monetary_input.rs
│   ├── journal_input.rs
│   ├── wire_payload.rs
│   ├── document_input.rs
│   ├── event_payload.rs
│   ├── synchronisation_message.rs
│   ├── import_file.rs
│   ├── configuration_input.rs
│   └── archive_input.rs
│
├── corpus/
├── regressions/
└── docs/
```

Fuzzing shall verify resistance to malformed input, panics, uncontrolled resource consumption and invalid state transitions.

The choice of fuzzing toolchain must be reconciled with the existing offline-build and safe Rust requirements.

### 85\. Proposed `simulation/` crate

```text
simulation/
├── Cargo.toml
├── SIMULATION-DESIGN.md
├── SIMULATION-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── simulation_context.rs
│   ├── deterministic_scheduler.rs
│   ├── virtual_clock.rs
│   ├── simulated_network.rs
│   ├── operation_history.rs
│   ├── failure_schedule.rs
│   └── replay.rs
│
└── tests/
    ├── concurrent_operations/
    ├── distributed_operations/
    ├── offline_operations/
    ├── event_delivery/
    ├── financial_recovery/
    └── long_running_sequences/
```

Simulation shall make difficult execution schedules reproducible.

A simulated failure scenario is complementary to, not a replacement for, verification against real databases, operating systems and deployment environments.

### PART XIX — DOCUMENTS AND BUSINESS OPERATIONS

### 86\. Document lifecycle verification

Within the independent end-to-end suite:

```text
tests/documents/
├── mod.rs
├── creation.rs
├── ingestion.rs
├── classification.rs
├── extraction.rs
├── validation.rs
├── approval.rs
├── signature.rs
├── financial_effect.rs
├── issuance.rs
├── delivery.rs
├── revision.rs
├── supersession.rs
├── retention.rs
├── legal_hold.rs
├── export.rs
└── integrity.rs
```

### 87\. Document families

The verification architecture shall accommodate the document families discussed throughout Vimbai's design.

| Family        | Representative verification                        |
| ------------- | -------------------------------------------------- |
| Sales         | Quotations, invoices, receipts, credit notes       |
| Procurement   | Purchase orders, supplier invoices, goods receipts |
| Accounting    | Journals, vouchers, reconciliations                |
| Reporting     | Financial statements and management reports        |
| Inventory     | Movements, counts, transfers and valuation records |
| Manufacturing | Production orders and material consumption         |
| Employment    | Contracts, attendance and personnel records        |
| Payroll       | Payslips, deductions and payroll registers         |
| Legal         | Agreements, leases and amendments                  |
| Governance    | Resolutions, memberships and delegations           |
| Taxation      | Returns, assessments and tax invoices              |
| Treasury      | Statements, financing and settlement evidence      |
| Assets        | Acquisition, valuation and disposal records        |
| Budgeting     | Budgets, allocations and variance reports          |
| Transport     | Tickets, manifests and trip records                |
| Logistics     | Waybills, consignment notes and delivery evidence  |
| Insurance     | Policies, claims and reserve evidence              |
| Audit         | Findings, working papers and corrective actions    |
| Projects      | Contracts, milestones and project expenditure      |
| Government    | Appropriations and public expenditure              |
| Community     | Contributions, grants and restricted funds         |
| Personal      | Bills, receipts and personal financial records     |

The suite shall verify common document lifecycle guarantees through reusable scenarios rather than implementing separate document engines for every family.

### 88\. OCR+ and multimodal verification

```text
tests/documents/multimodal/
├── mod.rs
├── image_ingestion.rs
├── scanned_document.rs
├── handwritten_record.rs
├── structured_extraction.rs
├── uncertain_extraction.rs
├── conflicting_extraction.rs
├── streaming_ingestion.rs
├── human_correction.rs
├── duplicate_detection.rs
└── financial_commitment_boundary.rs
```

The independent suite must distinguish extraction accuracy from financial correctness.

A correctly extracted amount is not automatically a correctly recognised financial transaction.

### PART XX — ACCEPTANCE SCENARIOS

### 89\. Proposed `acceptance/` crate

```text
acceptance/
├── Cargo.toml
├── ACCEPTANCE-DESIGN.md
├── ACCEPTANCE-CONTRACT.md
│
└── tests/
    ├── personal/
    ├── household/
    ├── sole_trader/
    ├── community/
    ├── company/
    ├── nonprofit/
    ├── public_sector/
    ├── financial_institution/
    ├── international_organisation/
    ├── self_hosted/
    └── federated/
```

These directories represent verification scenarios, not hardcoded production industry profiles.

The same configurable Vimbai implementation shall be exercised using different legitimate Book data and operating requirements.

### 90\. Universal acceptance

Every applicable scenario should verify:

| Area                  | Acceptance requirement                    |
| --------------------- | ----------------------------------------- |
| Configuration         | Book-owned settings govern behaviour      |
| Financial correctness | Accounting and ledger invariants hold     |
| Security              | Authority is correctly enforced           |
| Reporting             | Applicable statements remain available    |
| Offline               | Supported disconnected operations work    |
| Recovery              | Interruptions remain recoverable          |
| Privacy               | Data remains appropriately isolated       |
| Portability           | Supported data exchange preserves meaning |

### PART XXI — FIXTURES, SCENARIOS AND WORKLOADS

### 91\. Expanded fixtures directory

```text
fixtures/
├── README.md
│
├── parity/
│   ├── README.md
│   ├── absorption-costing.json
│   └── treasury-analytics.json
│
├── monetary/
│   ├── exact-decimals/
│   ├── magnitude/
│   ├── rounding/
│   └── allocation/
│
├── ledger/
│   ├── balanced/
│   ├── unbalanced/
│   ├── reversals/
│   ├── hash-vectors/
│   └── historical/
│
├── accounting/
│   ├── recognition/
│   ├── measurement/
│   ├── adjustments/
│   └── statements/
│
├── standards/
│   ├── ifrs/
│   ├── ipsas/
│   └── national/
│
├── actuarial/
├── security/
├── organisations/
├── books/
├── documents/
├── database/
├── migration/
├── interoperability/
├── offline/
├── distributed/
├── federation/
├── malformed/
└── regression/
```

### 92\. Fixture metadata

Each substantive fixture should carry:

```text
Fixture
├── Fixture identity
├── Schema version
├── Applicable requirement
├── Source provenance
├── Input data
├── Expected result
├── Accounting assumptions
├── Applicable effective date
├── Precision requirements
├── Applicable capabilities
├── Historical revision
└── Approval or correction reference
```

Fixtures must not contain real customer credentials or unnecessary personal financial information.

### 93\. Scenario specifications

```text
scenarios/
├── financial/
├── commercial/
├── operational/
├── security/
├── resilience/
├── concurrency/
├── offline/
├── distributed/
├── federation/
├── migration/
└── acceptance/
```

Machine-readable scenarios should identify initial state, operations, expected effects, fault schedules, applicable contracts and verification requirements.

### 94\. Workload specifications

```text
workloads/
├── README.md
├── smoke/
├── regression/
├── financial_integrity/
├── concurrency/
├── scale/
├── stress/
├── endurance/
├── recovery/
├── distributed/
└── constrained/
```

Workload specifications shall be configurable and reproducible.

### PART XXII — TEST EVIDENCE AND REPORTING

### 95\. Evidence infrastructure

```text
support/src/evidence/
├── mod.rs
├── evidence_identity.rs
├── source_revision.rs
├── test_identity.rs
├── scenario_identity.rs
├── environment_capture.rs
├── configuration_capture.rs
├── seed_capture.rs
├── observed_result.rs
├── expected_result.rs
├── counterexample.rs
├── evidence_manifest.rs
└── evidence_export.rs
```

Every important verification result must identify:

* Source revision.

* Applicable test and requirement.

* Backend and toolchain.

* Execution configuration.

* Fixture revision.

* Random seed, where applicable.

* Observed and expected behaviour.

* Execution outcome.

* Relevant limitations.

### 96\. Test outcomes

| Outcome                | Meaning                                                |
| ---------------------- | ------------------------------------------------------ |
| Passed                 | Applicable assertion executed successfully             |
| Failed                 | Observed behaviour violates expectation                |
| Skipped                | Test deliberately not executed                         |
| Blocked                | Required prerequisite unavailable                      |
| Indeterminate          | Evidence insufficient to establish result              |
| Not applicable         | Requirement does not apply                             |
| Infrastructure failure | Test environment failed independently of the assertion |

A test that returns early because PostgreSQL is unavailable must not provide evidence of PostgreSQL correctness.

### 97\. Reporting

```text
support/src/reporting/
├── mod.rs
├── test_result.rs
├── suite_result.rs
├── coverage_result.rs
├── failure_report.rs
├── reproduction_report.rs
├── environment_report.rs
├── cleanup_report.rs
├── json_report.rs
└── junit_binding.rs
```

XTASK shall aggregate these results into repository-wide verification and readiness assessments.

### PART XXIII — EXECUTION PROFILES

### 98\. Configurable test profiles

| Profile     | Intended use                               |
| ----------- | ------------------------------------------ |
| Smoke       | Fast verification of essential interfaces  |
| Local       | Routine developer verification             |
| Offline     | Verification without network access        |
| Financial   | Independent financial integrity            |
| Security    | Independent security verification          |
| Conformance | Applicable backend and interface contracts |
| Integration | Cross-component verification               |
| Scale       | Increasing magnitudes and workload         |
| Stress      | Contention and resource pressure           |
| Resilience  | Failure and recovery                       |
| Endurance   | Sustained operation                        |
| Distributed | Multi-node verification                    |
| Release     | All mandatory release evidence             |

### 99\. Proposed configuration structure

```text
configuration/
├── README.md
├── defaults.toml
├── profiles/
│   ├── smoke.toml
│   ├── local.toml
│   ├── offline.toml
│   ├── constrained.toml
│   ├── financial.toml
│   ├── security.toml
│   ├── integration.toml
│   ├── scale.toml
│   ├── resilience.toml
│   ├── distributed.toml
│   └── release.toml
└── capabilities/
    ├── database.toml
    ├── network.toml
    ├── platform.toml
    └── toolchain.toml
```

Existing execution commands remain valid, including:

```bash
cargo test -p vimbai_financial_integrity
cargo test -p vimbai_scale
cargo test -p vimbai_test_support
```

The expanded XTASK interface could subsequently support:

```bash
cargo run -p xtask -- test --profile financial
cargo run -p xtask -- test --profile resilience
cargo run -p xtask -- test --profile offline
cargo run -p xtask -- test --profile release
```

These XTASK profile commands are proposed interfaces, not verified existing commands.

### PART XXIV — COMPREHENSIVE DOCUMENTATION

### 100\. Normative contracts

```text
contracts/
├── TEST-INDEPENDENCE-CONTRACT.md
├── TEST-SUPPORT-CONTRACT.md
├── REFERENCE-EVIDENCE-CONTRACT.md
├── FINANCIAL-INTEGRITY-CONTRACT.md
├── LEDGER-VERIFICATION-CONTRACT.md
├── MONETARY-VERIFICATION-CONTRACT.md
├── ACCOUNTING-VERIFICATION-CONTRACT.md
├── ACTUARIAL-VERIFICATION-CONTRACT.md
├── CONFORMANCE-CONTRACT.md
├── END-TO-END-CONTRACT.md
├── SECURITY-VERIFICATION-CONTRACT.md
├── CONCURRENCY-CONTRACT.md
├── RESILIENCE-CONTRACT.md
├── RECOVERY-CONTRACT.md
├── SCALE-CONTRACT.md
├── PERFORMANCE-CONTRACT.md
├── RESOURCE-CONTRACT.md
├── OFFLINE-VERIFICATION-CONTRACT.md
├── DISTRIBUTED-VERIFICATION-CONTRACT.md
├── FEDERATION-VERIFICATION-CONTRACT.md
├── INTEROPERABILITY-CONTRACT.md
├── COMPATIBILITY-CONTRACT.md
├── MIGRATION-VERIFICATION-CONTRACT.md
├── PROPERTY-VERIFICATION-CONTRACT.md
├── FUZZ-VERIFICATION-CONTRACT.md
├── SIMULATION-CONTRACT.md
├── FIXTURE-CONTRACT.md
├── EVIDENCE-CONTRACT.md
└── ACCEPTANCE-CONTRACT.md
```

Crate-local contracts shall reference these documents rather than reproduce competing normative definitions.

### 101\. Machine-readable specifications

```text
specifications/
├── tests/
│   ├── test-descriptor.schema.json
│   ├── test-result.schema.json
│   └── suite-result.schema.json
├── scenarios/
│   ├── scenario.schema.json
│   ├── operation-sequence.schema.json
│   └── expected-effect.schema.json
├── fixtures/
│   ├── fixture.schema.json
│   └── fixture-provenance.schema.json
├── workloads/
│   ├── workload.schema.json
│   └── resource-budget.schema.json
├── failures/
│   ├── fault-plan.schema.json
│   └── recovery-observation.schema.json
└── evidence/
    ├── verification-evidence.schema.json
    ├── counterexample.schema.json
    └── evidence-manifest.schema.json
```

### 102\. Supporting design documentation

```text
docs/
├── ARCHITECTURE.md
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── IMPLEMENTATION_PLAN.md
├── MIGRATION.md
├── VERIFICATION.md
├── READINESS.md
│
├── architecture/
│   ├── TEST_INDEPENDENCE.md
│   ├── VERIFICATION_LEVELS.md
│   ├── REFERENCE_MODELS.md
│   └── NON_DUPLICATION.md
│
├── financial/
│   ├── LEDGER_INTEGRITY.md
│   ├── EXACT_MONEY.md
│   ├── ACCOUNTING_CORRECTNESS.md
│   ├── CONTINUOUS_REPORTING.md
│   ├── ACCOUNTING_STANDARDS.md
│   └── ACTUARIAL_VERIFICATION.md
│
├── security/
│   ├── TEST_ENVIRONMENT_SECURITY.md
│   ├── SECURITY_ENFORCEMENT.md
│   ├── SECRET_PROTECTION.md
│   └── FAULT_INJECTION_SAFETY.md
│
├── execution/
│   ├── DETERMINISTIC_EXECUTION.md
│   ├── TEST_ISOLATION.md
│   ├── OFFLINE_EXECUTION.md
│   ├── CONCURRENCY.md
│   ├── RESOURCE_GOVERNANCE.md
│   └── FAILURE_RECOVERY.md
│
├── integration/
│   ├── COMMON_INTEGRATION.md
│   ├── LEDGER_CORE_INTEGRATION.md
│   ├── LEDGER_SERVICES_INTEGRATION.md
│   ├── ACCOUNTING_INTEGRATION.md
│   ├── SECURITY_INTEGRATION.md
│   ├── DATABASE_INTEGRATION.md
│   ├── APPLICATION_INTEGRATION.md
│   ├── RUNTIME_INTEGRATION.md
│   ├── PLATFORM_INTEGRATION.md
│   └── XTASK_INTEGRATION.md
│
├── evidence/
│   ├── REPOSITORY_BASELINE.md
│   ├── EXISTING_TEST_MAPPING.md
│   ├── REQUIREMENT_TRACEABILITY.md
│   ├── FIXTURE_PROVENANCE.md
│   ├── VERIFICATION_EVIDENCE.md
│   └── READINESS_EVIDENCE.md
│
└── components/
    └── [Mirror every substantive suite, directory and source file]
```

### 103\. Per-file design requirements

Every substantive test component shall have traceable documentation specifying its purpose, authoritative requirement, subject under test, dependencies, prerequisites, initial state, input generation, expected behaviour, assertions, independence of expected results, failure conditions, security constraints, resource requirements, reproducibility, cleanup and acceptance criteria.

The documentation must explain what a passing test establishes and what it does not establish.

### PART XXV — EXISTING IMPLEMENTATION MIGRATION

### 104\. Existing file mapping

| Existing file                           | Proposed destination or responsibility                                |
| --------------------------------------- | --------------------------------------------------------------------- |
| financial-integrity/Cargo.toml          | Preserve                                                              |
| financial-integrity/src/lib.rs          | Preserve independent crate contract                                   |
| financial-integrity/tests/invariants.rs | Financial integrity invariant suites                                  |
| financial-integrity/tests/parity.rs     | Preserve historical parity; reconcile compatibility integration       |
| financial-integrity/tests/properties.rs | Preserve financial properties; share generators where appropriate     |
| scale/Cargo.toml                        | Preserve                                                              |
| scale/src/lib.rs                        | Preserve facade; expand workload and magnitude helpers                |
| scale/tests/concurrency.rs              | Preserve regression coverage; integrate independent concurrency suite |
| scale/tests/magnitudes.rs               | Expand monetary magnitude verification                                |
| support/Cargo.toml                      | Preserve                                                              |
| support/src/lib.rs                      | Preserve public facade; expand database and shared infrastructure     |
| fixtures/parity/README.md               | Preserve historical evidence policy                                   |
| fixtures/parity/absorption-costing.json | Preserve original evidence                                            |
| fixtures/parity/treasury-analytics.json | Preserve original evidence                                            |

The existing `TestSchema` interface should remain available through compatibility re-exports during restructuring.

Nested test modules must be registered in actual Cargo test targets. Merely creating nested `.rs` files does not make Cargo execute them.

### PART XXVI — NORMATIVE INVARIANTS

### 105\. Independent verification invariants

| ID       | Binding requirement                                                         |
| -------- | --------------------------------------------------------------------------- |
| TEST-001 | Authored Rust shall forbid unsafe code                                      |
| TEST-002 | Independent test packages shall remain private                              |
| TEST-003 | Production runtime crates shall not depend on independent suites            |
| TEST-004 | Existing test package identities shall be preserved                         |
| TEST-005 | Ledger Core remains the production ledger authority                         |
| TEST-006 | Accounting remains the recognition authority                                |
| TEST-007 | Security remains the security decision authority                            |
| TEST-008 | Database remains the persistence authority                                  |
| TEST-009 | Runtime remains the execution authority                                     |
| TEST-010 | XTASK remains the engineering orchestration authority                       |
| TEST-011 | Reference models shall remain test-only                                     |
| TEST-012 | Expected results shall be independently justified                           |
| TEST-013 | Monetary assertions shall use applicable exact arithmetic                   |
| TEST-014 | Historical fixtures shall not be silently rewritten                         |
| TEST-015 | Test identities shall be unique                                             |
| TEST-016 | Tests shall remain isolated                                                 |
| TEST-017 | Test credentials shall be appropriately restricted                          |
| TEST-018 | Production environments shall be protected from destructive tests           |
| TEST-019 | Database namespace ownership shall be verified                              |
| TEST-020 | Cleanup failures shall remain visible                                       |
| TEST-021 | Secrets shall be redacted                                                   |
| TEST-022 | Missing prerequisites shall remain visible                                  |
| TEST-023 | Skipped tests shall not count as passed                                     |
| TEST-024 | Fake backend results shall not certify real backend behaviour               |
| TEST-025 | Simulated results shall not certify physical deployment behaviour           |
| TEST-026 | Financial atomicity shall be independently verified                         |
| TEST-027 | Financial consistency shall be independently verified                       |
| TEST-028 | Financial isolation shall be independently verified                         |
| TEST-029 | Financial durability shall be independently verified                        |
| TEST-030 | Financial immutability shall be independently verified                      |
| TEST-031 | Financial determinism shall be independently verified                       |
| TEST-032 | Financial idempotency shall be independently verified                       |
| TEST-033 | Financial traceability shall be independently verified                      |
| TEST-034 | Financial recoverability shall be independently verified                    |
| TEST-035 | Uncertain commitment shall be explicitly reconciled                         |
| TEST-036 | Repeated requests shall not duplicate prohibited effects                    |
| TEST-037 | Conflicting operation identities shall be detected                          |
| TEST-038 | Concurrent histories shall preserve applicable guarantees                   |
| TEST-039 | Security refusal shall prevent prohibited side effects                      |
| TEST-040 | Organisation isolation shall be verified                                    |
| TEST-041 | Book isolation shall be verified                                            |
| TEST-042 | Offline authority shall be verified                                         |
| TEST-043 | Synchronisation conflicts shall remain explicit                             |
| TEST-044 | Federated authority shall remain independent                                |
| TEST-045 | Migration shall preserve historical financial meaning                       |
| TEST-046 | Backup restoration shall preserve applicable integrity                      |
| TEST-047 | Reporting shall reconcile to committed financial facts                      |
| TEST-048 | Performance shall not be improved by weakening correctness                  |
| TEST-049 | Performance claims shall require measured evidence                          |
| TEST-050 | Workload magnitude shall be configurable                                    |
| TEST-051 | Resource budgets shall be respected                                         |
| TEST-052 | Generated scenarios shall be reproducible                                   |
| TEST-053 | Counterexamples shall preserve reproduction information                     |
| TEST-054 | Failure injection shall remain confined to test environments                |
| TEST-055 | Test evidence shall identify its source revision                            |
| TEST-056 | Stale evidence shall not certify newer implementations                      |
| TEST-057 | Mandatory failed verification shall block release readiness                 |
| TEST-058 | No placeholder test shall satisfy an acceptance requirement                 |
| TEST-059 | Standards claims shall identify applicable assumptions                      |
| TEST-060 | Test coverage shall not be misrepresented as proof of universal correctness |

### PART XXVII — IMPLEMENTATION ROADMAP

### 106\. Dependency-first implementation sequence

| Phase | Required work                                             |
| ----- | --------------------------------------------------------- |
| 1     | Complete repository-wide test inventory                   |
| 2     | Read every existing independent test completely           |
| 3     | Reconcile AGENTS instructions and architectural decisions |
| 4     | Discover all existing test consumers and CI targets       |
| 5     | Execute existing baseline suites                          |
| 6     | Establish requirement-to-test traceability                |
| 7     | Strengthen PostgreSQL namespace isolation                 |
| 8     | Correct retry classification and credential redaction     |
| 9     | Establish explicit skipped and blocked outcomes           |
| 10    | Introduce shared test configuration                       |
| 11    | Introduce reproducible test identities                    |
| 12    | Establish shared environment and cleanup infrastructure   |
| 13    | Consolidate deterministic generators                      |
| 14    | Introduce independent reference evidence                  |
| 15    | Expand exact monetary verification                        |
| 16    | Decompose existing financial invariant tests              |
| 17    | Verify all nine fundamental ledger guarantees             |
| 18    | Expand accounting recognition verification                |
| 19    | Establish continuous reporting verification               |
| 20    | Expand standards and actuarial reference fixtures         |
| 21    | Establish real backend conformance                        |
| 22    | Establish application and Runtime fixtures                |
| 23    | Establish end-to-end financial scenarios                  |
| 24    | Expand document and commercial scenarios                  |
| 25    | Establish independent security verification               |
| 26    | Establish cross-organisation and Book isolation tests     |
| 27    | Expand concurrent financial correctness                   |
| 28    | Establish deterministic concurrent history checking       |
| 29    | Establish safe failure injection                          |
| 30    | Establish crash and recovery verification                 |
| 31    | Establish backup and restoration verification             |
| 32    | Expand existing scale workloads                           |
| 33    | Establish measured performance verification               |
| 34    | Establish resource-constrained verification               |
| 35    | Establish offline authority verification                  |
| 36    | Establish synchronisation and convergence verification    |
| 37    | Establish distributed execution verification              |
| 38    | Establish federation verification                         |
| 39    | Expand interoperability and compatibility                 |
| 40    | Establish migration verification                          |
| 41    | Expand property-based verification                        |
| 42    | Establish fuzzing and counterexample retention            |
| 43    | Establish deterministic simulation                        |
| 44    | Establish universal acceptance scenarios                  |
| 45    | Establish structured verification evidence                |
| 46    | Integrate XTASK execution profiles                        |
| 47    | Reconcile mandatory CI and release gates                  |
| 48    | Complete per-component design documentation               |
| 49    | Execute independent verification infrastructure tests     |
| 50    | Conduct D4 design readiness assessment                    |

Implementation shall proceed incrementally without discarding functioning existing tests.

### PART XXVIII — D4 DESIGN READINESS

### 107\. D4 review checklist

### Independent tests D4 review

0/24

### 0%

Complete existing source and test inspection

Applicable repository instructions reconciled

Architecture decisions reconciled

Existing consumers identified

Independent test boundaries established

Production dependency restrictions established

Existing financial tests preserved

Reference evidence independence specified

All nine ledger guarantees specified

Exact monetary verification specified

Accounting and reporting verification specified

Security verification specified

Real backend conformance specified

Concurrency verification specified

Resilience and recovery specified

Scale and performance distinguished

Offline and distributed verification specified

Federation verification specified

Migration and compatibility specified

Fixture provenance established

Test evidence contracts established

XTASK and CI integration reconciled

Per-component design specifications completed

Acceptance requirements traceable

Manual design review aid. Completion does not independently certify D4.

### 108\. Critical system acceptance scenarios

| Scenario                      | Required outcome                           |
| ----------------------------- | ------------------------------------------ |
| Unbalanced journal            | Refused without prohibited writes          |
| Posted journal mutation       | Refused                                    |
| Invalid reversal              | Refused                                    |
| Valid reversal                | Original financial effect correctly offset |
| Duplicate posting             | One authoritative effect                   |
| Conflicting duplicate         | Explicit refusal                           |
| Crash before commit           | No prohibited partial commitment           |
| Crash after commit            | Original outcome recoverable               |
| Concurrent posting            | Applicable invariants preserved            |
| Concurrent period close       | Valid ordering and period controls         |
| Large monetary amount         | Exact preservation                         |
| Large allocation              | Conservation of applicable amount          |
| Cross-Book access             | Unauthorised access refused                |
| Cross-organisation access     | Unauthorised access refused                |
| Missing security evidence     | No unauthorised commitment                 |
| Offline delegated operation   | Applicable authority enforced              |
| Offline conflicting operation | Explicit reconciliation                    |
| Duplicate synchronisation     | No duplicate financial effect              |
| Network partition             | Applicable authority guarantees preserved  |
| Failed organisation workload  | Unrelated workloads appropriately isolated |
| Restored backup               | Financial history reconciles               |
| Historical migration          | No duplicate posting                       |
| Continuous financial report   | Consistent committed financial facts       |
| Malformed document            | Safe rejection or explicit uncertainty     |
| Missing PostgreSQL server     | Blocked or skipped evidence                |
| Failed mandatory verification | Release readiness refused                  |

### PART XXIX — EXPECTED IMPACT

### 109\. What this architecture will enable

Independent financial assurance

Challenge financial guarantees from outside their implementation.

End-to-end security

Verify actual enforcement across applications and financial operations.

Backend conformance

Verify equivalent applicable guarantees across supported stores.

Scalable correctness

Challenge increasing financial magnitudes and transaction volumes.

Recoverability

Verify interrupted and uncertain operations without duplicate effects.

Offline assurance

Verify disconnected execution, authority and synchronisation.

Distributed resilience

Challenge multi-node coordination and failure isolation.

Release confidence

Provide reproducible evidence instead of unsupported readiness claims.

### 110\. Repository evidence

The design was grounded in the following resources at commit `2094d4abfa8d7ea1b2efb986602b52fec6b6d301`.

| Repository resource          | Inspection status                        |
| ---------------------------- | ---------------------------------------- |
| rust/tests/                  | Complete recursive inventory             |
| Financial integrity manifest | Completely read                          |
| Financial integrity lib.rs   | Completely read                          |
| invariants.rs                | First 4,000 characters inspected         |
| properties.rs                | First 4,000 characters inspected         |
| parity.rs                    | First 4,000 characters inspected         |
| Scale crate                  | All four files completely read           |
| Support crate                | Both files completely read               |
| Parity fixture policy        | Completely read                          |
| Parity JSON fixtures         | Inventory verified; contents not audited |

### 111\. Completion status

Existing test crates

### 3

Existing repository entries

### 24

Fundamental ledger guarantees

### 9

Normative invariants

### 60

Implementation phases

### 50

Design sections

### 111

D4 certification

Pending

Outstanding work and limitations: The actual directory inventory, all three manifests, complete Scale implementation and complete Support implementation were inspected. However, the large financial integrity test files were only partially read. A complete audit of those files, applicable AGENTS instructions, ADRs, CI workflows, open pull requests and all crate-local test consumers remains necessary.

The additional test crates, reference models, execution profiles and directory structures are proposed architectural decisions. Their final separation must be reconciled with existing verification ownership to avoid unnecessary duplication. Supporting documents have been specified but not individually authored. No repository modifications or test executions were performed.

### 112\. Final architectural principle

`rust/tests/` should become Vimbai's independent verification authority.

The relationship between the three fundamental engineering responsibilities should be:

| Component    | Responsibility                                                       |
| ------------ | -------------------------------------------------------------------- |
| rust/crates/ | Implement Vimbai correctly                                           |
| rust/tests/  | Independently challenge and verify Vimbai                            |
| rust/xtask/  | Coordinate engineering governance, verification and release evidence |

Ledger Core establishes the financial rules. Independent tests establish evidence that those rules hold throughout Vimbai. XTASK ensures that the required evidence is available before readiness or release claims are accepted.

This separation will help Vimbai grow without weakening its financial integrity, security, resilience or architectural independence.
