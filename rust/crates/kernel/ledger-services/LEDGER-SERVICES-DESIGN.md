Worked for 1m 36s

### Vimbai Ledger Services — Comprehensive System Design

### 1\. Document control

| Property                | Specification                            |
| ----------------------- | ---------------------------------------- |
| Component               | Ledger Services                          |
| Repository              | Benwellonedge28/Vimbai                   |
| Crate path              | rust/crates/kernel/ledger-services/      |
| Package                 | vimbai_ledger_services                   |
| Inspected branch        | main                                     |
| Inspected commit        | 67f8ed6d79dd7c72c1a65deb5ca514e8b0ab4f82 |
| Architecture family     | Kernel                                   |
| Language                | Safe Rust                                |
| Target design readiness | D4                                       |
| Development strategy    | Expand existing implementation           |
| Document status         | Proposed comprehensive design            |

I have retrieved the current crate inventory and actual contents of all six Rust source files and its Cargo manifest through the Mukandara Repository Manager.

The design is based on the existing implementation rather than an assumed directory structure.

### 2\. Fundamental purpose

Vimbai Ledger Services shall become the authoritative ledger-facing service layer responsible for reading, interpreting, reconciling, inspecting, tracing and independently verifying financial records using the integrity guarantees provided by `ledger-core`.

It shall serve individuals, households, communities, sole traders, companies, financial institutions, governments and international organisations across offline, self-hosted, centralised and distributed deployments.

The fundamental distinction between the two kernel crates shall remain:

### Ledger-core

Financial integrity authority

Determines whether financial effects and records satisfy authoritative financial invariants.

Pure, deterministic and store-free.

### Ledger-services

Financial record service authority

Reads authoritative financial history, resolves account references, reconciles balances, coordinates ledger verification and manages existing financial document lifecycle services.

Store-aware and Book-scoped.

Database adapter

Provides durable records, transactional execution, snapshots, concurrency and persistence.

Ledger-services must not become another posting engine, accounting domain, database engine or competing source of financial truth.

### 3\. Actual existing repository structure

The current repository contains:

```text
rust/crates/kernel/ledger-services/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── accounts.rs
    ├── control_account.rs
    ├── double_entry.rs
    ├── integrity.rs
    └── state_machine.rs
```

### 3.1 Existing dependencies

The actual Cargo manifest declares:

```toml
[dependencies]
vimbai-ledger-core = { path = "../ledger-core" }
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing crate description explicitly identifies double-entry rules, control-account reconciliation, financial integrity checks and document state management as its responsibilities.

Its crate root already declares:

```rust
#![forbid(unsafe_code)]
```

### 3.2 Existing source inventory

| File               | Size         | Existing responsibility                                 |
| ------------------ | ------------ | ------------------------------------------------------- |
| lib.rs             | 2,157 bytes  | Crate interfaces and boundaries                         |
| accounts.rs        | 5,202 bytes  | Account-purpose resolution                              |
| control_account.rs | 12,342 bytes | Reconciliation errors and reports                       |
| double_entry.rs    | 23,212 bytes | Accounting reference services and validation delegation |
| integrity.rs       | 10,593 bytes | Financial integrity checks and reports                  |
| state_machine.rs   | 7,958 bytes  | Financial document lifecycle                            |
| Cargo.toml         | 620 bytes    | Package and dependencies                                |
| Total              | 62,084 bytes | Existing crate contents                                 |

Repository evidence: [Ledger-services at the inspected commit](https://github.com/Benwellonedge28/Vimbai/tree/67f8ed6d79dd7c72c1a65deb5ca514e8b0ab4f82/rust/crates/kernel/ledger-services?utm_source=chatgpt.com).

### 4\. Verified existing weaknesses

The existing crate is not empty. It already provides useful functionality, but several concrete weaknesses must be addressed.

### 4.1 Account resolution

The existing `accounts.rs` provides:

* `account_named`

* `account_for_purpose`

* `account_name`

Account-purpose resolution prioritises assigned roles, with name-based compatibility for older Books.

However, its account retrieval contains:

```rust
Records::new(graph, LEDGER_ACCOUNT).list(scope, 2000)
```

This fixed retrieval limit means an account-resolution operation may not examine every eligible account in a sufficiently large Book.

Required improvements include indexed account-purpose resolution, explicit ambiguity detection, pagination, historical role assignments and removal of silent name-based fallback from authoritative paths after migration.

### 4.2 Control-account reconciliation

The existing `control_account.rs` supports reconciliation errors, error resolution, reconciliation reports and summaries.

Verified weaknesses include:

| Finding                                  | Required correction                                   |
| ---------------------------------------- | ----------------------------------------------------- |
| Fixed 2,000-record retrieval             | Complete paginated or indexed retrieval               |
| Fixed four-control-account catalogue     | Extensible control-account relationships              |
| Fixed seven-error-type catalogue         | Versioned reconciliation classifications              |
| Hardcoded 0.01 tolerance                 | Exact comparison and explicit reconciliation policies |
| Invalid stored variance can become zero  | Report invalid financial evidence explicitly          |
| Reconciliation compares supplied figures | Obtain authoritative ledger and subsidiary evidence   |

A reconciliation tolerance may be legitimate for a particular operational policy. It must never redefine the ledger's exact double-entry invariant.

### 4.3 Financial integrity

The existing `integrity.rs` exposes:

* `check_balance`

* `check_hash`

* `check_completeness`

* `integrity_report`

Its current design allows the caller to supply both sides of several integrity checks.

That is useful for diagnostic calculations, but it is insufficient for independently establishing the integrity of authoritative financial records.

A caller supplying identical debit and credit totals does not prove that the stored ledger is balanced.

The service must distinguish caller-supplied diagnostic checks from authoritative ledger verification.

### 4.4 Financial document state machine

The existing `state_machine.rs` implements six states:

```text
draft
pending_approval
approved
posted
cancelled
archived
```

It records transition history and prevents several invalid transitions.

However, the existing implementation reads the document, checks the transition, modifies the history and updates the record. The inspected function does not itself establish an atomic compare-and-swap transition contract.

It also accepts an actor identifier from the supplied request.

The following must therefore be strengthened:

* Trusted actor evidence.

* Concurrent transition protection.

* Approval binding to exact document contents.

* Posting receipt verification.

* Immutable transition evidence.

* Idempotent transitions.

* Policy-driven lifecycle extensions.

A document entering the `posted` state must correspond to an authoritative committed financial effect, not merely a successful document-status update.

### 4.5 Double-entry reference service

The existing `double_entry.rs` already delegates journal validation to `vimbai_ledger_core::validate_money_lines`.

That delegation must be preserved.

The existing service also contains a fixed account-type catalogue, journal templates, accounting equation descriptions, normal-balance classifications and transaction suggestions.

These reference capabilities require reconciliation with the accounting domain's future policy architecture. They must not become a competing implementation of accounting standards.

### 5\. Binding architectural decisions

The current repository's documentation index confirms several decisions directly relevant to this crate.

| Decision | Ledger-services requirement                                          |
| -------- | -------------------------------------------------------------------- |
| ADR-002  | Ledger-core remains the sole posting authority                       |
| ADR-007  | Respect PostgreSQL and on-device SQLite storage architecture         |
| ADR-009  | Ledger-services may read the store; ledger-core remains store-free   |
| ADR-010  | Respect organisation tenancy and Book ownership                      |
| ADR-011  | Use established numbered schema migrations                           |
| ADR-012  | A Book is kept in one money; exchange differences are reported       |
| ADR-013  | Reports are views over arbitrary financial windows                   |
| ADR-014  | Business-specific measures and labels belong to Book data            |
| ADR-015  | Ledgers are created when needed; control accounts are never invented |
| ADR-016  | Respect the existing engine and clock-driven processing model        |
| ADR-017  | Measures are Book-defined and validated against the chart            |
| ADR-018  | Resolve accounts by purpose rather than name                         |

The repository explicitly permits one dependency exception for `vimbai_ledger_services` to consume `vimbai_store`.

That exception must not be used to introduce unrelated infrastructure or a second financial posting authority.

Repository references:

[Dependency rules](https://github.com/Benwellonedge28/Vimbai/blob/67f8ed6d79dd7c72c1a65deb5ca514e8b0ab4f82/docs/architecture/dependency-rules.md?utm_source=chatgpt.com) · [Roadmap](https://github.com/Benwellonedge28/Vimbai/blob/67f8ed6d79dd7c72c1a65deb5ca514e8b0ab4f82/docs/ROADMAP.md?utm_source=chatgpt.com) · [Documentation index](https://github.com/Benwellonedge28/Vimbai/blob/67f8ed6d79dd7c72c1a65deb5ca514e8b0ab4f82/docs/README.md?utm_source=chatgpt.com)

### 6\. Comprehensive proposed directory structure

The following expands the existing crate without renaming its package or introducing a separate V2 implementation.

```text
rust/crates/kernel/ledger-services/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── accounts.rs
│   ├── control_account.rs
│   ├── double_entry.rs
│   ├── integrity.rs
│   ├── state_machine.rs
│   ├── foundation/
│   ├── context/
│   ├── account_resolution/
│   ├── account_reference/
│   ├── principles/
│   ├── journal_read/
│   ├── ledger_read/
│   ├── balances/
│   ├── trial_balance/
│   ├── subsidiary_ledgers/
│   ├── reconciliation/
│   ├── control_accounts/
│   ├── financial_integrity/
│   ├── history/
│   ├── temporal/
│   ├── lifecycle/
│   ├── transaction_trace/
│   ├── corrections/
│   ├── financial_evidence/
│   ├── projections/
│   ├── ledger_views/
│   ├── queries/
│   ├── snapshots/
│   ├── verification/
│   ├── financial_diagnostics/
│   ├── recovery_verification/
│   ├── portability/
│   ├── offline_verification/
│   ├── distributed_verification/
│   ├── security_context/
│   ├── resource_management/
│   ├── performance/
│   ├── compatibility/
│   └── diagnostics/
├── tests/
├── benches/
└── examples/
```

The five existing functional source files shall remain compatibility entry points during migration. Their implementations shall gradually delegate to the appropriate expanded modules.

The proposed modules represent logical ownership boundaries. Files shall only be introduced where they contain substantive functionality or necessary contracts, not empty placeholders.

### 7\. Responsibility separation

| Capability                         | Authoritative owner                            |
| ---------------------------------- | ---------------------------------------------- |
| Posting validation                 | Ledger-core                                    |
| Exact monetary representation      | Common                                         |
| Financial record retrieval         | Ledger-services                                |
| Account-purpose resolution         | Ledger-services                                |
| Chart-of-accounts management       | Accounting                                     |
| Control-account reconciliation     | Ledger-services                                |
| Financial integrity inspection     | Ledger-services                                |
| Cryptographic commitment semantics | Ledger-core                                    |
| Historical financial queries       | Ledger-services                                |
| Financial statement preparation    | Accounting and applicable reporting components |
| Accounting policy management       | Accounting                                     |
| Regulatory conformance             | Compliance and accounting                      |
| Independent audit engagements      | Audit                                          |
| Document storage                   | Existing document components                   |
| Financial document lifecycle       | Existing ledger-services responsibility        |
| Database transactions              | Database adapters                              |
| Synchronization execution          | Offline-sync                                   |
| Authentication                     | Identity                                       |
| Authorization                      | RBAC, ABAC and security                        |
| Cross-domain orchestration         | Application                                    |
| Runtime scheduling                 | Runtime and worker                             |
| Payment execution                  | Outside ledger-services                        |

Ledger-services shall consume these authorities through approved interfaces or caller-provided trusted context. It shall not import domain or platform crates in violation of R2.

### 8\. Foundation

```text
foundation/
├── mod.rs
├── types.rs
├── identifiers.rs
├── references.rs
├── scope.rs
├── versions.rs
├── capabilities.rs
├── errors.rs
├── results.rs
├── completeness.rs
├── consistency.rs
├── provenance.rs
└── contracts.rs
```

| File            | Responsibility                                              |
| --------------- | ----------------------------------------------------------- |
| types.rs        | Ledger-service-specific vocabulary                          |
| identifiers.rs  | Service identifier semantics using common primitives        |
| references.rs   | References to accounts, journals, transactions and evidence |
| scope.rs        | Book and organisation scope requirements                    |
| versions.rs     | Service contract versions                                   |
| capabilities.rs | Supported service capabilities                              |
| errors.rs       | Structured service failures                                 |
| results.rs      | Typed service outcomes                                      |
| completeness.rs | Distinguish complete and incomplete financial results       |
| consistency.rs  | Financial read-consistency semantics                        |
| provenance.rs   | Source and calculation provenance                           |
| contracts.rs    | Shared ledger-service interfaces                            |

The foundation shall reuse existing `vimbai_common` types.

It must not create a second monetary representation, identifier system or general-purpose error framework.

### 9\. Financial service context

```text
context/
├── mod.rs
├── request.rs
├── book_context.rs
├── organisation_context.rs
├── caller_context.rs
├── financial_context.rs
├── currency_context.rs
├── temporal_context.rs
├── policy_context.rs
├── snapshot_context.rs
├── consistency_context.rs
├── execution_context.rs
├── evidence_context.rs
└── validation.rs
```

Every financial service operation shall execute within an explicit context.

| Context      | Purpose                                           |
| ------------ | ------------------------------------------------- |
| Organisation | Establish tenant ownership                        |
| Book         | Establish financial scope                         |
| Caller       | Bind the authorised requesting principal          |
| Currency     | Establish the Book's accounting denomination      |
| Temporal     | Establish the requested financial window          |
| Policy       | Identify applicable policy revisions              |
| Snapshot     | Establish a consistent financial history boundary |
| Evidence     | Identify authoritative information sources        |
| Execution    | Establish resource and consistency requirements   |

The service must not accept arbitrary client-provided organisation, Book or actor identifiers as sufficient evidence of authority.

### 10\. Account-purpose resolution

Expansion of the existing `accounts.rs`.

```text
account_resolution/
├── mod.rs
├── request.rs
├── resolver.rs
├── result.rs
├── purpose.rs
├── purpose_reference.rs
├── role_reference.rs
├── resolution_policy.rs
├── candidates.rs
├── eligibility.rs
├── ambiguity.rs
├── missing_account.rs
├── inactive_account.rs
├── historical_resolution.rs
├── resolution_evidence.rs
├── batch_resolution.rs
├── lookup/
│   ├── mod.rs
│   ├── by_identifier.rs
│   ├── by_purpose.rs
│   ├── by_role.rs
│   ├── by_reference.rs
│   └── paginated.rs
└── compatibility/
    ├── mod.rs
    ├── legacy_name_lookup.rs
    ├── legacy_role_mapping.rs
    ├── migration_evidence.rs
    └── deprecation.rs
