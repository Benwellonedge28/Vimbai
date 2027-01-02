**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### Vimbai Ledger Core — Comprehensive System Design

The design shall expand the existing `ledger-core` crate into Vimbai's authoritative financial integrity kernel, rather than introduce a separate V2 ledger.

Its responsibilities shall include exact financial validation, accounting invariants, journal integrity, reversal correctness, deterministic financial state transitions and independently verifiable financial history.

The broader enterprise ledger requirements discussed throughout this conversation shall be incorporated through explicit integration contracts. Authentication, database execution, distributed consensus, synchronization, accounting-domain workflows and other responsibilities belonging to existing crates must not be independently reimplemented inside `ledger-core`.

### 1\. Document control and repository evidence

| Property                | Specification                            |
| ----------------------- | ---------------------------------------- |
| Document                | Vimbai Ledger Core Comprehensive Design  |
| Component               | rust/crates/kernel/ledger-core/          |
| Repository              | Benwellonedge28/Vimbai                   |
| Base commit             | 461947fda30397864fff08de38afe3f9a46d7907 |
| Architecture family     | Kernel                                   |
| Implementation language | Safe Rust                                |
| Storage dependency      | None                                     |
| Target design readiness | D4                                       |
| Current document status | Repository-grounded working draft        |
| Development strategy    | Expand existing implementation           |
| Separate V2 ledger      | Prohibited                               |

### 1.1 Repository authorities

The design is governed by the following existing repository documents:

* [AGENTS.md](https://github.com/Benwellonedge28/Vimbai/blob/461947fda30397864fff08de38afe3f9a46d7907/AGENTS.md)

* [Dependency rules](https://github.com/Benwellonedge28/Vimbai/blob/461947fda30397864fff08de38afe3f9a46d7907/docs/architecture/dependency-rules.md)

* [MONEY.md](https://github.com/Benwellonedge28/Vimbai/blob/461947fda30397864fff08de38afe3f9a46d7907/rust/MONEY.md)

* [Existing ledger-core](https://github.com/Benwellonedge28/Vimbai/tree/461947fda30397864fff08de38afe3f9a46d7907/rust/crates/kernel/ledger-core)

* [Existing ledger-services](https://github.com/Benwellonedge28/Vimbai/tree/461947fda30397864fff08de38afe3f9a46d7907/rust/crates/kernel/ledger-services)

A particularly important architectural requirement was confirmed directly in the repository's dependency rules: `ledger-core` must remain pure and store-free.

The repository intentionally separates posting integrity from ledger reading and reconciliation. Therefore, moving database transactions, account management, authentication or synchronization engines into `ledger-core` would violate its established architectural purpose.

### 2\. Existing implementation

The verified existing structure is:

```text
rust/crates/kernel/ledger-core/
├── .gitignore
├── Cargo.toml
├── Cargo.lock
└── src/
    ├── lib.rs
    ├── analytics.rs
    ├── double_entry.rs
    ├── hash_chain.rs
    └── reversal.rs
```

### 2.1 Existing responsibilities and defects

| Existing file   | Verified responsibility                       | Required improvement                                                      |
| --------------- | --------------------------------------------- | ------------------------------------------------------------------------- |
| lib.rs          | Public interfaces and unsafe-code prohibition | Controlled exports and exact authoritative interfaces                     |
| double_entry.rs | Journal validation                            | Eliminate floating-point authoritative paths and fixed-scale rounding     |
| hash_chain.rs   | SHA-256 journal chaining                      | Versioned canonicalization, trusted checkpoints and stronger verification |
| reversal.rs     | Reversal validation                           | Exact multiset comparison throughout                                      |
| analytics.rs    | Financial calculations and validation         | Correct historical formula defects and remove competing validation        |

### 2.2 Existing architectural defects

The previous source inspection established the following concrete issues:

Double-entry validation

* An exact `Money`-based validator already exists.

* Legacy floating-point validation remains available.

* The legacy validator rounds to a fixed ten-decimal scale.

* Some validation result types still represent financial totals using `f64`.

Reversal validation

* An exact multiset-based reversal validator exists.

* The legacy implementation uses floating-point tolerances.

* Duplicate account-line multiplicity is not handled as reliably by the legacy implementation.

Cryptographic integrity

* Hash chaining already exists.

* Canonical JSON key ordering is implemented.

* Hash chaining alone cannot detect complete history replacement or truncation without an independently trusted reference.

* The existing computation and verification modes must be distinguished explicitly.

Analytics

Historical compatibility tests preserve certain incorrect financial calculations. Examples identified in the inspected source include journal validation that can accept one-sided data, incorrect ageing bucket calculations and incorrect gross-margin calculations.

These defects must be corrected through controlled migration. Historical compatibility is not a sufficient justification for returning incorrect authoritative financial results.

### 3\. Architectural ownership

Application layer

Use cases, authorization orchestration and execution

Accounting domains

Ledger-services

Database adapters

Platform services

### Ledger-core

Exact posting integrity, financial invariants, reversal correctness, canonical commitments and verification

Common

Money, identifiers and shared primitives

Logical dependency direction. Ledger-core does not depend on the application, platform, domain or database layers.

### 3.1 Responsibility boundaries

| Responsibility                      | Authoritative owner                                |
| ----------------------------------- | -------------------------------------------------- |
| Double-entry correctness            | Ledger-core                                        |
| Posting invariants                  | Ledger-core                                        |
| Exact reversal correctness          | Ledger-core                                        |
| Journal integrity commitments       | Ledger-core                                        |
| Financial integrity proof semantics | Ledger-core                                        |
| Monetary representation             | Common                                             |
| Shared arithmetic primitives        | Common and calculations                            |
| Account management                  | Existing ledger-services and accounting components |
| Ledger reading and reconciliation   | Ledger-services                                    |
| Document lifecycle                  | Existing ledger-services state machine             |
| Financial business workflows        | Accounting and other domains                       |
| Accounting standards                | Accounting domain                                  |
| Authentication and credentials      | Identity                                           |
| Role-based permissions              | RBAC                                               |
| Attribute-based permissions         | ABAC                                               |
| Book security policies              | Security domain                                    |
| Organisation membership             | Tenancy                                            |
| Database transactions               | Database adapters                                  |
| Offline synchronization             | Offline-sync                                       |
| Cross-domain coordination           | Application                                        |
| Transport and wire formatting       | Existing adapters and applications                 |

The ledger kernel shall define financial correctness conditions that these components must satisfy. It shall not take over their implementation responsibilities.

### 4\. Fundamental design objectives

The ledger-core crate shall support the same financial integrity guarantees across every supported deployment:

* Single-user offline mobile devices.

* Personal and household Books.

* Sole traders and small businesses.

* Large enterprises.

* Financial institutions.

* Multinational organisations.

* Governments and public institutions.

* International organisations.

* Independently self-hosted deployments.

* Federated and distributed financial infrastructure.

The kernel shall not assume internet connectivity, a particular database, operating system, processor architecture, accounting jurisdiction, organisation size or deployment topology.

### 4.1 Fundamental guarantees

| Guarantee       | Ledger-core responsibility                 | External enforcement              |
| --------------- | ------------------------------------------ | --------------------------------- |
| Atomicity       | Define indivisible financial effects       | Database and application          |
| Consistency     | Enforce financial invariants               | All posting consumers             |
| Isolation       | Define state-dependent preconditions       | Database concurrency mechanisms   |
| Durability      | Define committed record integrity          | Persistence infrastructure        |
| Immutability    | Define immutable posting commitments       | Storage enforcement               |
| Determinism     | Produce reproducible validation results    | Canonical inputs                  |
| Idempotency     | Define financial operation identity        | Durable uniqueness enforcement    |
| Traceability    | Define financial provenance binding        | Application and audit             |
| Recoverability  | Verify reconstructed financial history     | Recovery infrastructure           |
| Independence    | Validate financial scope boundaries        | Tenancy and infrastructure        |
| Confidentiality | Avoid unnecessary financial disclosure     | Security and encryption providers |
| Verifiability   | Provide independent integrity verification | Trusted evidence providers        |

Ledger-core must not claim that a transaction is durable merely because its financial contents passed validation.

### 5\. Comprehensive expanded directory structure

The following is the proposed expansion of the existing crate.

Existing public entry points shall remain available during controlled migration. New modules shall contain the authoritative implementations rather than create competing versions.

```text
rust/crates/kernel/ledger-core/
├── .gitignore
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── lib.rs
│   ├── analytics.rs
│   ├── double_entry.rs
│   ├── hash_chain.rs
│   ├── reversal.rs
│   ├── foundation/
│   ├── model/
│   ├── invariants/
│   ├── validation/
│   ├── journal/
│   ├── posting/
│   ├── transaction/
│   ├── monetary/
│   ├── currency/
│   ├── dimensions/
│   ├── accounting_constraints/
│   ├── period_constraints/
│   ├── balance_integrity/
│   ├── corrections/
│   ├── canonicalisation/
│   ├── integrity/
│   ├── temporal/
│   ├── concurrency_contracts/
│   ├── persistence_contracts/
│   ├── distributed_contracts/
│   ├── offline_contracts/
│   ├── security_contracts/
│   ├── reconciliation_contracts/
│   ├── recovery_contracts/
│   ├── interoperability/
│   ├── resource_management/
│   ├── performance/
│   ├── verification/
│   ├── compatibility/
│   └── diagnostics/
├── tests/
├── benches/
└── examples/
```

This structure introduces 30 proposed source-module directories. Their purpose is to separate financial integrity responsibilities without turning the kernel into an accounting application or infrastructure service.

Directories ending in `contracts` contain pure financial requirements and verification logic, not independent implementations of external services.

### 6\. Crate root and existing files

### 6.1 `Cargo.toml`

The existing manifest shall be expanded only where justified.

Requirements:

* Preserve the existing package identity.

* Preserve workspace integration.

* Maintain compatibility with repository dependency rules.

* Avoid dependencies on database adapters.

* Avoid dependencies on accounting domains.

* Avoid dependencies on identity, RBAC, ABAC and security domains.

* Avoid dependencies on network or asynchronous execution frameworks unless an approved architectural change establishes necessity.

* Review every new third-party dependency.

* Support reproducible builds.

* Avoid enabling unnecessary dependency features.

* Maintain resource-efficient compilation.

### 6.2 `Cargo.lock`

The existing lockfile shall not be independently regenerated or removed without checking the repository's workspace lockfile policy.

### 6.3 `lib.rs`

The crate root shall remain the controlled public interface.

```rust
#![forbid(unsafe_code)]
```

Its responsibilities shall include module declarations, carefully selected public exports, compatibility interfaces and crate-level documentation.

Internal implementation types shall not become public merely for convenience.

### 6.4 `double_entry.rs`

Preserve the existing public entry point while consolidating authoritative validation under the exact validation modules.

The existing exact validator shall be expanded, not independently rewritten elsewhere.

### 6.5 `hash_chain.rs`

Preserve historical hash verification while introducing explicitly versioned integrity mechanisms.

Historical records must remain verifiable using the algorithm and canonicalization rules under which they were originally committed.

### 6.6 `reversal.rs`

Preserve the public reversal interface while transitioning authoritative reversal validation to exact, multiplicity-preserving semantics.

### 6.7 `analytics.rs`

This file requires architectural reconciliation.

General financial analysis does not automatically belong to the posting integrity kernel. The existing analytics implementation shall be classified function by function:

| Function category                    | Target ownership                |
| ------------------------------------ | ------------------------------- |
| Posting invariant verification       | Ledger-core                     |
| Pure financial calculations          | Appropriate calculations crate  |
| Ledger reading and reconciliation    | Ledger-services                 |
| Business-specific financial analysis | Relevant domain                 |
| Historical response compatibility    | Existing compatibility boundary |

No function shall be moved until its callers, tests and compatibility requirements have been inspected.

### 7\. Foundation

```text
foundation/
├── mod.rs
├── types.rs
├── identifiers.rs
├── scope.rs
├── versions.rs
├── capabilities.rs
├── errors.rs
├── results.rs
├── evidence.rs
├── limits.rs
└── contracts.rs
```

| File            | Responsibility                                               |
| --------------- | ------------------------------------------------------------ |
| types.rs        | Ledger-specific financial vocabulary                         |
| identifiers.rs  | Ledger-specific identifier semantics using common primitives |
| scope.rs        | Financial Book and organisation scope binding                |
| versions.rs     | Ledger contract and integrity-format versions                |
| capabilities.rs | Supported financial verification capabilities                |
| errors.rs       | Structured financial integrity errors                        |
| results.rs      | Exact validation and verification results                    |
| evidence.rs     | Evidence references and financial bindings                   |
| limits.rs       | Configurable resource-budget contracts                       |
| contracts.rs    | Shared kernel contract definitions                           |

Shared identifiers and monetary types shall be reused from `vimbai_common`.

The foundation shall not introduce a second `Money` type.

### 8\. Financial model

```text
model/
├── mod.rs
├── account_reference.rs
├── book_reference.rs
├── organisation_reference.rs
├── journal_reference.rs
├── transaction_reference.rs
├── source_reference.rs
├── entry.rs
├── line.rs
├── movement.rs
├── direction.rs
├── amount.rs
├── quantity.rs
├── provenance.rs
├── metadata.rs
├── revision.rs
└── immutable_record.rs
```

This module shall define the financial facts required to validate a posting.

It shall not manage account creation, Book ownership, organisation registration or document storage.

### 8.1 Financial record requirements

A validated financial record shall support binding to:

| Field                  | Purpose                          |
| ---------------------- | -------------------------------- |
| Journal identifier     | Stable journal identity          |
| Transaction identifier | Financial operation identity     |
| Organisation reference | Financial ownership scope        |
| Book reference         | Ledger boundary                  |
| Account reference      | Posting destination              |
| Debit and credit       | Exact financial movement         |
| Currency reference     | Monetary denomination            |
| Accounting date        | Effective financial date         |
| Recording time         | Historical recording evidence    |
| Source reference       | Originating financial event      |
| Policy revision        | Applicable financial constraints |
| Integrity version      | Verification compatibility       |
| Predecessor commitment | History continuity               |
| Dimension references   | Financial classification         |

Not every field must be mandatory for every journal type. Required fields shall be determined by explicit, versioned contracts.

### 9\. Financial invariants

```text
invariants/
├── mod.rs
├── catalogue.rs
├── invariant_id.rs
├── evaluation.rs
├── violations.rs
├── composition.rs
├── double_entry/
│   ├── mod.rs
│   ├── balance.rs
│   ├── line_structure.rs
│   ├── minimum_structure.rs
│   ├── non_negative.rs
│   ├── exact_totals.rs
│   └── compound_entries.rs
├── identity/
│   ├── mod.rs
│   ├── journal_identity.rs
│   ├── transaction_identity.rs
│   ├── line_identity.rs
│   └── source_identity.rs
├── scope/
│   ├── mod.rs
│   ├── book.rs
│   ├── organisation.rs
│   ├── account.rs
│   └── cross_scope.rs
├── history/
│   ├── mod.rs
│   ├── immutability.rs
│   ├── continuity.rs
│   ├── uniqueness.rs
│   ├── correction_linkage.rs
│   └── historical_consistency.rs
└── conservation/
    ├── mod.rs
    ├── monetary.rs
    ├── currency.rs
    ├── quantity.rs
    └── batch.rs
```

### 9.1 Exact double-entry invariant

For a conventional monetary journal:

\\sum_{i=1}^{n} D_i = \\sum_{i=1}^{n} C_i

For every monetary posting line:

D_i \\geq 0,\\qquad C_i \\geq 0

Exactly one side shall carry a positive monetary movement.

The existing minimum two-line requirement shall remain an accounting invariant. It is not an arbitrary scalability limit.

### Compound journal validation example

| Account          | Debit    | Credit   |
| ---------------- | -------- | -------- |
| Inventory        | 1,000.00 | —        |
| Recoverable tax  | 150.00   | —        |
| Supplier payable | —        | 1,150.00 |
| Total            | 1,150.00 | 1,150.00 |

Total debit

### 1,150.00

Total credit

### 1,150.00

Exact monetary balance satisfied

Financial balance alone does not establish authorization or economic legitimacy.

No tolerance-based balancing shall be permitted in authoritative monetary validation.

### 10\. Validation

```text
validation/
├── mod.rs
├── request.rs
├── report.rs
├── context.rs
├── engine.rs
├── composition.rs
├── completeness.rs
├── determinism.rs
├── structural/
│   ├── mod.rs
│   ├── journal.rs
│   ├── lines.rs
│   ├── identifiers.rs
│   ├── references.rs
│   └── metadata.rs
├── financial/
│   ├── mod.rs
│   ├── double_entry.rs
│   ├── amounts.rs
│   ├── currencies.rs
│   ├── dimensions.rs
│   ├── periods.rs
│   └── conservation.rs
├── contextual/
│   ├── mod.rs
│   ├── account_snapshot.rs
│   ├── policy_snapshot.rs
│   ├── period_snapshot.rs
│   ├── book_snapshot.rs
│   └── history_snapshot.rs
└── batch/
    ├── mod.rs
    ├── entries.rs
    ├── dependencies.rs
    ├── completeness.rs
    └── atomic_effects.rs
```

The validation engine shall consume explicit financial facts and produce deterministic results.

It shall distinguish:

* Valid financial inputs.

* Invalid financial inputs.

* Incomplete validation context.

* Unsupported contract versions.

* Resource-budget exhaustion.

* Integrity verification failures.

Incomplete validation must never be represented as successful validation.

The validator shall not query a database to obtain missing information.

### 11\. Journal integrity model

```text
journal/
├── mod.rs
├── header.rs
├── entry.rs
├── line.rs
├── compound.rs
├── identity.rs
├── source.rs
├── classification.rs
├── metadata.rs
├── sequence.rs
├── linkage.rs
├── lifecycle_contract.rs
├── immutable_payload.rs
├── draft_constraints.rs
├── posted_constraints.rs
├── batch.rs
└── verification.rs
```

This module shall define journal integrity rather than journal persistence.

It shall support:

* General journals.

* Compound journals.

* Subsidiary journal references.

* Opening entries.

* Closing entries.

* Reversal entries.

* Adjustment entries.

* Reclassification entries.

* Recurring-entry references.

* Consolidation-entry references.

* Fund-accounting entries.

* Statistical-entry references.

The list shall not become a permanently closed enumeration of all possible financial journal categories.

Business-specific journal construction remains with the accounting domains.

### 12\. Posting authority

```text
posting/
├── mod.rs
├── request.rs
├── context.rs
├── intent.rs
├── validated_intent.rs
├── effect.rs
├── effect_set.rs
├── preconditions.rs
├── postconditions.rs
├── constraints.rs
├── receipt_contract.rs
├── rejection.rs
├── provenance.rs
├── batch/
│   ├── mod.rs
│   ├── model.rs
│   ├── validation.rs
│   ├── dependencies.rs
│   ├── effect_set.rs
│   └── verification.rs
└── verification/
    ├── mod.rs
    ├── intent_binding.rs
    ├── effect_binding.rs
    ├── receipt_binding.rs
    └── committed_record.rs
```

### 12.1 Posting lifecycle

Financial intent

Constructed by the calling accounting domain

Trusted execution context

Provided by application and security authorities

Ledger-core validation

Exact amounts, invariants, scope and constraints

Validated financial effects

Bound to the validated input and preconditions

Authoritative database commit

Atomic persistence and commit-time revalidation

Committed receipt

Durable result returned by the execution layer

Independent verification

Financial history and integrity checked against evidence

Ledger-core shall produce validated financial effects, not independently execute database commits.

A validated intent must be bound to its exact contents and applicable state preconditions. It must not become an indefinitely reusable permission to post.

### 13\. Financial transaction contracts

```text
transaction/
├── mod.rs
├── identity.rs
├── envelope.rs
├── intent.rs
├── effect.rs
├── atomic_group.rs
├── dependencies.rs
├── ordering.rs
├── lifecycle.rs
├── transition_constraints.rs
├── outcome.rs
├── receipt.rs
├── provenance.rs
├── idempotency/
│   ├── mod.rs
│   ├── operation_identity.rs
│   ├── payload_binding.rs
│   ├── duplicate_equivalence.rs
│   ├── conflicting_reuse.rs
│   └── receipt_binding.rs
└── verification/
    ├── mod.rs
    ├── transaction.rs
    ├── atomic_group.rs
    ├── dependencies.rs
    └── outcome.rs
```

### 13.1 Idempotency semantics

| Situation                                     | Required result                       |
| --------------------------------------------- | ------------------------------------- |
| New operation identity                        | Eligible for validation               |
| Same identity and identical financial payload | Equivalent retry                      |
| Same identity and different financial payload | Conflict                              |
| Previously committed operation                | Existing authoritative outcome        |
| Interrupted operation with uncertain outcome  | Resolve through persistence authority |

Durable idempotency records and uniqueness constraints belong to the execution and persistence layers.

The kernel shall define equivalence and payload-binding semantics.

### 14\. Exact monetary integrity

```text
monetary/
├── mod.rs
├── contract.rs
├── amount_validation.rs
├── exact_totals.rs
├── comparison.rs
├── sign.rs
├── conservation.rs
├── precision/
│   ├── mod.rs
│   ├── representation.rs
│   ├── scale_constraints.rs
│   ├── precision_loss.rs
│   ├── canonical_amount.rs
│   └── validation.rs
├── rounding/
│   ├── mod.rs
│   ├── policy_reference.rs
│   ├── rounding_evidence.rs
│   ├── residual_validation.rs
│   └── conservation.rs
└── allocation/
    ├── mod.rs
    ├── allocation_evidence.rs
    ├── residuals.rs
    └── verification.rs
```

### 14.1 Authoritative monetary representation

The existing `vimbai_common::Money` shall remain the authoritative monetary type.

Ledger-core must not create another decimal engine.

| Monetary layer          | Required behaviour                           |
| ----------------------- | -------------------------------------------- |
| Internal representation | Exact arbitrary-precision amounts            |
| Journal validation      | Exact equality                               |
| Currency display        | Configurable currency-specific formatting    |
| Rounding                | Explicit applicable policy                   |
| Transport               | Exact decimal strings                        |
| Historical verification | Preserve original committed monetary meaning |
| Resource consumption    | Explicit configurable budgets                |

Vimbai shall not restrict its internal ledger to two, six or ten decimal places.

The existing six-decimal wire-formatting convention and ten-decimal legacy validation scale must be reconciled with the exact-money contract.

For example, a legitimate amount of `0.000000000001` must not silently become zero because of a legacy formatting boundary.

### 14.2 Monetary conservation

When an amount is allocated among multiple financial effects:

A=\\sum_{i=1}^{n}a_i

The sum of the allocations must equal the original amount exactly.

Any rounding residual shall be assigned through an explicit financial policy. The kernel shall verify the resulting conservation invariant.

### 15\. Currency integrity

```text
currency/
├── mod.rs
├── reference.rs
├── denomination.rs
├── functional_currency.rs
├── transaction_currency.rs
├── reporting_currency.rs
├── amount_binding.rs
├── conversion_evidence.rs
├── rate_reference.rs
├── rate_version.rs
├── balance_constraints.rs
├── settlement_constraints.rs
├── revaluation_constraints.rs
├── rounding_constraints.rs
└── verification.rs
```

The kernel shall validate currency bindings and monetary conservation without independently maintaining exchange-rate markets or calculating accounting treatments.

Existing accounting components such as `exchange.rs`, `fx_balances.rs`, `fx_revaluation.rs` and `fx_settlement.rs` shall retain their responsibilities.

### 15.1 Multi-currency requirements

The ledger shall support explicit transaction-currency and functional-currency amounts.

It must not sum unrelated currencies and declare the result balanced.

Applicable posting policies shall establish which denomination must balance and how conversion evidence is represented.

Exchange-rate provenance, effective date, policy revision and conversion results shall be bound to the financial record where required.

### 16\. Accounting dimensions

```text
dimensions/
├── mod.rs
├── reference.rs
├── assignment.rs
├── dimension_set.rs
├── schema_reference.rs
├── version.rs
├── scope.rs
├── cardinality.rs
├── required_dimensions.rs
├── combination_constraints.rs
├── canonical_order.rs
└── verification.rs
```

The kernel shall support financial classification references without maintaining the underlying business registries.

Dimensions may represent departments, projects, funds, programmes, branches, cost centres, grants, contracts or future user-defined classifications.

There shall be no fixed architectural maximum number of dimensions.

Resource budgets shall protect validation against excessively large or malicious inputs.

### 17\. Accounting policy constraints

```text
accounting_constraints/
├── mod.rs
├── policy_reference.rs
├── policy_version.rs
├── policy_snapshot.rs
├── effective_period.rs
├── constraint_set.rs
├── evaluation.rs
├── evidence.rs
├── account_constraints.rs
├── recognition_constraints.rs
├── classification_constraints.rs
├── measurement_constraints.rs
├── basis_constraints.rs
├── fund_constraints.rs
├── commitment_constraints.rs
├── consolidation_constraints.rs
├── statistical_constraints.rs
└── verification.rs
```

Ledger-core shall remain accounting-standard neutral.

It shall accept applicable financial constraints from authorised external accounting components and validate their application to proposed financial effects.

The kernel must not independently implement IFRS, IPSAS, US GAAP or national accounting legislation.

### 17.1 Universal accounting support

| Accounting capability       | Kernel contribution                         |
| --------------------------- | ------------------------------------------- |
| IFRS                        | Exact posting and policy binding            |
| IFRS for SMEs               | Applicable constraint validation            |
| IPSAS                       | Public-sector posting integrity             |
| National GAAP               | Versioned policy references                 |
| Fund accounting             | Fund classification and balance constraints |
| Encumbrance accounting      | Commitment-effect integrity                 |
| Management accounting       | Dimension and allocation integrity          |
| Consolidation               | Adjustment and elimination integrity        |
| Islamic accounting          | Applicable external policy constraints      |
| Cash and accrual accounting | Basis-specific posting constraints          |

Supporting these contracts does not establish compliance with a particular accounting framework. Regulatory conformance must be demonstrated by the relevant accounting implementation.

### 18\. Financial period constraints

```text
period_constraints/
├── mod.rs
├── period_reference.rs
├── period_snapshot.rs
├── calendar_reference.rs
├── effective_date.rs
├── open_period.rs
├── closed_period.rs
├── adjustment_period.rs
├── backdating.rs
├── reopening_evidence.rs
├── closing_preconditions.rs
├── concurrent_closure.rs
└── verification.rs
```

The existing accounting period module shall remain responsible for period management.

Ledger-core shall validate whether a proposed posting is consistent with the supplied authoritative period snapshot.

The database adapter must ensure that a concurrent period closure cannot invalidate the snapshot between validation and commit.

### 19\. Balance integrity

```text
balance_integrity/
├── mod.rs
├── balance_reference.rs
├── movement.rs
├── exact_delta.rs
├── opening_balance.rs
├── closing_balance.rs
├── running_balance.rs
├── conservation.rs
├── control_totals.rs
├── trial_balance_constraints.rs
├── projection_contract.rs
├── snapshot_contract.rs
├── discrepancy.rs
└── verification.rs
```

The kernel shall provide pure integrity checks for financial balances and movement sets.

It shall not maintain an independent balance database.

For an applicable account:

B_{\\text{closing}}
=
B_{\\text{opening}}+\\sum \\text{signed movements}

The account's normal-balance convention shall come from the applicable financial model.

Cached balances, materialized views and reporting projections shall remain derived financial information rather than independent sources of truth.

### 20\. Corrections, reversals and adjustments

```text
corrections/
├── mod.rs
├── correction_reference.rs
├── reason.rs
├── original_binding.rs
├── reversal/
│   ├── mod.rs
│   ├── exact_match.rs
│   ├── line_multiplicity.rs
│   ├── account_binding.rs
│   ├── currency_binding.rs
│   ├── dimension_binding.rs
│   ├── full_reversal.rs
│   ├── partial_reversal.rs
│   └── verification.rs
├── adjustment/
│   ├── mod.rs
│   ├── effect.rs
│   ├── linkage.rs
│   ├── constraints.rs
│   └── verification.rs
├── reclassification/
│   ├── mod.rs
│   ├── source.rs
│   ├── destination.rs
│   ├── conservation.rs
│   └── verification.rs
└── restatement/
    ├── mod.rs
    ├── historical_binding.rs
    ├── policy_revision.rs
    ├── correction_chain.rs
    └── verification.rs
```

### 20.1 Reversal correctness

For a full reversal, the exact financial effects of the original journal shall be negated.

### Original journal

| Account | Debit  | Credit |
| ------- | ------ | ------ |
| Expense | 500.00 | —      |
| Bank    | —      | 500.00 |

### Linked reversal journal

| Account | Debit  | Credit |
| ------- | ------ | ------ |
| Expense | —      | 500.00 |
| Bank    | 500.00 | —      |

Combined net financial effect

### 0.00

Both journals remain in the financial history.

The existing exact reversal implementation shall be extended to bind applicable currency, dimensions, financial scope and original journal identity.

Partial reversals shall only be enabled under explicit accounting policies. They must not permit cumulative reversal beyond the eligible original financial effects.

Durable enforcement of reversal uniqueness remains a persistence responsibility.

### 21\. Canonical financial representation

```text
canonicalisation/
├── mod.rs
├── contract.rs
├── version.rs
├── encoding.rs
├── ordering.rs
├── field_rules.rs
├── amount_encoding.rs
├── identifier_encoding.rs
├── date_encoding.rs
├── dimension_encoding.rs
├── metadata_encoding.rs
├── journal_encoding.rs
├── transaction_encoding.rs
├── domain_separation.rs
├── historical_formats.rs
└── verification.rs
```

Canonicalization shall ensure that equivalent authoritative financial inputs produce identical commitment bytes under the same format version.

Requirements include deterministic field ordering, exact amount encoding, unambiguous type boundaries, explicit format versions and stable treatment of optional fields.

The kernel shall not silently change the canonical encoding of historical journals.

Existing hash formats shall remain supported for historical verification.

### 22\. Cryptographically verifiable ledger

```text
integrity/
├── mod.rs
├── contract.rs
├── digest.rs
├── commitment.rs
├── algorithm_reference.rs
├── algorithm_version.rs
├── genesis.rs
├── history/
│   ├── mod.rs
│   ├── predecessor.rs
│   ├── continuity.rs
│   ├── ordering.rs
│   ├── missing_entries.rs
│   ├── duplicate_entries.rs
│   ├── fork_detection.rs
│   └── verification.rs
├── hash_chains/
│   ├── mod.rs
│   ├── legacy.rs
│   ├── versioned_chain.rs
│   ├── entry_commitment.rs
│   ├── chain_head.rs
│   ├── chain_segment.rs
│   └── verification.rs
├── merkle/
│   ├── mod.rs
│   ├── leaf.rs
│   ├── node.rs
│   ├── root.rs
│   ├── construction.rs
│   ├── incremental.rs
│   └── verification.rs
├── checkpoints/
│   ├── mod.rs
│   ├── model.rs
│   ├── history_binding.rs
│   ├── sequence_binding.rs
│   ├── trusted_reference.rs
│   ├── signed_evidence.rs
│   └── verification.rs
├── proofs/
│   ├── mod.rs
│   ├── inclusion.rs
│   ├── consistency.rs
│   ├── completeness.rs
│   ├── history_segment.rs
│   ├── proof_version.rs
│   └── verification.rs
└── privacy_proofs/
    ├── mod.rs
    ├── statement.rs
    ├── public_inputs.rs
    ├── commitment_binding.rs
    ├── provider_contract.rs
    └── verification.rs
```

### 22.1 Hash-linked history

Each journal binds its predecessor. A separately trusted checkpoint provides evidence against history replacement and truncation.

A proposed versioned commitment may follow the conceptual construction:

H_i=\\operatorname{Hash}(V\\parallel S\\parallel H_{i-1}\\parallel E_i)

Where:

* identifies the integrity format.

* binds the ledger scope.

* is the predecessor commitment.

* is the canonical journal representation.

The exact encoding must be specified and tested before adoption.

### 22.2 Cryptographic ownership

Ledger-core shall own financial commitment semantics.

It shall not implement its own general-purpose encryption library, digital-signature algorithms, key vault or post-quantum cryptographic primitives.

Those capabilities shall be consumed through reviewed providers and verified evidence contracts.

### 22.3 Independent verification

The kernel shall support verification of:

* Individual journal commitments.

* Complete journal chains.

* Bounded history segments.

* Trusted chain heads.

* Merkle inclusion proofs.

* Consistency proofs.

* Signed checkpoint bindings.

* Historical integrity versions.

Zero-knowledge financial proofs are a future extension. They shall not become mandatory dependencies for ordinary offline accounting.

### 23\. Temporal financial integrity

```text
temporal/
├── mod.rs
├── effective_date.rs
├── recording_time.rs
├── transaction_time.rs
├── approval_reference.rs
├── synchronisation_reference.rs
├── valid_interval.rs
├── revision_interval.rs
├── historical_policy.rs
├── historical_classification.rs
├── historical_rate.rs
├── bitemporal/
│   ├── mod.rs
│   ├── model.rs
│   ├── effective_history.rs
│   ├── recorded_history.rs
│   ├── correction_history.rs
│   └── verification.rs
└── verification.rs
```

The financial time machine shall be supported through explicit temporal semantics.

### Bitemporal accounting example

Historical queries and temporal storage belong to ledger-services and database adapters.

The kernel shall define and validate the temporal facts necessary to make those queries reliable.

### 24\. Concurrency integrity contracts

```text
concurrency_contracts/
├── mod.rs
├── state_version.rs
├── expected_state.rs
├── preconditions.rs
├── read_dependencies.rs
├── write_effects.rs
├── conflict.rs
├── conflict_classification.rs
├── compare_and_swap.rs
├── fencing.rs
├── isolation_requirements.rs
├── serialisation_requirements.rs
├── snapshot_binding.rs
├── atomic_group.rs
├── stale_validation.rs
├── retry_equivalence.rs
├── concurrent_reversal.rs
├── concurrent_period_closure.rs
└── verification.rs
```

Ledger-core shall define which financial facts must remain valid until authoritative commit.

It shall not implement database locks, MVCC storage, thread scheduling or distributed locking.

### 24.1 Required concurrency guarantees

| Mechanism                 | Kernel responsibility                      |
| ------------------------- | ------------------------------------------ |
| MVCC                      | Snapshot-version requirements              |
| Optimistic concurrency    | Expected-state validation                  |
| Pessimistic locking       | Financial conditions requiring protection  |
| Serializable transactions | Required invariant-preserving execution    |
| Compare-and-swap          | Expected-version semantics                 |
| Fencing tokens            | Financial commit binding                   |
| Deadlock resolution       | Retry-equivalence requirements             |
| Atomic batch posting      | Indivisible effect-set definition          |
| Snapshot isolation        | Consistent financial snapshot requirements |

### 24.2 Concurrent period closure

Transaction A

Validates journal while period is open

Transaction B

Closes the accounting period

Authoritative commit boundary

Verify the applicable period state under the required concurrency mechanism

Posting committed before closure

Stale posting refused after closure

Independent Books should execute concurrently wherever their financial invariants permit.

A global ledger lock shall not be required by the kernel architecture.

### 25\. Persistence integrity contracts

```text
persistence_contracts/
├── mod.rs
├── immutable_record.rs
├── append_contract.rs
├── atomic_commit.rs
├── durability_requirements.rs
├── uniqueness_requirements.rs
├── sequence_requirements.rs
├── predecessor_requirements.rs
├── commit_receipt.rs
├── snapshot_contract.rs
├── history_completeness.rs
├── projection_consistency.rs
├── migration_requirements.rs
├── corruption_evidence.rs
└── verification.rs
```

The existing database adapter shall remain the persistence authority.

Ledger-core must not contain:

* SQL statements.

* SQLite connections.

* PostgreSQL connections.

* Database pools.

* Database migrations.

* Write-ahead-log implementations.

* Storage engines.

* Filesystem persistence.

SQLite, PostgreSQL and future supported databases shall satisfy the same applicable financial integrity contracts.

### 26\. Distributed financial integrity

```text
distributed_contracts/
├── mod.rs
├── authority_reference.rs
├── replica_reference.rs
├── ledger_identity.rs
├── partition_reference.rs
├── sequence_binding.rs
├── causal_evidence.rs
├── ordering_requirements.rs
├── fencing_requirements.rs
├── checkpoint_agreement.rs
├── conflicting_history.rs
├── finality_evidence.rs
├── replication/
│   ├── mod.rs
│   ├── segment_contract.rs
│   ├── completeness.rs
│   ├── predecessor_binding.rs
│   └── verification.rs
└── cross_ledger/
    ├── mod.rs
    ├── transaction_binding.rs
    ├── participant_reference.rs
    ├── effect_commitment.rs
    ├── outcome_evidence.rs
    ├── partial_commit.rs
    └── verification.rs
```

The kernel shall not implement Raft, Paxos, leader election, networking or consensus protocols.

It shall define financial correctness requirements that any approved distributed infrastructure must preserve.

### 26.1 Cross-ledger transactions

A cross-organisation financial workflow must distinguish between:

| Outcome             | Meaning                                                   |
| ------------------- | --------------------------------------------------------- |
| Proposed            | Financial effects not committed                           |
| Prepared            | Preconditions established under the coordination protocol |
| Partially committed | Some participant effects committed                        |
| Committed           | Required participant commitments verified                 |
| Aborted             | Workflow refused without falsely claiming success         |
| Compensated         | Explicit corrective financial effects recorded            |
| Indeterminate       | Insufficient evidence to establish the outcome            |

A distributed workflow shall never represent a partially committed financial transaction as fully committed.

### 27\. Offline financial integrity

```text
offline_contracts/
├── mod.rs
├── authority_model.rs
├── local_ledger_identity.rs
├── replica_identity.rs
├── device_reference.rs
├── delegated_authority_evidence.rs
├── local_sequence.rs
├── provisional_effect.rs
├── authoritative_effect.rs
├── origin_binding.rs
├── duplicate_equivalence.rs
├── conflict_classification.rs
├── history_segment.rs
├── reconciliation_evidence.rs
├── rejection_evidence.rs
├── recovery_evidence.rs
└── verification.rs
```

### 27.1 Offline deployment models

Independent offline Book

The local ledger is authoritative. Central infrastructure is not required for ordinary authorized posting.

Disconnected shared Book

The local replica operates under explicit delegated authority and synchronization rules.

The existing offline-sync platform shall retain synchronization, transport and conflict-resolution ownership.

The kernel shall define which financial histories and effects are valid under the applicable authority model.

A last-write-wins rule shall never silently replace authoritative financial postings.

### 28\. Financial security contracts

```text
security_contracts/
├── mod.rs
├── actor_reference.rs
├── authorisation_binding.rs
├── policy_binding.rs
├── approval_binding.rs
├── transaction_binding.rs
├── source_binding.rs
├── signature_evidence.rs
├── key_reference.rs
├── evidence_freshness.rs
├── scope_constraints.rs
├── replay_constraints.rs
├── disclosure_constraints.rs
├── integrity_requirements.rs
├── commit_requirements.rs
└── verification.rs
```

This module shall bind financial records to security evidence supplied by the appropriate authoritative components.

It shall not implement authentication, RBAC, ABAC, MFA, security policy management, encryption or key custody.

### 28.1 Security ownership

| Capability             | Ledger-core role                             |
| ---------------------- | -------------------------------------------- |
| Digital signatures     | Financial payload binding                    |
| Maker-checker approval | Exact approved transaction binding           |
| Multi-person approval  | Required evidence binding                    |
| Session revocation     | Commit precondition contract                 |
| Tenant isolation       | Financial scope validation                   |
| Key rotation           | Historical integrity-version compatibility   |
| Encryption at rest     | No implementation ownership                  |
| End-to-end encryption  | Preserve verifiable financial representation |
| Security audit         | Financial evidence references                |
| Replay protection      | Operation identity and payload equivalence   |

A valid signature does not automatically establish that a journal is balanced or authorised.

Similarly, a balanced journal does not automatically establish that the user has permission to post it.

### 29\. Reconciliation integrity

```text
reconciliation_contracts/
├── mod.rs
├── balance_evidence.rs
├── movement_evidence.rs
├── control_total.rs
├── subsidiary_reference.rs
├── control_account_reference.rs
├── discrepancy.rs
├── matching_evidence.rs
├── completeness.rs
├── intercompany_evidence.rs
├── projection_evidence.rs
├── history_comparison.rs
└── verification.rs
```

The existing `ledger-services` crate shall remain responsible for reading and reconciling ledger information.

Ledger-core shall provide reusable mathematical and integrity checks without implementing a competing reconciliation service.

### 30\. Recovery and resilience contracts

```text
recovery_contracts/
├── mod.rs
├── failure_classification.rs
├── recovery_boundary.rs
├── last_verified_state.rs
├── history_reconstruction.rs
├── replay_requirements.rs
├── replay_equivalence.rs
├── snapshot_verification.rs
├── backup_manifest_binding.rs
├── checkpoint_verification.rs
├── missing_history.rs
├── corrupted_history.rs
├── divergent_history.rs
├── restoration_requirements.rs
├── migration_verification.rs
└── activation_verification.rs
```

### 30.1 Required failure behaviour

| Failure             | Financial requirement                            |
| ------------------- | ------------------------------------------------ |
| Power outage        | No invalid reconstructed committed history       |
| Application crash   | Deterministic replay and verification            |
| Database corruption | Detect invalid financial records                 |
| Interrupted posting | Do not fabricate committed effects               |
| Storage exhaustion  | No incomplete authoritative financial record     |
| Memory exhaustion   | Controlled refusal without false validation      |
| Replication failure | Detect missing or conflicting history            |
| Failed migration    | Preserve financial meaning and commitments       |
| Invalid backup      | Refuse verified-restoration status               |
| Ransomware recovery | Verify restored history against trusted evidence |

Actual backup execution, disaster recovery, database repair, failover and infrastructure health management remain external responsibilities.

The kernel shall verify financial correctness before a recovered ledger is declared financially consistent.

### 31\. Interoperability and portability

```text
interoperability/
├── mod.rs
├── contract_version.rs
├── journal_representation.rs
├── transaction_representation.rs
├── portable_identity.rs
├── financial_manifest.rs
├── integrity_manifest.rs
├── evidence_bundle.rs
├── history_segment.rs
├── import_validation.rs
├── export_validation.rs
├── version_negotiation.rs
├── migration_equivalence.rs
└── verification.rs
```

Organisations shall be able to move financial history between supported Vimbai deployments without losing financial meaning, stable identifiers or integrity evidence.

Actual file import, OCR, external-system migration, API serialization and data transfer belong to their appropriate components.

Ledger-core shall validate the financial records produced by those components.

### 32\. Resource management

```text
resource_management/
├── mod.rs
├── budget.rs
├── budget_context.rs
├── consumption.rs
├── input_cost.rs
├── decimal_cost.rs
├── collection_cost.rs
├── validation_cost.rs
├── proof_cost.rs
├── canonicalisation_cost.rs
├── streaming_budget.rs
├── cancellation_contract.rs
├── exhaustion.rs
└── verification.rs
```

Vimbai shall avoid arbitrary hardcoded architectural limits while protecting devices and services from uncontrolled resource consumption.

| Resource              | Required approach                         |
| --------------------- | ----------------------------------------- |
| Journal lines         | Dynamic collections with explicit budgets |
| Monetary magnitude    | Exact arbitrary-precision representation  |
| Decimal scale         | Policy and resource-aware validation      |
| Financial dimensions  | Extensible representation                 |
| Historical records    | Incremental or streaming verification     |
| Integrity proofs      | Configurable verification budgets         |
| Concurrent operations | External resource-aware scheduling        |
| Memory                | Bounded working sets where practical      |

Resource exhaustion must produce an explicit incomplete or rejected result, never a successful validation.

### 33\. Performance

```text
performance/
├── mod.rs
├── incremental_validation.rs
├── streaming_validation.rs
├── incremental_totals.rs
├── streaming_commitments.rs
├── incremental_verification.rs
├── reusable_context.rs
├── batch_validation.rs
├── allocation_strategy.rs
├── deterministic_reduction.rs
└── cost_estimation.rs
```

Performance optimizations shall preserve exactly the same financial semantics as ordinary validation.

The kernel should support processing large histories incrementally without requiring the complete ledger to be loaded into memory.

It shall not implement materialized-view databases, cache servers, distributed schedulers or reporting query engines.

### 33.1 Deployment scalability

Offline mobile

Small working sets and incremental validation

Personal computer

Local Books and larger journal batches

Self-hosted organisation

Concurrent financial validation

Distributed infrastructure

Partitioned execution with common integrity contracts

Same authoritative financial invariants

Billions of transactions are an architectural scaling objective, not an established performance benchmark.

### 34\. Independent verification

```text
verification/
├── mod.rs
├── request.rs
├── report.rs
├── completeness.rs
├── assurance.rs
├── invariant_verifier.rs
├── journal_verifier.rs
├── transaction_verifier.rs
├── reversal_verifier.rs
├── balance_verifier.rs
├── temporal_verifier.rs
├── chain_verifier.rs
├── checkpoint_verifier.rs
├── proof_verifier.rs
├── snapshot_verifier.rs
├── recovery_verifier.rs
├── migration_verifier.rs
├── scope_verifier.rs
└── evidence_bundle_verifier.rs
```

The verification interfaces shall be usable independently of the Vimbai API server.

An independent verifier shall be able to consume an exported financial evidence bundle and evaluate its financial and cryptographic consistency.

It must clearly report which guarantees were verified and which could not be established.

For example, verifying a hash chain without an independently trusted checkpoint must not produce a claim that the entire history is authentic and complete.

### 35\. Compatibility and migration

```text
compatibility/
├── mod.rs
├── legacy_double_entry.rs
├── legacy_journal_line.rs
├── legacy_validation_report.rs
├── legacy_hash_chain.rs
├── legacy_reversal.rs
├── legacy_analytics.rs
├── amount_conversion.rs
├── response_compatibility.rs
├── historical_formats.rs
├── version_negotiation.rs
├── deprecation.rs
├── migration_requirements.rs
└── verification.rs
```

### 35.1 Migration principles

The existing implementation must be expanded without establishing a separate production ledger.

Legacy interfaces may remain temporarily available where required by existing consumers.

However:

* Legacy floating-point inputs must not silently enter authoritative posting paths.

* Legacy tolerance-based validation must not override exact validation.

* Historical incorrect analytics must not become authoritative financial results.

* Existing journal hashes must remain historically verifiable.

* Breaking changes must follow repository architectural approval requirements.

Compatibility wrappers shall delegate to authoritative implementations wherever financially appropriate.

### 36\. Diagnostics and observability contracts

```text
diagnostics/
├── mod.rs
├── error_codes.rs
├── severity.rs
├── invariant_reference.rs
├── validation_context.rs
├── redaction.rs
├── machine_readable.rs
├── remediation.rs
├── verification_summary.rs
├── resource_diagnostics.rs
└── performance_evidence.rs
```

The kernel shall produce structured diagnostic information without independently operating a telemetry service.

Diagnostics must not unnecessarily expose customer financial information, credentials, private keys or confidential journal metadata.

Proposed diagnostic identifiers include:

| Code                       | Meaning                                          |
| -------------------------- | ------------------------------------------------ |
| LEDGER-UNBALANCED          | Exact monetary imbalance                         |
| LEDGER-INVALID-LINE        | Invalid financial line                           |
| LEDGER-SCOPE-MISMATCH      | Inconsistent financial scope                     |
| LEDGER-PERIOD-CLOSED       | Posting violates period constraints              |
| LEDGER-STALE-CONTEXT       | Validation context no longer applicable          |
| LEDGER-HASH-MISMATCH       | Invalid integrity commitment                     |
| LEDGER-HISTORY-INCOMPLETE  | Missing financial history                        |
| LEDGER-REPLAY-CONFLICT     | Operation identity reused with different effects |
| LEDGER-RESOURCE-EXHAUSTED  | Validation budget exceeded                       |
| LEDGER-UNSUPPORTED-VERSION | Unsupported integrity contract                   |

These identifiers are proposed and must be reconciled with existing error conventions.

### 37\. Mandatory ledger invariants

The following proposed invariant catalogue shall govern authoritative financial validation.

| Identifier | Mandatory invariant                                               |
| ---------- | ----------------------------------------------------------------- |
| LC-001     | No unbalanced authoritative monetary journal                      |
| LC-002     | No floating-point authoritative monetary arithmetic               |
| LC-003     | No silent monetary precision loss                                 |
| LC-004     | No silent rounding                                                |
| LC-005     | No negative debit or credit in the conventional posting model     |
| LC-006     | No monetary line moving both sides                                |
| LC-007     | No invalid empty monetary movement                                |
| LC-008     | No duplicate authoritative validation engine                      |
| LC-009     | No competing monetary representation                              |
| LC-010     | No inconsistent financial scope                                   |
| LC-011     | No invalid account reference accepted as verified                 |
| LC-012     | No unauthorised historical mutation                               |
| LC-013     | No destructive financial correction                               |
| LC-014     | No reversal multiplicity mismatch                                 |
| LC-015     | No incorrect reversal amount                                      |
| LC-016     | No silent currency substitution                                   |
| LC-017     | No meaningless summation of unrelated currencies                  |
| LC-018     | No invalid allocation conservation                                |
| LC-019     | No unsupported financial policy represented as verified           |
| LC-020     | No incomplete validation represented as successful                |
| LC-021     | No stale financial context accepted outside commit rules          |
| LC-022     | No conflicting idempotency payload treated as an equivalent retry |
| LC-023     | No fabricated commit receipt                                      |
| LC-024     | No partial financial effect set represented as atomic             |
| LC-025     | No silent history discontinuity                                   |
| LC-026     | No invalid integrity commitment                                   |
| LC-027     | No silent cryptographic downgrade                                 |
| LC-028     | No untrusted checkpoint represented as independently trusted      |
| LC-029     | No incomplete history represented as complete                     |
| LC-030     | No unverified recovery represented as verified                    |
| LC-031     | No silent synchronization conflict acceptance                     |
| LC-032     | No partial distributed commit represented as final                |
| LC-033     | No historical canonicalization change without versioning          |
| LC-034     | No financial metadata mutation invalidating historical meaning    |
| LC-035     | No arbitrary architectural capacity limits                        |
| LC-036     | No uncontrolled resource consumption                              |
| LC-037     | No financial information leakage through diagnostics              |
| LC-038     | No first-party unsafe Rust                                        |
| LC-039     | No direct database dependency                                     |
| LC-040     | No dependency on accounting domains                               |
| LC-041     | No duplicate authentication or authorization engine               |
| LC-042     | No duplicate synchronization engine                               |
| LC-043     | No competing source of financial truth                            |
| LC-044     | No nondeterministic authoritative validation                      |
| LC-045     | No mandatory internet dependency                                  |
| LC-046     | No mandatory central-server dependency for pure validation        |
| LC-047     | No placeholder production implementation                          |
| LC-048     | No unapproved architectural dependency exception                  |
| LC-049     | No incompatible migration without verification                    |
| LC-050     | No unsupported production-readiness declaration                   |

### 38\. Testing architecture

```text
tests/
├── foundation.rs
├── exact_money.rs
├── double_entry.rs
├── compound_journals.rs
├── journal_integrity.rs
├── posting_contracts.rs
├── transaction_identity.rs
├── idempotency.rs
├── currency_integrity.rs
├── allocation_conservation.rs
├── dimensions.rs
├── accounting_constraints.rs
├── period_constraints.rs
├── balance_integrity.rs
├── exact_reversals.rs
├── adjustments.rs
├── canonicalisation.rs
├── hash_chains.rs
├── merkle_proofs.rs
├── checkpoints.rs
├── temporal_integrity.rs
├── concurrency_contracts.rs
├── persistence_contracts.rs
├── distributed_contracts.rs
├── offline_contracts.rs
├── security_contracts.rs
├── reconciliation_contracts.rs
├── recovery_contracts.rs
├── interoperability.rs
├── resource_exhaustion.rs
├── deterministic_execution.rs
├── compatibility.rs
├── property_tests.rs
├── regression_tests.rs
└── support/
    ├── mod.rs
    ├── fixtures.rs
    ├── journals.rs
    ├── amounts.rs
    ├── policies.rs
    ├── snapshots.rs
    ├── histories.rs
    ├── checkpoints.rs
    ├── generators.rs
    └── assertions.rs
```

### 38.1 Required adversarial tests

| Scenario                         | Expected behaviour                                                  |
| -------------------------------- | ------------------------------------------------------------------- |
| Extremely large monetary amounts | Exact validation within resource budgets                            |
| Tiny monetary amounts            | No silent rounding to zero                                          |
| Unbalanced compound journal      | Rejected                                                            |
| Duplicate reversal lines         | Exact multiplicity checked                                          |
| Modified approved journal        | Evidence binding fails                                              |
| Changed predecessor hash         | Integrity failure                                                   |
| Truncated history                | Detected against trusted checkpoint                                 |
| Entire history replacement       | Detected against independently trusted evidence                     |
| Invalid currency combination     | Rejected                                                            |
| Conflicting transaction identity | Rejected                                                            |
| Stale period snapshot            | Commit precondition failure                                         |
| Cross-Book journal               | Rejected unless an explicit supported coordination contract applies |
| Malformed proof                  | Safely rejected                                                     |
| Unsupported format version       | Explicit refusal                                                    |
| Excessive input size             | Controlled resource-budget failure                                  |
| Historical format migration      | Original financial meaning preserved                                |

### 38.2 Verification responsibilities across the repository

Some tests cannot be meaningfully executed inside a pure kernel.

| Test                            | Responsible component                          |
| ------------------------------- | ---------------------------------------------- |
| Exact accounting property tests | Ledger-core                                    |
| Monetary representation tests   | Common                                         |
| Database race conditions        | Database adapters                              |
| Deadlock recovery               | Database adapters                              |
| Power-loss durability           | Persistence integration suites                 |
| Authorization bypass            | Security and application                       |
| Tenant isolation                | Tenancy and application                        |
| Network partitions              | Distributed and synchronization infrastructure |
| Offline device recovery         | Local runtime and offline-sync                 |
| Backup restoration              | Backup and persistence components              |
| Complete accounting workflows   | Application integration suites                 |
| Regulatory conformance          | Accounting domains                             |
| Cryptographic financial proofs  | Ledger-core and approved providers             |

### 38.3 Verification checklist

The checklist below represents acceptance evidence still to be established for this comprehensive design, not a claim that existing tests are absent.

### Ledger qualification

### 0/25

Financial correctness

Exact monetary arithmetic

Double-entry property tests

Compound journal conservation

Currency and rounding integrity

Exact reversal multiplicity

Accounting constraint validation

Integrity and verification

Canonical encoding determinism

Historical hash compatibility

Trusted checkpoint verification

Merkle inclusion and consistency

History replacement detection

Independent evidence verification

Integration contracts

SQLite conformance

PostgreSQL conformance

Concurrent period closure

Idempotency and replay

Security evidence binding

Offline history reconciliation

Distributed outcome verification

Resilience and qualification

Crash and power-loss integration tests

Corruption and restoration tests

Schema migration verification

Fuzz and resource exhaustion tests

Performance and endurance tests

Complete accounting workflow verification

 Copy verification status

### 39\. Benchmark architecture

```text
benches/
├── exact_validation.rs
├── compound_journals.rs
├── large_amounts.rs
├── reversal_matching.rs
├── canonicalisation.rs
├── hash_chain.rs
├── merkle_construction.rs
├── proof_verification.rs
├── streaming_history.rs
├── batch_validation.rs
└── resource_consumption.rs
```

Benchmarks shall measure validation throughput, memory consumption, computational cost, commitment generation and history-verification performance.

Benchmark workloads shall be configurable rather than embedded as architectural limits.

No throughput or latency guarantee shall be published without reproducible measurements on declared hardware.

### 40\. Examples

```text
examples/
├── validate_journal.rs
├── validate_compound_journal.rs
├── verify_exact_reversal.rs
├── verify_journal_history.rs
├── verify_checkpoint.rs
├── verify_financial_snapshot.rs
└── verify_portable_evidence.rs
```

Examples shall demonstrate the published kernel interfaces without introducing alternative production implementations.

### 41\. Public API design

The following is an illustrative target interface, not a claim that these types or functions currently exist.

```rust
pub fn validate_posting(
    intent: &PostingIntent,
    context: &ValidationContext,
    budget: &ResourceBudget,
) -> Result<ValidatedPosting, LedgerError>;

pub fn verify_history(
    history: impl Iterator<Item = JournalRecord>,
    reference: &TrustedHistoryReference,
    budget: &ResourceBudget,
) -> Result<VerificationReport, LedgerError>;

pub fn verify_exact_reversal(
    original: &JournalRecord,
    reversal: &JournalRecord,
    context: &ReversalContext,
) -> Result<ReversalVerification, LedgerError>;
```

Final names and signatures must be reconciled with the existing interfaces before implementation.

The repository already reserves definitions of `validate_lines`, `validate_money_lines`, `compute_entry_hash` and `check_reversal` to ledger-core.

Those existing authority protections shall be preserved.

### 42\. Repository integration requirements

### 42.1 Ledger-services

The existing crate contains:

```text
ledger-services/src/
├── lib.rs
├── accounts.rs
├── control_account.rs
├── double_entry.rs
├── integrity.rs
└── state_machine.rs
```

It shall consume authoritative kernel validation and verification.

It shall retain ledger reading, account-related services, control-account reconciliation and existing document lifecycle responsibilities.

Its existing database dependency exception must not be extended to ledger-core.

### 42.2 Accounting domain

Existing financial modules shall submit proposed financial effects to the authoritative posting path.

This includes accruals, cashbook, expenses, depreciation, opening balances, subsidiary journals, foreign exchange, intercompany accounting, fund accounting, payroll, tax and other applicable modules.

No accounting module shall independently decide whether an authoritative journal balances using competing validation logic.

### 42.3 Database adapters

SQLite and PostgreSQL implementations shall enforce:

* Atomic financial commits.

* Durable transaction identity.

* Immutable posted history.

* Authoritative predecessor selection.

* Concurrent period protection.

* Commit-time state validation.

* Durable financial evidence.

* Verified recovery.

These are integration requirements, not instructions to move database implementations into ledger-core.

### 42.4 Security and access control

Existing identity, RBAC, ABAC, tenancy and security components shall provide authoritative security context.

The kernel shall bind financial effects to the required evidence without attempting to authenticate users itself.

### 42.5 Offline-sync

The existing synchronization platform shall use ledger-core validation and integrity contracts when importing or reconciling financial history.

Invalid financial histories shall not become authoritative merely because synchronization succeeded at the transport level.

### 42.6 Vimbai Intelligence

Financial intelligence capabilities may consume kernel validation results and integrity evidence.

Deterministic anomaly detection, advanced financial analysis and AI-assisted interpretation shall remain outside ledger-core unless a particular check is an essential financial invariant.

Intelligence must never bypass authoritative financial validation.

### 42.7 Multimodal and OCR+

Financial information extracted from documents, photographs, scanned books, audio or other sources shall remain untrusted financial input until validated through the established accounting and ledger posting paths.

The ledger kernel shall not implement OCR or multimodal processing.

### 42.8 Monetization

Baseline ledger correctness, financial integrity and security must not be weakened according to subscription tier.

Monetization shall control access to applicable commercial capabilities outside the financial integrity kernel.

### 43\. Enterprise requirements traceability

This table maps the comprehensive ledger objectives discussed earlier to the correct architectural owner.

| Enterprise requirement          | Ledger-core contribution        | Other authority                      |
| ------------------------------- | ------------------------------- | ------------------------------------ |
| Advanced accounting             | Financial invariants            | Accounting                           |
| Arbitrary precision             | Exact validation                | Common                               |
| Multi-currency                  | Currency integrity              | Accounting                           |
| Financial time machine          | Temporal semantics              | Ledger-services and database         |
| Advanced concurrency            | State preconditions             | Database                             |
| Distributed ledger              | Financial consistency contracts | Distributed infrastructure           |
| Offline-first                   | Financial authority contracts   | Offline-sync and runtime             |
| End-to-end security             | Evidence binding                | Security and identity                |
| Cryptographic integrity         | Commitments and verification    | Approved cryptographic providers     |
| Independent verification        | Pure financial verifier         | External verification tooling        |
| Extreme resilience              | Recovery verification           | Infrastructure and persistence       |
| Scalability                     | Resource-aware algorithms       | Deployment infrastructure            |
| High performance                | Efficient pure validation       | Database and execution layers        |
| Consolidation                   | Effect integrity                | Accounting                           |
| Regulatory extensibility        | Policy constraint binding       | Accounting and compliance            |
| Multi-organisation sovereignty  | Scope integrity                 | Tenancy and infrastructure           |
| Intelligent financial integrity | Deterministic invariants        | Intelligence and analytics           |
| Observability                   | Structured diagnostics          | Runtime telemetry                    |
| Interoperability                | Portable financial verification | Wire and integration adapters        |
| Data confidentiality            | Evidence minimization           | Security and cryptographic providers |

This separation allows Vimbai to become more powerful without making the ledger kernel responsible for the entire application.

### 44\. Dependency rules

The existing R2 dependency rule shall remain authoritative.

### Ledger-core dependency boundaries

Common

Permitted

Approved kernel dependencies without cycles

Permitted

Database adapters

Prohibited

Accounting domains

Prohibited

Identity, RBAC and ABAC

Prohibited

Security domain

Prohibited

Offline-sync platform

Prohibited

Application and API server

Prohibited

The existing repository enforcement mechanism shall continue to be used:

```bash
cargo run -p xtask -- boundaries
```

No new dependency exception shall be introduced simply to make implementation easier.

### 45\. Per-file design documentation standard

Every proposed source file shall receive a corresponding detailed design contract before implementation.

The documentation shall be placed within the repository's established canonical documentation hierarchy after inspecting its current indexing conventions.

A per-file contract shall contain:

| Section             | Required content                             |
| ------------------- | -------------------------------------------- |
| Identity            | Exact source path and component ownership    |
| Purpose             | Why the file exists                          |
| Status              | Existing, proposed, incomplete or verified   |
| Scope               | Responsibilities and exclusions              |
| Dependencies        | Approved dependencies and prerequisites      |
| Inputs              | Types, semantics and validation requirements |
| Outputs             | Exact result and evidence contracts          |
| Invariants          | Applicable mandatory guarantees              |
| Algorithms          | Deterministic processing requirements        |
| Error handling      | Failure classifications                      |
| Security            | Trust and disclosure boundaries              |
| Concurrency         | State and consistency requirements           |
| Resource management | Memory and computational behaviour           |
| Compatibility       | Historical interfaces and migration          |
| Integration         | Known callers and consumers                  |
| Testing             | Unit, property and integration requirements  |
| Acceptance criteria | Executable completion conditions             |
| Freeze criteria     | Conditions for design stabilization          |

The design must not be frozen merely because a directory tree has been written.

### 46\. Implementation order

Implementation shall follow dependency-first development.

0

Phase 0

Repository reconciliation

Complete source inspection, roadmap alignment, ADR review and work ownership.

1

Phase 1

Existing correctness defects

Exact validation, legacy float paths, reversal multiplicity and analytics defects.

2

Phase 2

Foundation and financial model

Types, exact results, identifiers, scope and error contracts.

3

Phase 3

Financial invariants

Journal validation, monetary conservation, currencies and dimensions.

4

Phase 4

Posting and transaction contracts

Validated effects, identity, idempotency and commit preconditions.

5

Phase 5

Accounting constraints

Periods, balances, policy binding, corrections and temporal integrity.

6

Phase 6

Cryptographic integrity

Canonicalization, versioned commitments, checkpoints and verification.

7

Phase 7

Concurrency and persistence contracts

State versions, atomic effects, fencing and backend conformance.

8

Phase 8

Security and offline integration

Evidence binding, offline authority and synchronization integrity.

9

Phase 9

Recovery and interoperability

History reconstruction, portable evidence and migration verification.

10

Phase 10

Advanced distributed integrity

Cross-ledger outcomes, replication proofs and finality contracts.

11

Phase 11

Performance and qualification

Streaming validation, adversarial testing, benchmarks and independent review.

These phases are proposed dependency ordering. Their eligibility must be reconciled with the existing repository roadmap before implementation.

### 47\. Acceptance and production qualification

The expanded ledger-core shall not be declared production-ready until applicable requirements have been demonstrated through executable evidence.

Required qualification includes:

* Every authoritative monetary path uses exact amounts.

* Every journal validation path delegates to one authoritative engine.

* All existing and new financial invariants pass.

* Legacy financial calculation defects are resolved.

* Historical integrity formats remain verifiable.

* Reversal validation preserves exact line multiplicity.

* Resource exhaustion produces safe outcomes.

* Database integrations satisfy the kernel contracts.

* Offline integrations preserve financial correctness.

* Security evidence cannot be reused for modified financial effects.

* Recovery verification detects inconsistent history.

* Dependency boundaries pass.

* Required repository CI checks pass.

* Applicable independent reviews are completed.

The kernel must be independently testable without a database, network connection or running Vimbai server.

### 48\. Non-negotiable architectural exclusions

The following shall not be independently implemented within ledger-core:

| Excluded component                 | Reason                                             |
| ---------------------------------- | -------------------------------------------------- |
| Database engine                    | Existing database adapter authority                |
| Account management service         | Existing ledger-services and accounting authority  |
| Financial reporting engine         | Existing reporting and accounting responsibilities |
| General financial analytics engine | Appropriate calculations and domain ownership      |
| Authentication engine              | Identity authority                                 |
| RBAC engine                        | Existing RBAC authority                            |
| ABAC engine                        | Existing ABAC authority                            |
| Security policy engine             | Security domain authority                          |
| Key-management system              | Appropriate cryptographic providers                |
| Distributed consensus engine       | Infrastructure responsibility                      |
| Synchronization engine             | Offline-sync authority                             |
| Backup execution engine            | Persistence and recovery infrastructure            |
| Payment processing                 | Outside financial posting integrity                |
| OCR engine                         | Multimodal and OCR+ responsibility                 |
| AI engine                          | Intelligence responsibility                        |
| Subscription management            | Monetization responsibility                        |
| HTTP server                        | Application responsibility                         |
| User interface                     | Client application responsibility                  |

### 49\. Repository verification status

The following distinguishes the repository evidence obtained from the proposed design.

| Inspection area                           | Status                                |
| ----------------------------------------- | ------------------------------------- |
| Pinned repository commit                  | Verified                              |
| Existing ledger-core directory            | Verified                              |
| Existing ledger-services directory        | Verified                              |
| Existing accounting directory             | Verified                              |
| Existing offline-sync directory           | Verified                              |
| Ledger-core source files                  | Retrieved and substantially inspected |
| Exact monetary validation                 | Inspected                             |
| Hash-chain implementation                 | Inspected                             |
| Reversal implementation                   | Inspected                             |
| Analytics defects                         | Identified                            |
| Ledger-services interfaces                | Partially inspected                   |
| Dependency rules                          | Inspected                             |
| Money contract                            | Retrieved                             |
| AGENTS.md                                 | Partially inspected                   |
| Existing database integration tests       | Previously inspected                  |
| Complete architectural decision inventory | Outstanding                           |
| Complete roadmap reconciliation           | Outstanding                           |
| Every affected caller                     | Outstanding                           |
| All open PRs and work claims              | Outstanding                           |
| Per-file design contracts                 | Outstanding                           |
| Independent executable verification       | Outstanding                           |

The repository's existing dependency rules were particularly important in correcting the broader enterprise ledger proposal. They establish that ledger-core is the pure posting authority, rather than the owner of every ledger-related service.

### 50\. Final architectural specification

Vimbai's ledger-core shall become a:

> Pure, deterministic, exact, resource-aware, database-independent, cryptographically verifiable financial integrity kernel capable of validating financial effects across offline, self-hosted, enterprise and distributed deployments without duplicating the responsibilities of other authoritative components.

Its central responsibility is to determine whether a proposed financial effect or historical financial record satisfies the applicable ledger integrity requirements.

Other Vimbai components shall determine who may perform the operation, how it is persisted, how it is replicated, how it is reported and how infrastructure failures are handled.

There shall be one authoritative financial integrity kernel, not a separate V2 ledger.

### Document readiness

This is a comprehensive crate-level design draft covering the enterprise ledger requirements discussed throughout this conversation, while preserving the repository's established architectural boundaries.

I read the actual repository and used its existing source, directory inventories, dependency rules and monetary contract. However, some retrieved content was truncated, and the complete architectural decision inventory, roadmap, work claims and all affected call chains have not yet been inspected.

The proposed directories, filenames, interfaces and invariant identifiers are design decisions, not claims that those files currently exist. They require reconciliation before individual file contracts are frozen.

No repository files have been modified, no implementation tests were executed in this turn, and no pull request has been created. Under the repository's `AGENTS.md`, this document remains unclaimed design preparation rather than an approved D4 implementation specification.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns numeric validity and immutable ledger rules.

# Does not own

This file does not own durable journal effects, external payments or unrelated scope grants.

# Invariants

Observed pinned source `rust/crates/kernel/ledger-core/src/analytics.rs:297` (`pub fn analyze_general_ledger(request: &Value) -> Value {`): Ledger Core exposes a general-ledger analytics calculation separately from other kernel functions.

**Revision 99: qualified history, portability and backend acceptance.** Preserve original operation and effect IDs, exact source scope, recorded position and business-effective date across correction, replication, migration and restore. A compatibility report, local save, transport acceptance, matched total or valid artifact proves only its declared observation. Every stronger claim lists complete mandatory checks, actual owner bindings and qualifying coverage.

**Implementation order:** pure correction and bitemporal predicates, independent offline/distributed and authority bindings, reconciliation/portable evidence, staged recovery, then qualified verification and cost/cancellation contracts. Stable opaque owner references and typed outcomes cross the kernel; adapters keep restore, synchronisation, durability and activation execution. Keep compatibility adapters readable, especially approximate analytics, and never let them serve as exact evidence for a protected write.

**Acceptance harness:** the planned `tests/` files are test design companions, not executable tests. Implement deterministic pure cases separately from adapter-profile restart and concurrency cases. Require observable, exact readback from the specified backend before a durability or activation claim. A skipped precondition, killed process, missing provider or retained cache is not a passing safety test. Do not modify active storage as part of pure fixture setup.

**Revision 98: exact validation does not prove a durable posting.** Keep the kernel pure and store-free. Bind each validated intent to the original scoped operation, immutable source edition, complete effect set and exact state versions. Accounting supplies applicable treatment; Common supplies exact numeric and identity primitives; owner access and policy decisions are inputs. The adapter alone supplies observed atomic persistence, actual isolation and verified durable receipt. Ledger Services resolves lost replies on the original operation, never through a new posting.

**Implementation order:** typed foundation/model and exact predicates, complete journal and transaction intent, currency/dimension/accounting and fiscal constraints, then state-dependent concurrency and persistence contracts, then balance readback. Qualify a concrete adapter with restart, concurrent-close and reversal races before using it for protected operations. Preserve legacy float validation and reversal interfaces as compatibility outputs only; do not derive authoritative values from their display totals. A match in amounts, a passed internal predicate or a success response cannot satisfy another owner's proof obligation.

**Migration gate:** retain immutable originals, exact amount and scope, correction links, scoped operation mapping and recorded/effective dates. Compare existing and intended postconditions against independently read state under an explicitly allowed cut. No replacement kernel or backend-specific runtime dependency is introduced.

Revision 46 source observation at 2187ba166dcc (blob 4bea505c8c096a97584d41667e71b28d9d6495eb): Kernel contains exact validation, hash chain and reversal modules.
Proposed protected behavior: Protected validation operates on exact scoped lines; qualified storage independently proves durable append.

Reconciliation rule: Distinguish pure analytics result and its input cut from an independently observed journal record; a result envelope cannot establish persisted journal state.

# Integration

```text
verified scoped authority evidence
   ↓
numeric validity and immutable ledger rules
   ↓
authorized effect and evidence owners
```

# Scalability

No semantic limit is imposed on eligible scopes, grants or evidence history. Apply bounded work budgets.

# Determinism

Pin immutable revisions and deterministic decision inputs.

# Resource safety

Use bounded Safe Rust work; never log credentials or wait on remote dependencies under write locks.

# Errors

Distinguish denied, incomplete, stale, unavailable and unknown effect.

# Serialization

Keep exact decimal text, currency, input digest, cut and durable effect proof distinct; compatibility values cannot qualify as exact.

# Testing

File-specific proposed acceptance (NotRun): Compute mock general-ledger summary from supplied rows with no durability receipts; return calculation result and no commit qualification.

**Revision 99 proposed acceptance register.** Existing tests are regression evidence; these scenarios are NotRun.

- **LC99-01 (NotRun).** Given: Three-line original includes two USD 25 debits. Candidate correction replaces them with one USD 50 mirror line. Expected: Amounts match but exact reversal predicate rejects different multiplicity; preserve the original and never repurpose its ID.

- **LC99-02 (NotRun).** Given: A correction effective February 28 is recorded March 5. A query asks for February 28 as known then, followed by February effective with a March cut. Expected: First retains original facts; qualifying March-cut view includes the linked correction without rewriting earlier provenance.

- **LC99-03 (NotRun).** Given: Two replicas report position 80 from different epochs, and one inter-Book participant cannot supply its commit receipt. Expected: Positions are incomparable and the grouped outcome is limited/unknown, not atomic success or global abort.

- **LC99-04 (NotRun).** Given: An offline record is restored onto a replacement device and its earlier upload had a transport acknowledgement; prior device authority is stale. Expected: Preserve the original pending intent with no authoritative posting or writer authority; re-evaluate current rights before remote access.

- **LC99-05 (NotRun).** Given: An approval is valid for revision A, but protected posting carries revision B, and one linked Book is restricted. Expected: Refuse the changed input and suppress restricted references in diagnostics; approval or integrity evidence alone cannot establish durable effect.

- **LC99-06 (NotRun).** Given: Control and subsidiary figures both equal USD 120, but an expected supplier identity was substituted. Expected: Keep zero residual and expose mismatch/unknown coverage separately. No reconciled grade until the exact membership reconciles.

- **LC99-07 (NotRun).** Given: Staged restore retains counts and balances but one restored obligation has the wrong original account endpoint. Expected: Fail restore equivalence. Existing serving generation stays active; no local proof can authorize activation.

- **LC99-08 (NotRun).** Given: Portable record decodes to USD 123456789012345678901.550001, but its mapped scope or original journal link differs. Expected: Exact amount round-trips; migration equivalence fails and no live import is approved from parse success.

- **LC99-09 (NotRun).** Given: Execution exhausts budget after checking two of three required batches; the first two predicates pass. Expected: Return complete prefix and typed partial coverage with remaining checks NotRun. Equivalent resumption cannot omit the third batch.

- **LC99-10 (NotRun).** Given: One integrity check and all visible amounts pass, but a required owner posting receipt and one expected interval are missing. Expected: No whole-history or committed grade; keep narrow pass, missing receipt and incomplete intervals independent.

- **LC99-11 (NotRun).** Given: Legacy analytics returns equal sides for a set of caller-provided entry amounts, while independently supplied canonical lines disagree. Expected: Maintain the legacy response for compatibility only. Qualified Core exact view rejects imbalance and is not overwritten by a convenience calculation.

- **LC99-12 (NotRun).** Given: A reconciliation diagnostic lacks authorization to show a linked third party and no durable corrective action exists. Expected: Record safe limited reason and do not disclose the party or execute or claim a correction.

- **LC99-13 (NotRun).** Given: A harness can independently run pure exact predicate fixtures, but the durability backend for restart tests is unavailable. Expected: Report pure results separately; backend cases are NotRun and neither backend readiness nor durability is inferred.

**Revision 98 proposed acceptance register.** Existing tests are regression evidence; these scenarios are NotRun.

- **LC98-01 (NotRun).** Given: Two Books use display account code 1000 and the same external transaction reference, but the durable IDs and owners differ. Expected: Reject the wrong-scope reference. Trace alias and receipt ID must not substitute for original operation identity.

- **LC98-02 (NotRun).** Given: Debit 123456789012345678901.550001 and credit 123456789012345678901.550002 have the same rounded display. A second fixture has a line with nonzero debit and credit. Expected: Exact validation rejects the residual of 0.000001. The malformed fixture reports structure and must not certify full totals.

- **LC98-03 (NotRun).** Given: An original has two identical USD 25 debit lines for A and one USD 50 credit line for B. Proposed reversal uses one USD 50 credit in A instead of two USD 25 credits. Expected: Reject the line-multiplicity mismatch despite matching aggregate effects; leave original immutable.

- **LC98-04 (NotRun).** Given: An adapter commits an effect set atomically but the reply is lost; retry uses original operation and then a changed payload under the same ID. Expected: Resolve the first using the same durable receipt and no extra journal. Reject changed payload; unknown outcome never triggers a new identity.

- **LC98-05 (NotRun).** Given: A debit USD 20 equals a credit EUR 20 numerically, with no approved valuation basis. In another fixture the conversion rate is absent. Expected: Neither qualifies as balanced without supported currency-group evidence; missing rate never defaults to one.

- **LC98-06 (NotRun).** Given: Amounts balance but the Book requires project dimension and owner policy revision for this effect. The requested line supplies only a similarly named dimension from another scope. Expected: Reject protected intent as wrong-scope/missing evidence; draft can retain unresolved original input.

- **LC98-07 (NotRun).** Given: Posting is validated at period version 8. Close commits version 9 before the posting reaches the compare-and-set boundary. Expected: Reject stale posting; do not move it to another period automatically. In the opposite ordering, closing uses the new committed cut.

- **LC98-08 (NotRun).** Given: Two technically comparable balances both show USD 30 in movements, one with observed zero opening and one with unavailable opening. Expected: First can close to USD 30 if coverage holds; second is unknown, not USD 30. A filtered imbalance does not qualify as a ledger-wide break.

- **LC98-09 (NotRun).** Given: Two writers prepare the same full reversal against the same original and both validations locally pass. Expected: Exactly one durable reversal is accepted for that scope. Winner is proven by independent adapter readback; losing or unknown attempt cannot rewrite the original.

- **LC98-10 (NotRun).** Given: The writer stops between staging a journal header and atomic commit. Backend restart reveals receipts only for a different original operation. Expected: Do not report committed and do not leak a partial canonical header. Recheck the original operation; if evidence remains inconclusive keep Unknown.

Proposed acceptance IDs ML06, ML07, ML08, ML09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

---

## Revision 46: protected exact-money posting lifecycle

**Representation.** Protected amounts use signed plain base-ten decimal strings and explicit currency/unit identifiers; absence, malformed, withheld and zero remain separate. Normalize leading/trailing padding and negative zero for canonical numerical identity; retain declared scale and original evidence separately when it matters. The current six-place client/store path is a compatibility boundary, not a universal money limit. A version unable to represent a nonzero extra fractional digit rejects or exposes unsupported read-only detail; never silently rounds. Approved quantization is explicit (unit, mode, version, boundary, residual rule). Bind local currency catalogue and Book functional currency revision. FX quotes identify base, counter, exact directional rate and source cut; currency conversion is never implicit. Preserve transaction and functional values.

**Admission and commit.** A journal draft carries scoped original operation ID, account/period revisions, exact debit and credit vectors, classification and currency/quote evidence. Accounting owns recognition. Ledger Core validates exact equality under the declared balancing basis and immutable reversal rules. Verify current membership, policy and period fence inside the authorized owner commit. Effect, canonical digest, sequence, chain predecessor and owner receipt commit together or remain unqualified. After uncertain response, look up the original scoped ID. Same digest replays prior authorized proof; changed digest conflicts. Offline draft/transport acknowledgement cannot qualify Posted. On scope switch discard delayed read results even if the original response was successful.

**Readback and correction.** Exact authorized readback binds currency, posted cut and durable receipt. A chain digest alone cannot certify coverage without trusted bounds and continuity. Reversal references and mirrors original exact committed legs; any replacement uses independent proof and does not rewrite history. Closed period never silently reopens for a late adjustment. Qualified report and migration compare scoped record/line coverage plus receipts, not totals alone. Existing legacy finite-scale and compatibility readers remain available on their own interfaces. ML01–ML13 are proposed acceptance cases.

---

## Reconciled requirements

This design has a second half: [RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md). Read both before implementing. This file governs scope, file paths and module layout; the second half adds requirements, interfaces and acceptance cases. A binding ADR outranks both. Where the two halves disagree and no ADR settles it, record the conflict and stop.


---

## How the two halves fit together

Compared on 2026-12-26. This section settles where this design and [RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md) differ. Read it
first: where it speaks, it governs both. The fifty rules LC-001 to LC-050 and the proposed interface in section 41 are the same in both.

### File layout

The two layouts are now one. This design's trees name 634 Rust files. Forty-six of them would repeat a job another file already does,
which LC-008 forbids, and one needed file was missing. The result is the 589 Rust files of section 88.44 in the other half.

**Add** `src/posting/commitment_plan.rs` ([specification](src/posting/commitment_plan.rs.md)): what to write and what must still be true when it
is written. It sits between the validated intent and the receipt.

**Do not create** the files on the left. Every requirement written for one applies to the file on the right, so nothing is lost. All paths
are under `src/`.

| Do not create | Its requirements belong to |
| --- | --- |
| `balance_integrity/conservation.rs` | `monetary/conservation.rs` |
| `compatibility/historical_formats.rs` | `canonicalisation/historical_formats.rs` |
| `compatibility/legacy_hash_chain.rs` | `integrity/hash_chains/legacy.rs` |
| `compatibility/version_negotiation.rs` | `interoperability/version_negotiation.rs` |
| `concurrency_contracts/atomic_group.rs` | `transaction/atomic_group.rs` |
| `foundation/limits.rs` | `resource_management/budget.rs` |
| `interoperability/history_segment.rs` | `distributed_contracts/replication/segment_contract.rs` |
| `interoperability/migration_equivalence.rs` | `compatibility/verification.rs` |
| `invariants/conservation/monetary.rs` | `monetary/conservation.rs` |
| `invariants/double_entry/exact_totals.rs` | `monetary/exact_totals.rs` |
| `invariants/history/continuity.rs` | `integrity/history/continuity.rs` |
| `invariants/history/correction_linkage.rs` | `corrections/original_binding.rs` |
| `journal/entry.rs` | `model/entry.rs` |
| `journal/line.rs` | `model/line.rs` |
| `monetary/rounding/conservation.rs` | `monetary/conservation.rs` |
| `offline_contracts/duplicate_equivalence.rs` | `transaction/idempotency/duplicate_equivalence.rs` |
| `offline_contracts/history_segment.rs` | `distributed_contracts/replication/segment_contract.rs` |
| `offline_contracts/local_ledger_identity.rs` | `distributed_contracts/ledger_identity.rs` |
| `offline_contracts/replica_identity.rs` | `distributed_contracts/replica_reference.rs` |
| `performance/incremental_totals.rs` | `monetary/exact_totals.rs` |
| `performance/streaming_validation.rs` | `performance/incremental_validation.rs` |
| `persistence_contracts/commit_receipt.rs` | `transaction/receipt.rs` |
| `posting/batch/dependencies.rs` | `transaction/dependencies.rs` |
| `posting/batch/effect_set.rs` | `posting/effect_set.rs` |
| `posting/context.rs` | `validation/context.rs` |
| `posting/receipt_contract.rs` | `transaction/receipt.rs` |
| `posting/verification/receipt_binding.rs` | `transaction/verification/outcome.rs` |
| `reconciliation_contracts/control_total.rs` | `balance_integrity/control_totals.rs` |
| `recovery_contracts/checkpoint_verification.rs` | `integrity/checkpoints/verification.rs` |
| `recovery_contracts/migration_verification.rs` | `compatibility/verification.rs` |
| `transaction/effect.rs` | `posting/effect.rs` |
| `transaction/intent.rs` | `posting/intent.rs` |
| `validation/financial/double_entry.rs` | `invariants/double_entry/balance.rs` |
| `verification/balance_verifier.rs` | `balance_integrity/verification.rs` |
| `verification/chain_verifier.rs` | `integrity/hash_chains/verification.rs` |
| `verification/checkpoint_verifier.rs` | `integrity/checkpoints/verification.rs` |
| `verification/invariant_verifier.rs` | `invariants/composition.rs` |
| `verification/journal_verifier.rs` | `journal/verification.rs` |
| `verification/migration_verifier.rs` | `compatibility/verification.rs` |
| `verification/proof_verifier.rs` | `integrity/proofs/verification.rs` |
| `verification/recovery_verifier.rs` | `recovery_contracts/activation_verification.rs` |
| `verification/reversal_verifier.rs` | `corrections/reversal/verification.rs` |
| `verification/scope_verifier.rs` | `invariants/scope/cross_scope.rs` |
| `verification/snapshot_verifier.rs` | `persistence_contracts/snapshot_contract.rs` |
| `verification/temporal_verifier.rs` | `temporal/verification.rs` |
| `verification/transaction_verifier.rs` | `transaction/verification/transaction.rs` |

Supporting documents and data sit in `docs/specifications`, `docs/assurance`, `docs/conformance` and `test_vectors`.
`src/double_entry.rs`, `src/hash_chain.rs`, `src/reversal.rs` and `src/analytics.rs` exist today. They stay as thin callers of the new
modules until every user has moved.

### Decisions

| Question | Decision |
| --- | --- |
| Partial reversals | Section 20.1 allows them under an accounting policy. The other half treats them as unsupported until a policy and a storage change are approved. **The stricter rule holds**: `partial_reversal.rs` returns "unsupported". One entry has at most one reversal (ADR-002) |
| Decimal places | `Money` has no fixed scale inside the kernel. The journal and client contract stays at six places. A posting with a nonzero digit beyond that is refused, never rounded. The old ten-place comparison is for reading history only |
| Specialist packages | Section 44 waited for approval. [ADR-019](../../../../docs/decisions/ADR-019-specialist-common-crates.md) gives it: this crate may use `crates/common` and the specialist crates |
| Budgets | Every check takes the caller's work budget, including reversal checks, whose section 41 signature lacks one. Running out is never a pass (LC-020) |
| Receipts | Only a saved transaction gives a receipt. A validated intent and a commitment plan are not receipts, and none of the three types can be used as another |
| What a verified chain means | The entries supplied are linked and unchanged. Whether any are missing needs a trusted checkpoint |
| Build order | The phases in section 46 are themes. For the order of files use section 88.58 of the other half: each of its waves needs only earlier waves. The two differ in 35 places, for example `validation` needs `period_constraints`, and the waves are right |
| SHA-256 | Use Common's. Common chooses the reviewed implementation behind it (OVL-088) |
| `src/analytics.rs` | Reports do not belong in the kernel. No Rust crate calls it today. Move each function to its owner once users of the compiled library are checked; until then leave it alone |
| Error names | Provisional until the crate's public interface is approved |

### What today's code does, checked against the design

- New postings are checked by `validate_exact_lines`. The float version, `validate_lines`, is called only by tests.
- Accounting already refuses a seventh nonzero decimal place before posting.
- `check_exact_reversal` matches account, debit and credit line by line. The database confirms the Book. It does not compare currency,
  dimensions or the original's identity, which the new `corrections/reversal` files must.
- An entry's hash covers its id, date, description, reference, source, status, lines and the entry it reverses. It does not cover the Book,
  currency, dimensions or recording time.
- `legacy_payload` reads a damaged old amount as zero. The replacement must report damage.
- `Money::allocate`, in Common, could loop for ever. Fixed on 2026-12-26. See the same section of [COMMON-DESIGN.md](../../common/COMMON-DESIGN.md).

### Specifications

Every Rust file above has a specification. Sixty-six had none. Seven pages now cover them, six of which cover a whole module, as
`AGENTS.md` section 16 allows: [canonicalisation](src/canonicalisation/mod.rs.md), [integrity](src/integrity/mod.rs.md),
[merkle](src/integrity/merkle/mod.rs.md), [checkpoints](src/integrity/checkpoints/mod.rs.md), [proofs](src/integrity/proofs/mod.rs.md),
[privacy_proofs](src/integrity/privacy_proofs/mod.rs.md) and [commitment_plan.rs](src/posting/commitment_plan.rs.md).

### Decided by the owner, 2027-01-01

- **Format 1 of the commitment bytes** is approved for new entries. The legacy formats stay readable and verifiable.
- **Six decimal places** stay the journal's limit. A nonzero digit past them is refused, never rounded.
- **Partial reversals** stay unsupported. An entry is reversed whole, once, and a new entry is posted.

### Still open

1. **Accounting's posting path** stamps under format 1 through `admit_stored`, the door for stored entries, which checks the Book, the
   line and balance rules and a whole reversal before it stamps. What it does not share with `validate_posting` yet: repeats are caught
   by Accounting's own receipts and references rather than the kernel's operation identities, and a stored entry commits at sequence 0,
   ordered by its links. Line identities, per-line currencies and dimensions wait for Accounting to store them.
2. **Merkle and privacy proofs** wait for an approved profile and provider. Nothing else depends on them.
3. The 300 OVL findings still need closing with evidence from code.

### As built, 2027-01-01

The first package of P17 is in the crate beside the legacy files: `foundation` (errors, identifiers, scope), `monetary/precision`
(the six-place limit), `model` (entry, line), `invariants/double_entry`, `corrections/reversal` (whole reversals only),
`canonicalisation` (format 1), `integrity` (digest, genesis, format 1 chain and its walk), `transaction/idempotency` and `posting`
(`validate_posting`, the one door). Every file's page says what it does and where it is tested. An unbalanced, changed or repeated entry
is refused or caught, in `src/tests.rs`, `rust/tests/financial-integrity/tests/posting_door.rs` and `rust/tests/scale/tests/long_chain.rs`.

Checkpoints are built too (`integrity/checkpoints`): a shortened history, a rebuilt one, another Book's checkpoint and a signature over
other bytes are each caught, a checkpoint the rebuilder made is never trusted, and the entries after a checkpoint are reported as not
covered (CHK-01 to CHK-07). Taking, signing and keeping checkpoints apart is still to come.

The owner chose on 2027-01-01 to build the whole design before the database step. The files went in the waves of section 88.58 of
[RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md), W00 to W20, and all 617 are built as of 2027-01-01: the foundation and its
references, exact money, the currency and dimension rules, the invariants, validation in stages and the validation engine, journals and
corrections, format 1 encoding, the hash chain, Merkle trees with inclusion and consistency proofs (RFC 6962, checked with the RFC 9162
algorithms), checkpoints and finality, the commitment plan that storage will run, and the contracts for concurrency, offline work,
distributed commits, reconciliation, persistence, recovery and data exchange. Each file's page has an As built section naming its test.
The crate holds 535 tests in 37 test binaries, 11 benchmarks, 7 examples and 8 vector sets listed with their SHA-256 in
`test_vectors/manifest.json`. No proof format is approved, so `proof_version::supported` refuses every version until the owner approves one.

Writing `tests/foundation.rs` found that the door would answer "already posted" when handed another Book's entry with the same operation
id; it now refuses another Book's history and looks for repeats only within the entry's own Book. Writing the adversarial vectors found that
an amount written as `1e3` or with spaces was read as a number; the ledger now takes plain decimals only. A module root is built with its
first child, not before.

Accounting's writer moved to format 1 the same day: a new journal entry is stamped by `integrity/hash_chains/stored_journal.rs`, which
commits its Book, and an older history that moves to format 1 part-way verifies as one. Three golden vectors in
`test_vectors/canonicalisation/`, worked out by an encoder written separately from the specification, are reproduced exactly by
`tests/golden_vectors.rs`.

Balances kept up to date are in `balance_integrity`: a snapshot of every account's balance at a commitment, moved forward by only the
entries after it and checked against the entries on demand. Where a Book keeps its snapshots is the database's part (P18).

What the ledger does not do yet is run against a store. The commitment plan, the read-back rule and the recovery checks are written and
tested, but nothing routes Accounting or the database through them; that is P18 (the database) and P19 (ledger services). Until then the
repository rule that counts unreached modules sets the ledger's modules apart.