```

### 10.1 Resolution requirements

Account resolution shall operate according to ADR-018.

An account's purpose, not its displayed name, shall determine its financial use.

For example, an account named "Cash at Bank" could be renamed to "Operating Bank Account" without changing its financial purpose.

Financial operation

Record depreciation

Resolve required account purposes

Depreciation expense

Book-defined account reference

Accumulated depreciation

Book-defined account reference

Return resolved account identities

The accounting domain constructs the proposed journal; ledger-core validates it.

### 10.2 Resolution outcomes

| Outcome               | Meaning                                                   |
| --------------------- | --------------------------------------------------------- |
| Resolved              | An eligible account was identified                        |
| Not configured        | Required purpose has no assigned account                  |
| Ambiguous             | Multiple eligible accounts exist without a selection rule |
| Inactive              | Assigned account is no longer eligible                    |
| Scope mismatch        | Account belongs to an incompatible financial scope        |
| Historical resolution | Account resolved using an earlier applicable assignment   |
| Incomplete            | Required evidence could not be obtained                   |

No arbitrary first-match selection shall be permitted where multiple accounts satisfy the same purpose without an applicable selection policy.

### 10.3 Legacy compatibility

The existing name-based fallback shall be retained only during an explicitly managed compatibility period.

Older Books shall be migrated without losing financial history.

Ledger-services shall not silently invent missing control accounts or rewrite historical account identities.

### 11\. Account reference services

```text
account_reference/
├── mod.rs
├── descriptor.rs
├── classification.rs
├── normal_balance.rs
├── hierarchy_reference.rs
├── parent_reference.rs
├── control_reference.rs
├── subsidiary_reference.rs
├── status.rs
├── effective_assignment.rs
├── historical_descriptor.rs
├── reference_validation.rs
└── lookup.rs
```

This module shall expose financial account information needed by ledger-facing services.

It shall not independently manage the chart of accounts.

Account creation, account restructuring, account classification policies and account lifecycle administration remain with the appropriate accounting components.

### 12\. Double-entry principles service

Expansion of the existing `double_entry.rs`.

```text
principles/
├── mod.rs
├── catalogue.rs
├── account_types.rs
├── normal_balance.rs
├── accounting_equation.rs
├── account_rules.rs
├── reference_examples.rs
├── validation_service.rs
├── validation_response.rs
├── templates/
│   ├── mod.rs
│   ├── reference.rs
│   ├── catalogue.rs
│   ├── version.rs
│   ├── parameters.rs
│   ├── rendering.rs
│   └── validation.rs
├── suggestions/
│   ├── mod.rs
│   ├── request.rs
│   ├── result.rs
│   ├── candidate.rs
│   ├── ambiguity.rs
│   └── explanation.rs
└── compatibility/
    ├── mod.rs
    ├── legacy_account_types.rs
    ├── legacy_templates.rs
    └── legacy_responses.rs
```

### 12.1 Existing public interfaces

The existing service exposes functions including:

```text
normal_balance
category
validate_entry
calculate_entry
account_rules
account_types
journal_template
analyze_transaction
accounting_equation
balance_type
```

These interfaces shall be reconciled with the expanded architecture rather than independently duplicated.

### 12.2 Accounting reference capabilities

The service may explain:

* Debit and credit behaviour.

* Normal account balances.

* Accounting equations.

* Reference journal structures.

* Compound journal examples.

* Financial classification concepts.

* Reasons for journal validation failures.

For example:

Assets = Liabilities + Equity

However, applicable recognition, measurement and accounting-policy decisions must come from the authoritative accounting domain.

### 12.3 Journal validation delegation

```text
Caller
  │
  ▼
Ledger-services validation interface
  │
  ├── Obtain applicable financial context
  ├── Translate exact financial inputs
  │
  ▼
Ledger-core authoritative validator
  │
  ▼
Ledger-services response and explanation
```

Ledger-services shall never independently redefine whether an authoritative monetary journal is balanced.

Suggested journal templates shall remain proposals until validated and committed through the authorised posting workflow.

### 13\. Journal reading services

```text
journal_read/
├── mod.rs
├── request.rs
├── descriptor.rs
├── journal_reader.rs
├── line_reader.rs
├── journal_detail.rs
├── journal_summary.rs
├── journal_reference.rs
├── source_reference.rs
├── filters.rs
├── ordering.rs
├── pagination.rs
├── streaming.rs
├── completeness.rs
├── readers/
│   ├── mod.rs
│   ├── by_identifier.rs
│   ├── by_transaction.rs
│   ├── by_account.rs
│   ├── by_source.rs
│   ├── by_period.rs
│   ├── by_effective_date.rs
│   └── by_recording_time.rs
└── verification/
    ├── mod.rs
    ├── scope.rs
    ├── structure.rs
    ├── completeness.rs
    └── evidence.rs
```

Journal reading shall support both individual journal inspection and large-scale financial history retrieval.

Users shall be able to retrieve journals according to account, source, transaction, accounting date, recording time, applicable dimensions and other authorised financial classifications.

### 13.1 Journal result requirements

A journal result shall include applicable:

| Information           | Purpose                          |
| --------------------- | -------------------------------- |
| Journal identity      | Stable reference                 |
| Financial lines       | Exact debit and credit movements |
| Book identity         | Financial scope                  |
| Source reference      | Transaction origin               |
| Effective date        | Accounting interpretation        |
| Recording time        | Historical interpretation        |
| Currency              | Monetary denomination            |
| Correction references | Reversal and adjustment history  |
| Integrity evidence    | Verification                     |
| Completeness status   | Whether the result is complete   |

No incomplete journal shall be represented as a complete authoritative record.

### 14\. General ledger reading

```text
ledger_read/
├── mod.rs
├── ledger_reference.rs
├── request.rs
├── reader.rs
├── account_ledger.rs
├── general_ledger.rs
├── ledger_entry.rs
├── ledger_window.rs
├── opening_position.rs
├── closing_position.rs
├── movements.rs
├── running_position.rs
├── filters.rs
├── ordering.rs
├── pagination.rs
├── streaming.rs
├── historical_reader.rs
├── consistency.rs
└── completeness.rs
```

The general ledger service shall read authoritative posted financial effects and present consistent ledger views.

It shall not maintain a competing general ledger.

### 14.1 Continuous financial access

Users must be able to inspect financial records at any supported time without waiting for monthly or annual closing.

### Illustrative ledger window

HourDayMonthYear

Daily financial movement window

Opening balance

$850.00

Debits

$500.00

Credits

$250.00

Closing balance

### $1,100.00

Illustrative debit-normal account. All windows end at the same financial position; no period closure is required to read them.

This supports the existing ADR-013 principle that a report is a view over a financial window.

Closing a period establishes accounting controls. It must not be a prerequisite for obtaining financial information.

### 15\. Financial balance services

```text
balances/
├── mod.rs
├── request.rs
├── balance_reader.rs
├── balance_result.rs
├── balance_basis.rs
├── opening_balance.rs
├── closing_balance.rs
├── running_balance.rs
├── debit_total.rs
├── credit_total.rs
├── net_movement.rs
├── normal_balance.rs
├── historical_balance.rs
├── currency_balance.rs
├── dimension_balance.rs
├── account_group_balance.rs
├── batch_balances.rs
├── snapshot_binding.rs
├── derived_balance.rs
├── discrepancy.rs
└── verification.rs
```

### 15.1 Financial balance requirements

For a debit-normal account:

B_c=B_o+D-C

For a credit-normal account:

B_c=B_o+C-D

Where:

* is the closing balance.

* is the opening balance.

* is the total debit movement.

* is the total credit movement.

The authoritative financial calculation and integrity primitives shall be reused rather than duplicated.

Balance services shall support exact values at arbitrary financial dates and consistent snapshot boundaries.

### 15.2 Derived balance authority

A cached or projected balance shall never become an independent source of financial truth.

Where a derived balance differs from authoritative journal history, the discrepancy shall be exposed, investigated and corrected through the appropriate projection or recovery mechanism.

### 16\. Trial balance services

```text
trial_balance/
├── mod.rs
├── request.rs
├── result.rs
├── builder.rs
├── account_rows.rs
├── opening_trial_balance.rs
├── movement_trial_balance.rs
├── closing_trial_balance.rs
├── adjusted_trial_balance.rs
├── historical_trial_balance.rs
├── dimension_trial_balance.rs
├── completeness.rs
├── discrepancy.rs
├── snapshot_binding.rs
└── verification.rs
```

The trial balance service shall provide consistent ledger-level financial totals.

### Illustrative trial balance

| Account     | Debit  | Credit |
| ----------- | ------ | ------ |
| Bank        | 12,000 | —      |
| Receivables | 3,000  | —      |
| Inventory   | 5,000  | —      |
| Expenses    | 2,000  | —      |
| Payables    | —      | 4,000  |
| Capital     | —      | 10,000 |
| Revenue     | —      | 8,000  |
| Total       | 22,000 | 22,000 |

Debit and credit totals agree

Balance agreement alone does not prove that every transaction is correctly classified or authorised.

Where an existing accounting component already exposes trial balance functionality, its ledger aggregation should consume this shared service after caller reconciliation.

No competing trial balance implementation shall be introduced.

### 17\. Subsidiary ledger services

```text
subsidiary_ledgers/
├── mod.rs
├── reference.rs
├── relationship.rs
├── reader.rs
├── movements.rs
├── balances.rs
├── control_relationship.rs
├── completeness.rs
├── snapshot_binding.rs
├── discrepancy.rs
├── views/
│   ├── mod.rs
│   ├── entity_view.rs
│   ├── account_view.rs
│   ├── transaction_view.rs
│   └── dimension_view.rs
└── verification/
    ├── mod.rs
    ├── relationship.rs
    ├── scope.rs
    ├── balance.rs
    └── completeness.rs
```

The service shall support generic subsidiary ledger relationships without independently implementing accounts receivable, accounts payable, inventory, fixed assets, payroll or other business domains.

Business domains remain responsible for their source records and financial workflows.

Ledger-services shall establish whether their financial representations reconcile with the corresponding general ledger control accounts.

### 18\. Control-account reconciliation

Expansion of the existing `control_account.rs`.

```text
control_accounts/
├── mod.rs
├── reference.rs
├── descriptor.rs
├── relationship.rs
├── relationship_version.rs
├── relationship_reader.rs
├── control_balance.rs
├── subsidiary_balance.rs
├── expected_balance.rs
├── actual_balance.rs
├── variance.rs
├── reconciliation_policy.rs
├── reconciliation_result.rs
├── classifications/
│   ├── mod.rs
│   ├── control_type.rs
│   ├── error_type.rs
│   ├── severity.rs
│   └── catalogue.rs
├── errors/
│   ├── mod.rs
│   ├── record.rs
│   ├── reader.rs
│   ├── registration.rs
│   ├── assignment.rs
│   ├── resolution.rs
│   ├── write_off_reference.rs
│   └── history.rs
├── reports/
│   ├── mod.rs
│   ├── report.rs
│   ├── builder.rs
│   ├── snapshot.rs
│   ├── summary.rs
│   ├── reader.rs
│   └── completeness.rs
└── verification/
    ├── mod.rs
    ├── relationship.rs
    ├── balance.rs
    ├── evidence.rs
    └── result.rs
```

### 18.1 Extensible control relationships

The existing fixed control-account catalogue shall become extensible through authorised financial configuration.

Potential relationships include:

| Control account          | Subsidiary financial evidence  |
| ------------------------ | ------------------------------ |
| Receivables              | Customer balances              |
| Payables                 | Supplier balances              |
| Inventory                | Inventory financial movements  |
| Fixed assets             | Asset carrying values          |
| Accumulated depreciation | Asset depreciation records     |
| Payroll liabilities      | Payroll obligations            |
| Tax liabilities          | Tax obligations                |
| Loans                    | Loan balances                  |
| Funds                    | Fund-level financial balances  |
| Suspense                 | Unresolved financial movements |

These are examples of supported relationships, not a mandatory fixed catalogue.

The kernel shall never create control accounts simply because a reconciliation service expects them.

### 18.2 Reconciliation equation

Variance = Actual-Expected

Both signed and absolute variance shall be available where applicable.

### Control-account reconciliation example

General ledger control account

$50,000

Subsidiary ledger total

$49,500

Unreconciled variance

### $500

Both figures must come from compatible authoritative financial snapshots.

### 18.3 Reconciliation status

| Status                  | Meaning                                            |
| ----------------------- | -------------------------------------------------- |
| Exactly reconciled      | Exact variance is zero                             |
| Within policy tolerance | Nonzero variance falls within an explicit policy   |
| Unreconciled            | Variance requires investigation                    |
| Incomplete              | Required records are unavailable                   |
| Stale                   | Evidence does not represent the requested snapshot |
| Invalid                 | Financial evidence failed validation               |

A nonzero difference must remain visible even when an operational policy permits it.

### 19\. General reconciliation engine

```text
reconciliation/
├── mod.rs
├── request.rs
├── context.rs
├── result.rs
├── session.rs
├── reconciliation_reference.rs
├── evidence.rs
├── variance.rs
├── tolerance_policy.rs
├── completeness.rs
├── consistency.rs
├── matching/
│   ├── mod.rs
│   ├── reference_match.rs
│   ├── exact_amount_match.rs
│   ├── identity_match.rs
│   ├── date_constraints.rs
│   ├── candidate.rs
│   ├── ambiguity.rs
│   └── unmatched.rs
├── discrepancies/
│   ├── mod.rs
│   ├── missing_record.rs
│   ├── duplicate_record.rs
│   ├── amount_mismatch.rs
│   ├── currency_mismatch.rs
│   ├── classification_mismatch.rs
│   ├── timing_difference.rs
│   └── scope_mismatch.rs
├── sessions/
│   ├── mod.rs
│   ├── initiation.rs
│   ├── progress.rs
│   ├── checkpoint.rs
│   ├── completion.rs
│   └── history.rs
└── verification/
    ├── mod.rs
    ├── matching.rs
    ├── evidence.rs
    ├── completeness.rs
    └── result.rs
```

The reconciliation engine shall provide reusable ledger-level comparison capabilities.

Specialised bank reconciliation, inventory reconciliation, insurance reconciliation and other domain-specific workflows shall remain with their respective owners.

### 19.1 Reconciliation safety

The service must not automatically post an adjustment merely because a discrepancy was detected.

Retrieve authoritative financial evidence

Compare compatible financial positions

Identify and classify discrepancies

Produce reconciliation findings

Submit proposed correction to the appropriate accounting workflow

Verify the resulting committed financial effects

The final financial correction shall pass through ledger-core and the established authoritative posting path.

### 20\. Financial integrity services

Expansion of the existing `integrity.rs`.

```text
financial_integrity/
├── mod.rs
├── request.rs
├── context.rs
├── result.rs
├── engine.rs
├── check_reference.rs
├── check_catalogue.rs
├── check_scope.rs
├── check_status.rs
├── evidence.rs
├── assurance.rs
├── completeness.rs
├── checks/
│   ├── mod.rs
│   ├── journal_balance.rs
│   ├── trial_balance.rs
│   ├── account_balance.rs
│   ├── journal_structure.rs
│   ├── hash_integrity.rs
│   ├── history_continuity.rs
│   ├── record_completeness.rs
│   ├── duplicate_identity.rs
│   ├── reference_integrity.rs
│   ├── correction_integrity.rs
│   ├── currency_integrity.rs
│   ├── scope_integrity.rs
│   ├── period_integrity.rs
│   └── projection_integrity.rs
├── execution/
│   ├── mod.rs
│   ├── plan.rs
│   ├── runner.rs
│   ├── batch.rs
│   ├── incremental.rs
│   ├── checkpoint.rs
│   ├── progress.rs
│   └── cancellation.rs
├── findings/
│   ├── mod.rs
│   ├── finding.rs
│   ├── classification.rs
│   ├── severity.rs
│   ├── affected_records.rs
│   ├── evidence.rs
│   └── remediation_reference.rs
└── reports/
    ├── mod.rs
    ├── report.rs
    ├── summary.rs
    ├── coverage.rs
    ├── limitations.rs
    ├── historical_report.rs
    └── reader.rs
```

### 20.1 Authoritative versus diagnostic checks

| Check mode                             | Assurance                                       |
| -------------------------------------- | ----------------------------------------------- |
| Caller-supplied figures                | Diagnostic comparison only                      |
| Authoritative stored records           | Financial record verification                   |
| Stored records with complete snapshot  | Consistent snapshot verification                |
| Stored history with trusted checkpoint | Stronger historical integrity evidence          |
| Independently verified evidence bundle | Independent verification within stated coverage |

The existing caller-supplied integrity endpoints may remain available for diagnostic purposes.

They must not be represented as independently verified financial audits.

### 20.2 Continuous integrity monitoring

The service shall be capable of performing targeted or comprehensive checks over authorised Books.

Potential findings include:

* Unbalanced financial journals.

* Duplicate transaction identities.

* Missing journal records.

* Broken account references.

* Incorrect reversal relationships.

* Invalid hash commitments.

* Unexpected history forks.

* Currency inconsistencies.

* Financial scope mismatches.

* Projection discrepancies.

* Missing reconciliation evidence.

* Invalid historical metadata.

Ledger-core shall remain responsible for evaluating the underlying authoritative financial invariants.

The worker or runtime shall remain responsible for scheduling periodic verification.

### 21\. Financial history

```text
history/
├── mod.rs
├── history_reference.rs
├── request.rs
├── reader.rs
├── entry_history.rs
├── account_history.rs
├── transaction_history.rs
├── correction_history.rs
├── lifecycle_history.rs
├── source_history.rs
├── historical_metadata.rs
├── sequence.rs
├── ordering.rs
├── history_segment.rs
├── continuity.rs
├── pagination.rs
├── streaming.rs
├── completeness.rs
└── verification.rs
```

Financial history shall be append-oriented and independently inspectable.

The service shall support reconstruction of financial positions without silently discarding historical corrections, superseded classifications or policy revisions.

It must not permit destructive modification of posted financial history.

### 22\. Financial time machine

```text
temporal/
├── mod.rs
├── request.rs
├── effective_time.rs
├── recorded_time.rs
├── transaction_time.rs
├── approval_time.rs
├── synchronisation_time.rs
├── financial_window.rs
├── historical_position.rs
├── historical_policy.rs
├── historical_classification.rs
├── historical_currency.rs
├── bitemporal/
│   ├── mod.rs
│   ├── query.rs
│   ├── effective_view.rs
│   ├── recorded_view.rs
│   ├── as_known_at.rs
│   ├── as_effective_at.rs
│   ├── subsequent_adjustments.rs
│   └── comparison.rs
└── verification/
    ├── mod.rs
    ├── temporal_scope.rs
    ├── historical_completeness.rs
    └── evidence.rs
```

### 22.1 Bitemporal financial reporting

The service shall distinguish between:

* What was financially effective at a particular date.

* What the organisation knew or had recorded at a particular date.

### Historical financial position example

Both historical answers remain available. The subsequent adjustment does not erase the originally reported position.

This shall enable questions such as:

| Question                                  | Required query                       |
| ----------------------------------------- | ------------------------------------ |
| What was our position on 31 December?     | Effective-date view                  |
| What did we believe it was on 15 January? | Recorded-time view                   |
| What changed afterwards?                  | Subsequent adjustments               |
| Which policies applied?                   | Historical policy references         |
| Who authorised the correction?            | Historical approval evidence         |
| Can the original report be reproduced?    | Original snapshot and policy binding |

The database shall provide temporal persistence. Ledger-core shall define temporal integrity semantics. Ledger-services shall coordinate the corresponding financial queries.

### 23\. Financial document lifecycle

Expansion of the existing `state_machine.rs`.

```text
lifecycle/
├── mod.rs
├── document_reference.rs
├── document_revision.rs
├── state.rs
├── state_reference.rs
├── state_catalogue.rs
├── lifecycle_policy.rs
├── lifecycle_version.rs
├── transition.rs
├── transition_request.rs
├── transition_result.rs
├── transition_context.rs
├── preconditions.rs
├── postconditions.rs
├── actor_evidence.rs
├── revision_binding.rs
├── idempotency.rs
├── concurrency.rs
├── posting_receipt.rs
├── history/
│   ├── mod.rs
│   ├── event.rs
│   ├── reader.rs
│   ├── ordering.rs
│   ├── evidence.rs
│   └── verification.rs
├── transitions/
│   ├── mod.rs
│   ├── create_draft.rs
│   ├── submit.rs
│   ├── return_for_revision.rs
│   ├── approve.rs
│   ├── cancel.rs
│   ├── confirm_posting.rs
│   └── archive.rs
└── verification/
    ├── mod.rs
    ├── allowed_transition.rs
    ├── revision.rs
    ├── actor.rs
    ├── approval.rs
    ├── posting.rs
    └── history.rs
```

### 23.1 Existing lifecycle expanded safely

Existing six-state model. Approval and posting requirements must be strengthened without confusing document status with ledger commitment.

### 23.2 Mandatory transition conditions

| Transition          | Required evidence                                |
| ------------------- | ------------------------------------------------ |
| Create draft        | Authorised document creation                     |
| Submit              | Valid document revision                          |
| Approve             | Trusted approval evidence bound to that revision |
| Return for revision | Authorised review decision                       |
| Cancel              | Applicable cancellation policy                   |
| Confirm posting     | Authoritative committed posting receipt          |
| Archive             | Eligible document state                          |

A change to an approved financial document shall invalidate or require reconsideration of applicable approvals.

Archiving shall not delete financial records.

### 23.3 Concurrency protection

Concurrent approvals and document modifications must not overwrite one another's transition history.

The database adapter shall enforce the necessary atomic revision and transition preconditions.

Ledger-services shall define the expected transition state and verify the returned outcome.

It shall not independently implement database locking.

### 24\. Financial transaction tracing

```text
transaction_trace/
├── mod.rs
├── request.rs
├── transaction_reference.rs
├── source_reference.rs
├── journal_reference.rs
├── trace_reader.rs
├── trace_graph.rs
├── financial_effects.rs
├── source_documents.rs
├── approval_references.rs
├── related_transactions.rs
├── correction_links.rs
├── settlement_links.rs
├── lifecycle_links.rs
├── integrity_links.rs
├── cross_book_references.rs
├── completeness.rs
└── verification.rs
```

The service shall enable authorised users to trace a financial movement back to its originating evidence.

Source document

Invoice, receipt or other financial evidence

Financial transaction

Authoritative operation identity

Posted journal

Exact financial effects

General ledger

Account-level movements

Financial position

Derived balance or reporting figure

Traceability must operate in both directions.

A user inspecting a financial figure should be able to identify its contributing financial movements, subject to access permissions and available evidence.

### 25\. Corrections and reversal inspection

```text
corrections/
├── mod.rs
├── correction_reference.rs
├── reader.rs
├── original_journal.rs
├── reversal_journal.rs
├── adjustment_journal.rs
├── reclassification_journal.rs
├── correction_chain.rs
├── cumulative_effect.rs
├── remaining_effect.rs
├── historical_impact.rs
├── policy_reference.rs
├── approval_reference.rs
└── verification.rs
```

This module shall inspect and explain existing financial corrections.

It shall not implement a competing reversal validator.

Exact reversal correctness remains with ledger-core.

Business decisions to reverse, adjust, reclassify or restate financial transactions remain with the appropriate accounting workflows.

### 26\. Financial evidence services

```text
financial_evidence/
├── mod.rs
├── evidence_reference.rs
├── evidence_type.rs
├── evidence_manifest.rs
├── provenance.rs
├── source_binding.rs
├── journal_binding.rs
├── transaction_binding.rs
├── account_binding.rs
├── policy_binding.rs
├── snapshot_binding.rs
├── approval_binding.rs
├── correction_binding.rs
├── integrity_binding.rs
├── completeness.rs
├── reader.rs
└── verification.rs
```

Financial evidence shall establish the relationships between financial records and their authoritative sources.

The service shall retain references to evidence rather than unnecessarily copying confidential documents.

Document storage, digital-signature implementations, key management and formal audit evidence retention remain with their appropriate components.

### 27\. Financial projections

```text
projections/
├── mod.rs
├── projection_reference.rs
├── descriptor.rs
├── version.rs
├── reader.rs
├── source_boundary.rs
├── watermark.rs
├── freshness.rs
├── completeness.rs
├── consistency.rs
├── lag.rs
├── discrepancy.rs
├── invalidation_contract.rs
├── rebuild_contract.rs
├── balance_projection.rs
├── movement_projection.rs
├── account_projection.rs
├── dimension_projection.rs
└── verification.rs
```

Ledger-services shall expose and verify derived financial projections.

Actual materialized-view persistence, event processing and asynchronous projection execution shall remain with the existing infrastructure owners.

### 27.1 Projection consistency

### Illustrative projection freshness

Authoritative ledger sequence

10,000

Reporting projection sequence

9,850

Unprocessed movements

### 150

The projection is behind the authoritative ledger. It must not be represented as fully current.

A projection that has not incorporated the latest committed movements must disclose its financial watermark.

Where the caller requires the latest authoritative position, the service shall obtain a consistent authoritative view or explicitly report that the requested freshness cannot currently be satisfied.

### 28\. Ledger views

```text
ledger_views/
├── mod.rs
├── view_reference.rs
├── view_definition.rs
├── view_request.rs
├── view_result.rs
├── general_ledger_view.rs
├── account_statement_view.rs
├── journal_view.rs
├── movement_view.rs
├── balance_view.rs
├── trial_balance_view.rs
├── subsidiary_view.rs
├── dimension_view.rs
├── currency_view.rs
├── comparative_view.rs
├── historical_view.rs
├── reconciliation_view.rs
├── integrity_view.rs
├── provenance_view.rs
└── completeness.rs
```

These are reusable ledger-level financial views.

They shall not duplicate the accounting domain's financial statement preparation, regulatory reporting or management accounting responsibilities.

The accounting domain may consume these views to prepare financial statements.

### 29\. Financial query engine

```text
queries/
├── mod.rs
├── request.rs
├── query_plan.rs
├── result.rs
├── scope.rs
├── consistency.rs
├── completeness.rs
├── filters/
│   ├── mod.rs
│   ├── account.rs
│   ├── journal.rs
│   ├── transaction.rs
│   ├── date.rs
│   ├── currency.rs
│   ├── dimension.rs
│   ├── source.rs
│   └── classification.rs
├── pagination/
│   ├── mod.rs
│   ├── cursor.rs
│   ├── page.rs
│   ├── continuation.rs
│   ├── snapshot_binding.rs
│   └── completeness.rs
├── aggregation/
│   ├── mod.rs
│   ├── exact_totals.rs
│   ├── grouped_movements.rs
│   ├── account_totals.rs
│   ├── dimension_totals.rs
│   └── temporal_totals.rs
└── streaming/
    ├── mod.rs
    ├── reader.rs
    ├── batch.rs
    ├── continuation.rs
    ├── checkpoint.rs
    └── completion.rs
```

### 29.1 Elimination of fixed retrieval limits

The existing fixed `2000` retrieval limit must not determine the completeness of financial answers.

| Existing approach                     | Proposed approach                                 |
| ------------------------------------- | ------------------------------------------------- |
| Retrieve first 2,000 accounts         | Indexed account-purpose lookup                    |
| Retrieve first 2,000 errors           | Scoped paginated retrieval                        |
| Retrieve first 2,000 integrity checks | Complete query or bounded historical window       |
| Filter records after retrieval        | Push eligible filters into the store interface    |
| Load all records into memory          | Stream or incrementally aggregate                 |
| Return truncated totals               | Return complete totals or explicit incompleteness |

Page sizes may remain bounded by resource policies.

The number of records that can exist in a Book shall not be arbitrarily restricted by page size.

### 29.2 Stable pagination

Pagination must preserve a stable ordering and applicable snapshot boundary.

Concurrent financial posting must not cause a historical query to silently omit or count records twice.

### 30\. Financial snapshots

```text
snapshots/
├── mod.rs
├── snapshot_reference.rs
├── descriptor.rs
├── request.rs
├── reader.rs
├── sequence_boundary.rs
├── temporal_boundary.rs
├── consistency_level.rs
├── scope_binding.rs
├── balance_snapshot.rs
├── reconciliation_snapshot.rs
├── integrity_snapshot.rs
├── historical_snapshot.rs
├── projection_snapshot.rs
├── completeness.rs
└── verification.rs
```

Financial snapshots shall allow related financial queries to operate over the same authoritative record boundary.

For example, a trial balance and its supporting general ledger must not accidentally represent different commit sequences.

Snapshot persistence and transaction isolation remain database responsibilities.

### 31\. Independent financial verification

```text
verification/
├── mod.rs
├── request.rs
├── result.rs
├── verification_plan.rs
├── assurance_level.rs
├── evidence_reader.rs
├── coverage.rs
├── limitations.rs
├── journal_verification.rs
├── transaction_verification.rs
├── account_verification.rs
├── balance_verification.rs
├── reversal_verification.rs
├── history_verification.rs
├── checkpoint_verification.rs
├── proof_verification.rs
├── reconciliation_verification.rs
├── snapshot_verification.rs
├── portable_verification.rs
└── report.rs
```

The service shall coordinate verification by obtaining authoritative financial records and invoking the relevant ledger-core verification capabilities.

### 31.1 Cryptographic verification

The service shall support applicable:

* Journal commitment verification.

* Hash-chain verification.

* History-segment verification.

* Trusted checkpoint verification.

* Merkle inclusion and consistency verification.

* Signed financial evidence verification.

* Portable evidence verification.

* Historical integrity-format verification.

The underlying cryptographic financial commitment semantics remain with ledger-core.

Ledger-services shall not independently define another `compute_entry_hash` implementation.

### 31.2 Verification assurance

| Assurance             | Meaning                                     |
| --------------------- | ------------------------------------------- |
| Not verified          | No verification performed                   |
| Structurally verified | Required financial record structure checked |
| Financially verified  | Applicable financial invariants checked     |
| History verified      | Applicable history continuity checked       |
| Checkpoint verified   | History checked against trusted evidence    |
| Incomplete            | Required evidence unavailable               |
| Failed                | One or more applicable checks failed        |

A verification report shall identify the exact checks performed, their coverage and their limitations.

A high percentage of passing checks must not conceal a critical integrity failure.

### 32\. Intelligent financial diagnostics

```text
financial_diagnostics/
├── mod.rs
├── diagnostic_request.rs
├── diagnostic_result.rs
├── finding.rs
├── classification.rs
├── evidence.rs
├── affected_scope.rs
├── detection/
│   ├── mod.rs
│   ├── duplicate_movements.rs
│   ├── missing_references.rs
│   ├── orphaned_records.rs
│   ├── balance_discrepancies.rs
│   ├── sequence_anomalies.rs
│   ├── correction_anomalies.rs
│   ├── stale_projections.rs
│   └── incomplete_history.rs
├── explanation/
│   ├── mod.rs
│   ├── financial_context.rs
│   ├── contributing_records.rs
│   ├── discrepancy_explanation.rs
│   └── remediation_reference.rs
└── verification.rs
```

Ledger-services shall support deterministic diagnostics over financial records.

Vimbai Intelligence may consume these findings to provide advanced interpretation, pattern recognition and recommendations.

The service must not duplicate the Intelligence crate or introduce unrestricted AI authority over financial records.

Diagnostics may identify that an accounting correction is necessary. They shall not silently execute the correction.

### 33\. Recovery verification

```text
recovery_verification/
├── mod.rs
├── recovery_reference.rs
├── recovery_context.rs
├── restored_history.rs
├── restored_balances.rs
├── restored_accounts.rs
├── restored_relationships.rs
├── restored_documents.rs
├── restored_evidence.rs
├── checkpoint_comparison.rs
├── source_comparison.rs
├── replay_verification.rs
├── missing_records.rs
├── duplicate_records.rs
├── divergence.rs
├── projection_rebuild_verification.rs
├── recovery_report.rs
└── activation_evidence.rs
```

### 33.1 Recovery qualification

| Failure scenario        | Ledger-services responsibility                       |
| ----------------------- | ---------------------------------------------------- |
| Power outage            | Inspect recovered financial history                  |
| Application crash       | Verify committed records and derived positions       |
| Database corruption     | Identify financial inconsistencies                   |
| Failed migration        | Compare financial meaning before and after migration |
| Interrupted restoration | Report incomplete recovery                           |
| Replica divergence      | Compare authoritative financial evidence             |
| Missing transactions    | Identify incomplete financial history                |
| Invalid backup          | Refuse verified-restoration status                   |
| Ransomware recovery     | Verify restored history against trusted evidence     |

The service shall not implement backup execution, filesystem recovery, database repair or infrastructure failover.

It shall provide financial verification evidence to the components responsible for those operations.

### 34\. Financial portability

```text
portability/
├── mod.rs
├── portable_reference.rs
├── financial_manifest.rs
├── account_manifest.rs
├── journal_manifest.rs
├── relationship_manifest.rs
├── history_manifest.rs
├── evidence_manifest.rs
├── snapshot_manifest.rs
├── export_reader.rs
├── export_completeness.rs
├── import_inspection.rs
├── identity_preservation.rs
├── source_destination_comparison.rs
├── migration_equivalence.rs
└── verification_report.rs
```

An organisation shall be able to migrate its financial records between supported Vimbai deployments without losing:

| Financial property     | Preservation requirement |
| ---------------------- | ------------------------ |
| Account identities     | Stable                   |
| Journal identities     | Stable                   |
| Transaction identities | Stable                   |
| Monetary values        | Exact                    |
| Financial history      | Complete                 |
| Corrections            | Linked                   |
| Integrity commitments  | Historically verifiable  |
| Account relationships  | Preserved                |
| Financial evidence     | Traceable                |

The actual data import, export transport, file processing and storage migration mechanisms remain with their established owners.

### 35\. Offline financial verification

```text
offline_verification/
├── mod.rs
├── local_scope.rs
├── local_history.rs
├── local_snapshot.rs
├── local_balance.rs
├── authority_reference.rs
├── confirmation_status.rs
├── pending_movements.rs
├── unsynchronised_history.rs
├── rejected_movements.rs
├── conflicting_history.rs
├── reconciliation_evidence.rs
├── portable_recovery_evidence.rs
└── verification_report.rs
```

Ledger-services shall support offline financial inspection without requiring a central server for ordinary local queries.

### Financial authority states

Locally committed

Durably recorded in the local ledger

Authoritatively confirmed

Accepted under the applicable shared-ledger authority

Pending reconciliation

Requires synchronization or additional evidence

Conflicting

Requires explicit financial resolution

Rejected

Not accepted by the applicable authority

An independent offline Book may have its own authoritative local ledger.

A disconnected replica of a shared Book shall expose its applicable confirmation and reconciliation state.

Ledger-services must not confuse the two deployment models.

The synchronization protocol remains the responsibility of offline-sync and the associated runtime infrastructure.

### 36\. Distributed financial verification

```text
distributed_verification/
├── mod.rs
├── authority_reference.rs
├── replica_reference.rs
├── partition_reference.rs
├── replica_snapshot.rs
├── replica_watermark.rs
├── history_comparison.rs
├── checkpoint_comparison.rs
├── replica_divergence.rs
├── missing_segments.rs
├── conflicting_segments.rs
├── finality_evidence.rs
├── cross_ledger/
│   ├── mod.rs
│   ├── participant_reference.rs
│   ├── transaction_reference.rs
│   ├── participant_outcome.rs
│   ├── partial_commit.rs
│   ├── compensation_reference.rs
│   └── outcome_verification.rs
└── verification_report.rs
```

This is a future extension subject to the accepted distributed architecture.

Ledger-services shall inspect distributed financial evidence without implementing distributed consensus, leader election, networking or replication protocols.

A cross-organisation transaction must not be reported as completely committed when evidence establishes that only one participant has committed.

### 37\. Security context

```text
security_context/
├── mod.rs
├── caller_reference.rs
├── authorised_scope.rs
├── access_evidence.rs
├── evidence_binding.rs
├── disclosure_scope.rs
├── field_visibility.rs
├── query_scope.rs
├── export_scope.rs
├── cross_book_scope.rs
├── historical_access.rs
├── privileged_access_reference.rs
├── redaction.rs
└── verification.rs
```

Ledger-services shall consume trusted access context from authorised application boundaries.

It shall not independently implement identity, RBAC, ABAC, zero-trust policy evaluation or key management.

### 37.1 Multi-organisation sovereignty

| Area              | Requirement                              |
| ----------------- | ---------------------------------------- |
| Account lookup    | Restricted to authorised financial scope |
| Journal retrieval | No cross-organisation leakage            |
| Balance queries   | Authorised accounts and Books only       |
| Reconciliation    | Compatible authorised scopes             |
| Financial history | Historical access policies respected     |
| Evidence          | Minimum necessary disclosure             |
| Exports           | Explicitly authorised financial records  |
| Diagnostics       | No confidential cross-tenant information |

Cross-Book queries shall only operate through an explicitly authorised coordination context.

A request for a particular Book must not establish access merely because the Book identifier is known.

### 38\. Resource management

```text
resource_management/
├── mod.rs
├── budget.rs
├── query_budget.rs
├── memory_budget.rs
├── computation_budget.rs
├── pagination_budget.rs
├── streaming_budget.rs
├── evidence_budget.rs
├── verification_budget.rs
├── result_budget.rs
├── progress.rs
├── cancellation.rs
├── exhaustion.rs
└── continuation.rs
```

The crate shall avoid arbitrary hardcoded architectural capacity limits.

| Resource              | Scaling approach                      |
| --------------------- | ------------------------------------- |
| Accounts              | Indexed lookup and pagination         |
| Journal entries       | Streaming and bounded retrieval       |
| Historical records    | Incremental processing                |
| Financial dimensions  | Extensible filters                    |
| Reconciliation errors | Paginated investigation               |
| Integrity findings    | Bounded result sets with continuation |
| Financial precision   | Existing arbitrary-precision Money    |
| Large reports         | Streaming financial views             |
| Concurrent queries    | External resource-aware execution     |

Physical limits and security quotas remain necessary.

A resource limit must not silently produce an incorrect financial total.

### 39\. Performance architecture

```text
performance/
├── mod.rs
├── query_cost.rs
├── query_planning.rs
├── indexed_lookup.rs
├── batch_lookup.rs
├── incremental_aggregation.rs
├── streaming_aggregation.rs
├── reusable_snapshot.rs
├── projection_selection.rs
├── incremental_reconciliation.rs
├── incremental_verification.rs
├── memory_efficiency.rs
├── result_streaming.rs
└── performance_evidence.rs
```

The service shall support resource-efficient operation from mobile devices to large organisational deployments.

Offline mobile

Bounded memory, small query batches and incremental financial reads.

Desktop

Larger financial windows and local reconciliation.

Self-hosted server

Indexed concurrent queries and consistent financial snapshots.

Distributed deployment

Partition-aware financial reads and verified replica boundaries.

Reporting and reconciliation workloads shall not unnecessarily block authoritative posting.

Billions of financial records remain a scalability objective that requires measurable performance qualification.

### 40\. Compatibility

```text
compatibility/
├── mod.rs
├── legacy_accounts.rs
├── legacy_control_accounts.rs
├── legacy_double_entry.rs
├── legacy_integrity.rs
├── legacy_state_machine.rs
├── legacy_account_types.rs
├── legacy_templates.rs
├── legacy_tolerances.rs
├── legacy_name_resolution.rs
├── legacy_error_types.rs
├── legacy_responses.rs
├── version_negotiation.rs
├── migration_requirements.rs
├── deprecation.rs
└── verification.rs
```

### 40.1 Migration requirements

Existing callers shall be inspected before interfaces are removed or changed.

The five existing functional modules shall remain the public compatibility surface until their consumers are migrated.

Historical compatibility must not preserve incorrect financial results indefinitely.

Changes affecting existing API responses shall follow the repository's API versioning decisions and executable compatibility tests.

### 41\. Diagnostics and observability

```text
diagnostics/
├── mod.rs
├── error_codes.rs
├── severity.rs
├── error_context.rs
├── correlation_reference.rs
├── query_diagnostics.rs
├── reconciliation_diagnostics.rs
├── integrity_diagnostics.rs
├── lifecycle_diagnostics.rs
├── completeness_diagnostics.rs
├── resource_diagnostics.rs
├── performance_metrics.rs
├── redaction.rs
└── remediation.rs
```

Proposed service error identifiers include:

| Identifier                 | Meaning                                             |
| -------------------------- | --------------------------------------------------- |
| LS-ACCOUNT-NOT-CONFIGURED  | Required account purpose has no eligible assignment |
| LS-ACCOUNT-AMBIGUOUS       | Multiple unresolved candidates                      |
| LS-SCOPE-MISMATCH          | Invalid financial scope                             |
| LS-INCOMPLETE-RESULT       | Required financial records unavailable              |
| LS-STALE-SNAPSHOT          | Requested consistency not satisfied                 |
| LS-RECONCILIATION-MISMATCH | Financial positions differ                          |
| LS-INTEGRITY-FAILED        | Financial verification failed                       |
| LS-INVALID-TRANSITION      | Document lifecycle transition refused               |
| LS-STALE-REVISION          | Document revision changed                           |
| LS-POSTING-NOT-CONFIRMED   | No authoritative posting receipt                    |
| LS-RESOURCE-EXHAUSTED      | Configured resource budget exceeded                 |

Final identifiers shall be reconciled with the repository's existing error conventions.

Telemetry execution remains with runtime infrastructure.

### 42\. Exact monetary requirements

The crate shall use `vimbai_common::Money` for all authoritative monetary values.

| Operation                      | Requirement                |
| ------------------------------ | -------------------------- |
| Account balance                | Exact                      |
| Debit totals                   | Exact                      |
| Credit totals                  | Exact                      |
| Reconciliation variance        | Exact                      |
| Financial movement aggregation | Exact                      |
| Historical balance             | Exact                      |
| Control-account comparison     | Exact                      |
| Financial allocation evidence  | Exact                      |
| Monetary transport             | Decimal strings            |
| Display formatting             | Applicable explicit policy |

Ledger-services shall not convert monetary values into floating-point numbers for financial decisions.

The existing diagnostic formatting that converts floating-point error totals back into `Money` shall be removed from authoritative interfaces once the corresponding exact ledger-core result types are available.

The crate shall respect ADR-012's existing Book-currency model.

Multi-currency transaction evidence may be inspected without independently changing the Book's accounting denomination.

### 43\. Concurrency and transactional integrity

Ledger-services must support concurrent financial reads and safe updates to its own service records.

| Operation                    | Required guarantee                            |
| ---------------------------- | --------------------------------------------- |
| Account lookup               | Consistent applicable account configuration   |
| General ledger read          | Declared snapshot consistency                 |
| Trial balance                | Complete compatible financial totals          |
| Reconciliation               | Both sides evaluated at compatible boundaries |
| Integrity scan               | Stable verification scope                     |
| Document approval            | Revision-aware transition                     |
| Reconciliation resolution    | Atomic status and evidence update             |
| Financial history pagination | Stable ordering                               |
| Projection inspection        | Explicit financial watermark                  |

The service shall use the database adapter's approved transactional mechanisms.

It shall not implement a global ledger lock or a second concurrency engine.

### 44\. Enterprise accounting integration

Ledger-services shall provide generic financial record services to the wider accounting ecosystem.

| Capability            | Ledger-services contribution                |
| --------------------- | ------------------------------------------- |
| General accounting    | Journals, movements and balances            |
| Accounts receivable   | Subsidiary ledger verification              |
| Accounts payable      | Control-account reconciliation              |
| Inventory             | Financial movement reconciliation           |
| Fixed assets          | Carrying-value reconciliation               |
| Payroll               | Liability reconciliation                    |
| Tax                   | Financial evidence inspection               |
| Treasury              | Financial balance and movement queries      |
| Investment            | Financial record tracing                    |
| Equity                | Historical equity movement inspection       |
| Insurance             | Financial relationship reconciliation       |
| Budgeting             | Actual financial movement evidence          |
| Costing               | Dimension-based financial views             |
| Fund accounting       | Fund-level ledger evidence                  |
| Government accounting | Public financial record verification        |
| Consolidation         | Authorised underlying ledger evidence       |
| Risk                  | Financial exposure evidence                 |
| Compliance            | Historical financial evidence               |
| Audit                 | Independently inspectable financial records |

No business domain shall be imported directly into ledger-services to implement these capabilities.

Cross-domain coordination remains the application's responsibility.

### 45\. Integration with Vimbai's wider capabilities

### 45.1 Vimbai Intelligence

Ledger-services shall provide exact financial records, historical relationships, integrity findings and reconciliation evidence.

Intelligence may interpret those results but shall not replace them with probabilistic financial values.

### 45.2 Multimodal and OCR+

Imported financial documents may be linked to journal and transaction evidence.

Ledger-services shall not perform OCR, audio interpretation or multimodal extraction.

Extracted financial information remains untrusted until processed through the applicable validation and posting workflow.

### 45.3 Audit

Ledger-services shall provide financial evidence and reproducible verification reports.

The audit domain remains responsible for audit engagements, audit planning, audit conclusions and specialised assurance workflows.

### 45.4 Compliance

Ledger-services shall expose the financial evidence required to assess applicable accounting and regulatory policies.

It shall not independently implement IFRS, IPSAS, national accounting standards or regulatory rules.

### 45.5 Monetization

Subscription policies shall remain outside ledger-services.

Financial correctness, baseline integrity and the accuracy of permitted financial results must never be weakened according to subscription tier.

### 45.6 Payment independence

Ledger-services may record and inspect evidence of financial movements.

It shall not custody customer funds, initiate bank transfers or become a payment-processing system.

### 46\. Proposed public interfaces

The following Rust interfaces illustrate the intended architecture. They are not existing repository symbols.

```rust
pub fn resolve_account(
    request: &AccountResolutionRequest,
    context: &LedgerServiceContext,
) -> Result<AccountResolution, LedgerServiceError>;
```

```rust
pub fn read_ledger(
    request: &LedgerReadRequest,
    context: &LedgerServiceContext,
) -> Result<LedgerView, LedgerServiceError>;
```

```rust
pub fn reconcile_control_account(
    request: &ReconciliationRequest,
    context: &LedgerServiceContext,
) -> Result<ReconciliationResult, LedgerServiceError>;
```

```rust
pub fn verify_financial_history(
    request: &HistoryVerificationRequest,
    context: &LedgerServiceContext,
) -> Result<FinancialVerificationReport, LedgerServiceError>;
```

```rust
pub fn transition_document(
    request: &DocumentTransitionRequest,
    context: &LedgerServiceContext,
) -> Result<DocumentTransitionResult, LedgerServiceError>;
```

Final signatures must preserve or explicitly migrate existing `Graph`, `BookScope`, `StoreError` and published service contracts.

The examples omit concrete store-access parameters for readability. They are design illustrations, not complete compilable implementations.

### 47\. Mandatory service invariants

| ID     | Requirement                                                        |
| ------ | ------------------------------------------------------------------ |
| LS-001 | No competing authoritative posting engine                          |
| LS-002 | No duplicate double-entry validator                                |
| LS-003 | No duplicate hash-chain implementation                             |
| LS-004 | No duplicate reversal validator                                    |
| LS-005 | No independent monetary representation                             |
| LS-006 | No floating-point authoritative monetary decisions                 |
| LS-007 | No silent monetary precision loss                                  |
| LS-008 | No silent truncation of financial totals                           |
| LS-009 | No incomplete result represented as complete                       |
| LS-010 | No arbitrary first-match account resolution                        |
| LS-011 | No silently invented control accounts                              |
| LS-012 | No unauthorised account resolution                                 |
| LS-013 | No cross-organisation financial leakage                            |
| LS-014 | No unauthorised historical queries                                 |
| LS-015 | No inconsistent financial snapshot represented as consistent       |
| LS-016 | No stale projection represented as current                         |
| LS-017 | No cached balance treated as independent financial truth           |
| LS-018 | No invalid stored amount silently converted to zero                |
| LS-019 | No nonzero variance represented as exact reconciliation            |
| LS-020 | No untrusted caller figures represented as independent evidence    |
| LS-021 | No fabricated financial integrity result                           |
| LS-022 | No critical integrity failure concealed by an aggregate pass rate  |
| LS-023 | No unsupported historical reconstruction claim                     |
| LS-024 | No destructive correction of posted history                        |
| LS-025 | No invalid lifecycle transition                                    |
| LS-026 | No unverified actor represented as an authorised approver          |
| LS-027 | No stale approval applied to changed document contents             |
| LS-028 | No concurrent transition history loss                              |
| LS-029 | No document represented as posted without authoritative commitment |
| LS-030 | No unauthorised reconciliation adjustment                          |
| LS-031 | No silent offline financial conflict acceptance                    |
| LS-032 | No partial distributed outcome represented as fully committed      |
| LS-033 | No unverified restoration represented as verified                  |
| LS-034 | No loss of financial identity during supported migration           |
| LS-035 | No arbitrary architectural record-count limits                     |
| LS-036 | No uncontrolled financial query resource consumption               |
| LS-037 | No confidential financial information leakage through diagnostics  |
| LS-038 | No first-party unsafe Rust                                         |
| LS-039 | No unauthorised crate dependencies                                 |
| LS-040 | No duplicate accounting policy engine                              |
| LS-041 | No duplicate audit engine                                          |
| LS-042 | No duplicate synchronization engine                                |
| LS-043 | No duplicate database implementation                               |
| LS-044 | No mandatory internet requirement for ordinary local reads         |
| LS-045 | No placeholder production implementation                           |
| LS-046 | No unapproved destructive migration                                |
| LS-047 | No competing source of financial truth                             |
| LS-048 | No financial correctness degradation based on subscription         |
| LS-049 | No unsupported regulatory compliance claims                        |
| LS-050 | No production readiness claim without executable evidence          |

### 48\. Comprehensive testing structure

```text
tests/
├── foundation.rs
├── service_context.rs
├── account_resolution.rs
├── account_ambiguity.rs
├── historical_account_resolution.rs
├── account_reference.rs
├── double_entry_delegation.rs
├── journal_read.rs
├── ledger_read.rs
├── exact_balances.rs
├── trial_balance.rs
├── subsidiary_ledgers.rs
├── control_accounts.rs
├── reconciliation.rs
├── reconciliation_errors.rs
├── reconciliation_reports.rs
├── integrity_checks.rs
├── authoritative_evidence.rs
├── history.rs
├── temporal_queries.rs
├── lifecycle.rs
├── lifecycle_concurrency.rs
├── approval_binding.rs
├── posting_receipt.rs
├── transaction_trace.rs
├── corrections.rs
├── financial_evidence.rs
├── projection_consistency.rs
├── ledger_views.rs
├── pagination.rs
├── streaming.rs
├── snapshot_consistency.rs
├── independent_verification.rs
├── financial_diagnostics.rs
├── recovery_verification.rs
├── portability.rs
├── offline_verification.rs
├── distributed_verification.rs
├── tenant_isolation.rs
├── resource_exhaustion.rs
├── compatibility.rs
├── property_tests.rs
├── regression_tests.rs
└── support/
    ├── mod.rs
    ├── fixtures.rs
    ├── books.rs
    ├── accounts.rs
    ├── journals.rs
    ├── balances.rs
    ├── reconciliation.rs
    ├── histories.rs
    ├── documents.rs
    ├── snapshots.rs
    ├── evidence.rs
    ├── generators.rs
    └── assertions.rs
```

Every integration test crate root shall also prohibit unsafe code in accordance with the repository's safety requirements.

### 48.1 Mandatory regression tests

| Scenario                                         | Expected result                                |
| ------------------------------------------------ | ---------------------------------------------- |
| Book contains more than 2,000 accounts           | Required account can still be resolved         |
| More than 2,000 reconciliation errors            | Complete summary or explicit incompleteness    |
| Multiple accounts share a purpose                | Explicit ambiguity                             |
| Account renamed                                  | Purpose resolution remains correct             |
| Missing control account                          | Explicit configuration failure                 |
| Malformed stored variance                        | Financial evidence error                       |
| Nonzero difference within tolerance              | Within-policy result, not exact reconciliation |
| Caller supplies fabricated matching totals       | Diagnostic result only                         |
| Journal history is truncated                     | Verification reports incomplete or failed      |
| Concurrent document approval                     | No lost transition history                     |
| Approved document is modified                    | Existing approval no longer sufficient         |
| Document status requests posting without receipt | Posting confirmation refused                   |
| Concurrent ledger queries and writes             | Snapshot consistency preserved                 |
| Stale projection                                 | Freshness disclosed                            |
| Cross-organisation query                         | Access refused                                 |
| Interrupted verification                         | Resumable or explicitly incomplete result      |
| Extremely large monetary values                  | Exact results within resource budgets          |
| Offline financial query                          | No unnecessary network dependency              |

### 48.2 Qualification checklist

### Ledger-services qualification

### 0/25

Account services

Purpose-based account resolution

Historical account resolution

Complete large-account retrieval

Ambiguity and missing-account handling

Financial reads

Exact ledger balances

Trial balance consistency

Arbitrary financial windows

Stable pagination and streaming

Snapshot consistency

Reconciliation and integrity

Control-account reconciliation

Explicit tolerance policies

Authoritative evidence verification

Independent history verification

Projection consistency

Lifecycle and security

Trusted actor evidence

Revision-bound approvals

Concurrent transition protection

Authoritative posting receipt binding

Organisation isolation

Resilience and qualification

Offline financial verification

Recovery verification

Portable financial history

Compatibility regression tests

Resource and performance tests

Repository-wide integration tests

 Copy qualification checklist

This checklist represents proposed qualification requirements. Unchecked items do not mean that all corresponding existing functionality is absent.

### 49\. Benchmark architecture

```text
benches/
├── account_resolution.rs
├── large_account_catalogue.rs
├── journal_queries.rs
├── ledger_streaming.rs
├── balance_aggregation.rs
├── trial_balance.rs
├── reconciliation.rs
├── integrity_scanning.rs
├── temporal_queries.rs
├── transaction_tracing.rs
├── pagination.rs
├── projection_reads.rs
├── history_verification.rs
└── resource_consumption.rs
```

Benchmarks shall measure:

| Metric                     | Purpose                            |
| -------------------------- | ---------------------------------- |
| Account-resolution latency | Efficient financial account lookup |
| Ledger query latency       | Responsive financial inspection    |
| Aggregation throughput     | Large financial windows            |
| Reconciliation throughput  | Large subsidiary ledgers           |
| Verification throughput    | Large historical records           |
| Memory consumption         | Offline and constrained devices    |
| Query completeness         | Correctness at scale               |
| Projection lag             | Financial freshness                |
| Concurrent read behaviour  | Isolation and responsiveness       |

Benchmark workload sizes shall be configurable.

No performance claim shall be published without reproducible measurements.

### 50\. Examples

```text
examples/
├── resolve_account.rs
├── read_general_ledger.rs
├── read_account_balance.rs
├── read_trial_balance.rs
├── reconcile_control_account.rs
├── inspect_financial_history.rs
├── query_historical_position.rs
├── trace_transaction.rs
├── verify_financial_integrity.rs
├── verify_restored_history.rs
└── inspect_offline_financial_state.rs
```

Examples shall demonstrate the published service interfaces without creating competing implementations.

### 51\. Dependency architecture

Application and accounting consumers

### Ledger-services

Financial reading, reconciliation, lifecycle and verification

Ledger-core

Financial integrity

Database adapter

Existing R2 exception

Common

Shared monetary and foundational types

The crate shall retain the existing permitted dependency structure.

It must not independently depend on accounting domains, identity, RBAC, ABAC, security, offline-sync, application or API-server crates.

The existing repository dependency gate shall remain mandatory:

```bash
cargo run -p xtask -- boundaries
```

Any proposed architectural exception requires explicit approval and corresponding repository documentation.

### 52\. Per-file documentation standard

Every substantive proposed source file shall have an implementation contract before its design is frozen.

| Section         | Required specification                     |
| --------------- | ------------------------------------------ |
| Identity        | Exact repository-relative source path      |
| Purpose         | Why the file exists                        |
| Status          | Existing, proposed, incomplete or verified |
| Ownership       | Authoritative responsibility               |
| Exclusions      | Responsibilities belonging elsewhere       |
| Dependencies    | Approved prerequisites                     |
| Inputs          | Types and financial semantics              |
| Outputs         | Exact results and evidence                 |
| Invariants      | Applicable LS and ledger-core guarantees   |
| Algorithms      | Deterministic processing requirements      |
| Storage         | Approved store-access requirements         |
| Concurrency     | Snapshot and revision requirements         |
| Security        | Trusted context and disclosure boundaries  |
| Errors          | Explicit failure classifications           |
| Resources       | Computational and memory requirements      |
| Compatibility   | Existing interfaces and migration          |
| Integration     | Consumers and dependencies                 |
| Verification    | Executable test requirements               |
| Acceptance      | Completion conditions                      |
| Freeze criteria | Conditions for D4 design stabilization     |

The canonical documentation location shall follow the repository's existing documentation hierarchy.

New design documents must be indexed in `docs/README.md` and pass the existing documentation gate.

### 53\. Dependency-first implementation sequence

0

Phase 0

Repository reconciliation

Inspect all affected callers, binding decisions, existing work packages and ownership.

1

Phase 1

Existing correctness defects

Remove truncated financial answers, silent zero defaults and misleading integrity results.

2

Phase 2

Foundation and context

Exact types, scope, completeness and financial consistency contracts.

3

Phase 3

Account resolution

Purpose-based lookup, ambiguity handling and legacy migration.

4

Phase 4

Financial reading

Journals, ledger windows, balances and trial balance.

5

Phase 5

Reconciliation

Authoritative control relationships, discrepancies and reproducible reports.

6

Phase 6

Financial integrity

Evidence-based verification using ledger-core.

7

Phase 7

Document lifecycle

Trusted actors, atomic revisions and committed posting receipts.

8

Phase 8

Historical financial services

Temporal queries, financial tracing and correction inspection.

9

Phase 9

Projections and scalability

Consistent snapshots, streaming and incremental financial queries.

10

Phase 10

Recovery and portability

Financial restoration, migration and offline verification.

11

Phase 11

Advanced distributed verification

Replica comparison and cross-ledger outcome evidence.

12

Phase 12

Production qualification

Integration tests, adversarial verification, benchmarks and independent review.

These are proposed implementation dependencies, not replacements for the binding repository roadmap.

### 54\. Production acceptance criteria

The expanded crate shall not be declared production-ready until the following have been demonstrated:

* All authoritative monetary results remain exact.

* Account-purpose resolution works without arbitrary record-count truncation.

* Financial queries expose completeness and consistency.

* Reconciliation uses compatible authoritative evidence.

* Financial integrity checks delegate to ledger-core.

* Document lifecycle transitions are concurrency-safe.

* Posting confirmation requires authoritative committed financial effects.

* Financial history remains inspectable and traceable.

* Offline financial reading works without unnecessary internet dependencies.

* Financial restoration and migration can be independently verified.

* Organisation isolation is demonstrated through integration tests.

* Existing published interfaces are preserved or explicitly migrated.

* Resource exhaustion produces controlled outcomes.

* No duplicate financial authority is introduced.

* Repository safety, dependency and documentation gates pass.

* Required preflight and CI checks pass.

The repository's existing preflight requirement remains applicable:

```bash
./scripts/preflight.sh
```

No failing implementation shall be submitted as completed production work.

### 55\. Enterprise ledger requirements traceability

This maps the broader ledger requirements discussed throughout this conversation to the appropriate ledger-services responsibilities.

| Enterprise objective           | Ledger-services contribution                       |
| ------------------------------ | -------------------------------------------------- |
| Atomicity                      | Inspect and verify committed financial outcomes    |
| Consistency                    | Complete financial views and reconciliation        |
| Isolation                      | Snapshot-consistent reads                          |
| Durability                     | Inspect recovered committed financial history      |
| Immutability                   | Historical inspection and verification             |
| Determinism                    | Reproducible financial results                     |
| Idempotency                    | Inspect operation identities and lifecycle retries |
| Traceability                   | Source-to-ledger financial tracing                 |
| Recoverability                 | Financial restoration verification                 |
| Independence                   | Book and organisation-scoped services              |
| Confidentiality                | Authorised financial disclosure                    |
| Verifiability                  | Evidence-based verification reports                |
| Advanced accounting            | Generic financial record services                  |
| Multi-currency                 | Currency-aware financial inspection                |
| Arbitrary precision            | Exact monetary aggregation                         |
| Advanced concurrency           | Consistent queries and lifecycle preconditions     |
| Distributed ledger             | Financial replica and outcome verification         |
| Offline-first                  | Local financial inspection                         |
| Extreme resilience             | Recovery and consistency verification              |
| Cryptographic integrity        | Coordinate ledger-core verification                |
| Architectural scalability      | Indexed, paginated and streaming reads             |
| High performance               | Incremental aggregation and verification           |
| Financial lifecycle            | Existing document state service                    |
| Intelligent integrity          | Deterministic financial diagnostics                |
| Financial time machine         | Bitemporal financial queries                       |
| Multi-organisation sovereignty | Scoped financial evidence                          |
| Regulatory extensibility       | Historical policy and evidence references          |
| Observability                  | Structured financial service diagnostics           |
| Independent testing            | Executable service qualification                   |

### 56\. Non-negotiable architectural exclusions

Ledger-services shall not independently implement the following:

| Excluded responsibility                   | Authoritative owner                    |
| ----------------------------------------- | -------------------------------------- |
| Double-entry posting engine               | Ledger-core                            |
| Monetary arithmetic engine                | Common                                 |
| Cryptographic financial commitment engine | Ledger-core                            |
| Chart-of-accounts administration          | Accounting                             |
| IFRS and IPSAS policy engine              | Accounting                             |
| Tax calculation engine                    | Tax                                    |
| Budget management                         | Budgeting                              |
| Cost accounting workflows                 | Costing                                |
| Financial statement preparation           | Accounting                             |
| Audit engagement management               | Audit                                  |
| Regulatory policy management              | Compliance                             |
| Authentication                            | Identity                               |
| RBAC                                      | RBAC                                   |
| ABAC                                      | ABAC                                   |
| Zero-trust policy management              | Security                               |
| Database engine                           | Database adapters                      |
| Database schema migration                 | Database adapters                      |
| Synchronization protocol                  | Offline-sync                           |
| Distributed consensus                     | Infrastructure                         |
| Backup execution                          | Appropriate persistence infrastructure |
| Runtime scheduling                        | Runtime and worker                     |
| OCR                                       | Multimodal and OCR+                    |
| Artificial intelligence                   | Intelligence                           |
| Subscription management                   | Monetization                           |
| Payment processing                        | Outside ledger-services                |
| HTTP server                               | Application                            |
| User interface                            | Client applications                    |

### 57\. Final target architecture

### Vimbai financial infrastructure

Individuals · Households · Businesses · Governments

Application orchestration

Authorised financial use cases

Accounting domains

Business rules and financial workflows

Platform services

Security, synchronization and infrastructure

### Financial kernel

Ledger-services

Read · Resolve · Reconcile · Trace · Inspect · Verify

Ledger-core

Validate · Preserve invariants · Commit financial meaning · Verify integrity

Common primitives

Database adapters

Conceptual responsibility architecture, not a literal crate dependency graph. Ledger-core remains store-free.

Vimbai Ledger Services shall become a powerful, exact, scalable, secure, resilient and independently verifiable financial record service layer.

Its purpose is to make the authoritative ledger understandable, accessible, reconcilable and verifiable across every supported financial environment.

Ledger-core establishes financial correctness. Ledger-services establishes reliable access to, interpretation of and evidence about that financial correctness.

Together, they shall form one unified financial kernel without competing ledgers.

### 58\. Repository evidence and document readiness

| Inspection area                    | Status                                                  |
| ---------------------------------- | ------------------------------------------------------- |
| Current main commit                | Verified                                                |
| Existing crate directory           | Verified                                                |
| Cargo manifest                     | Inspected                                               |
| All six existing Rust source files | Retrieved and examined through selected source excerpts |
| Account-resolution limitations     | Identified                                              |
| Reconciliation limitations         | Identified                                              |
| Integrity-check limitations        | Identified                                              |
| Document lifecycle limitations     | Identified                                              |
| Existing double-entry delegation   | Verified                                                |
| Dependency rules                   | Inspected                                               |
| Roadmap                            | Partially inspected                                     |
| Documentation index                | Partially inspected                                     |
| Relevant ADR summaries             | Inspected                                               |
| Complete ADR contents              | Outstanding                                             |
| All affected callers               | Outstanding                                             |
| Open pull requests and work claims | Outstanding                                             |
| Per-file implementation contracts  | Outstanding                                             |
| Independent executable testing     | Not performed                                           |

This document expands the existing crate and incorporates the enterprise ledger requirements discussed throughout this conversation.

All newly listed directories, files, interfaces and invariant identifiers are proposed design elements, not claims that they already exist.

The complete ADR contents, affected callers, existing design work packages and repository work claims still require reconciliation before this design can be certified at D4. I have not modified the repository or created a pull request.

Current status: comprehensive repository-grounded crate design draft, with D4 as the target—not yet a frozen implementation specification.
