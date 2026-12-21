### VIMBAI — Universal Banking, Bank Connectivity and Financial Reconciliation Infrastructure

### BANKING-DESIGN.md

| Property                | Specification                                                                                                             |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                                                                                    |
| Target directory        | rust/crates/domains/banking/                                                                                              |
| Cargo package           | vimbai_service_banking                                                                                                    |
| Architecture layer      | Domain                                                                                                                    |
| Implementation language | Safe Rust                                                                                                                 |
| Target design readiness | D4                                                                                                                        |
| Deployment              | Offline-first, self-hosted, cloud, distributed and federated                                                              |
| Design strategy         | Expand the existing Banking crate                                                                                         |
| Scope                   | Banking relationships, accounts, connectivity, statements, bank feeds, reconciliation and banking operations coordination |

### 1\. Actual repository inspection

I accessed the actual Vimbai repository through the Repository Manager and pinned the inspection to commit:

```text
d4f7f40b807ad8bd634440c791b87716118c6696
```

[View the actual Banking crate at the inspected commit](https://github.com/Benwellonedge28/Vimbai/tree/d4f7f40b807ad8bd634440c791b87716118c6696/rust/crates/domains/banking?utm_source=chatgpt.com).

### 1.1 Existing directory structure

```text
rust/crates/domains/banking/
├── Cargo.toml
└── src/
    ├── bank_feed.rs
    ├── currency.rs
    ├── integration.rs
    ├── lib.rs
    ├── reconciliation.rs
    └── relationship.rs
```

The Banking crate already contains substantial Rust implementation, approximately 154 KB of source code and its Cargo manifest.

There is no `BANKING-DESIGN.md` in the inspected directory.

The existing crate shall be strengthened rather than replaced with a separate V2 Banking crate.

### 1.2 Existing Cargo manifest

The actual manifest declares:

```toml
[package]
name = "vimbai_service_banking"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
vimbai_ledger_services = { path = "../../kernel/ledger-services" }
serde_json = { workspace = true }
```

The existing package identity shall be preserved.

### 1.3 Existing responsibilities

| Existing file     | Responsibility established by source                                                         |
| ----------------- | -------------------------------------------------------------------------------------------- |
| lib.rs            | Public module declarations and Safe Rust enforcement                                         |
| bank_feed.rs      | Bank connections, imported transactions, matching rules, MT940 parsing and provider webhooks |
| currency.rs       | Book currencies, exchange-rate history and conversions                                       |
| integration.rs    | Bank connection management, synchronisation and transaction reconciliation                   |
| reconciliation.rs | Bank statements, cash book entries, matching, adjustments and outstanding items              |
| relationship.rs   | Banking relationships, service quality and relationship summaries                            |

The existing crate deliberately shares bank connection and imported transaction record types between `bank_feed.rs` and `integration.rs`.

This is a valuable foundation: different interfaces must not create separate authoritative records for the same banking account or transaction.

### 2\. Existing implementation weaknesses

The following findings come from the actual source, including its documented legacy behaviours and embedded tests.

### 2.1 Bank feeds

[Source: bank_feed.rs](https://github.com/Benwellonedge28/Vimbai/blob/d4f7f40b807ad8bd634440c791b87716118c6696/rust/crates/domains/banking/src/bank_feed.rs?utm_source=chatgpt.com)

| Existing behaviour                                        | Required correction                                             |
| --------------------------------------------------------- | --------------------------------------------------------------- |
| Six predefined provider names                             | Extensible provider capability registry                         |
| Fixed 2,000-record retrieval limit                        | Complete pagination and streaming                               |
| Duplicate identification by connection and external ID    | Atomic deduplication across overlapping connections and imports |
| MT940 transaction requires a :86: narrative to be emitted | Correct parsing of transactions without optional narratives     |
| Synchronisation fetch is a stub                           | Actual provider integration with verified outcomes              |
| Placeholder account balances                              | Authoritative balance observations or explicit unavailability   |
| Missing merchant can satisfy a merchant-pattern rule      | Correct missing-data semantics                                  |
| Highest-priority matching rule wins                       | Deterministic, explainable conflict resolution                  |
| Some invalid monetary values fall back to zero            | Strict monetary validation                                      |
| Connection lookup converts storage failures into NotFound | Preserve operational error distinctions                         |

The existing balance function returns these explicitly labelled placeholder values:

```text
Available balance: 10,000
Current balance:   10,500
Pending amount:       500
Source: placeholder
```

These must never become authoritative financial information.

### 2.2 Currency service

[Source: currency.rs](https://github.com/Benwellonedge28/Vimbai/blob/d4f7f40b807ad8bd634440c791b87716118c6696/rust/crates/domains/banking/src/currency.rs?utm_source=chatgpt.com)

| Existing behaviour                               | Required correction                                        |
| ------------------------------------------------ | ---------------------------------------------------------- |
| Fifteen default currencies                       | Consume the universal Currency registry                    |
| Fifteen predefined USD-relative exchange rates   | Remove synthetic rates from production financial decisions |
| USD-centred conversion paths                     | Configurable, evidence-based currency conversion           |
| Maximum four currency crossings                  | Resource-governed conversion path selection                |
| Missing precision defaults to two decimal places | Authoritative currency precision                           |
| Fixed 2,000-record retrieval                     | Complete historical rate access                            |
| Rate alerts returned without persistence         | Durable monitoring through Automation                      |
| Conversion and formatting inside Banking         | Reconcile with Common Money, Currency, FX and Market Data  |

The existing exact-decimal arithmetic is a valuable improvement over floating-point monetary calculations and shall be preserved.

However, Banking must not become a competing global currency registry or exchange-rate calculation engine.

### 2.3 Banking integration

[Source: integration.rs](https://github.com/Benwellonedge28/Vimbai/blob/d4f7f40b807ad8bd634440c791b87716118c6696/rust/crates/domains/banking/src/integration.rs?utm_source=chatgpt.com)

The current integration service shares bank connections and imported transactions with the bank-feed service.

Existing limitations include:

* Four predefined account types: checking, savings, credit and loan.

* Duplicate connection detection using bank name and account number.

* Different connection representations depending on the service that created them.

* Synchronisation marked completed without an actual provider fetch in the inspected implementation.

* Placeholder balance responses.

* Transaction reconciliation represented through updates to imported transaction records.

* Fixed 2,000-record retrieval limits.

A canonical banking account, connection and transaction model shall replace these inconsistencies.

### 2.4 Bank reconciliation

[Source: reconciliation.rs](https://github.com/Benwellonedge28/Vimbai/blob/d4f7f40b807ad8bd634440c791b87716118c6696/rust/crates/domains/banking/src/reconciliation.rs?utm_source=chatgpt.com)

The source explicitly documents the following inherited behaviours.

| Existing behaviour                                                                        | Required correction                                 |
| ----------------------------------------------------------------------------------------- | --------------------------------------------------- |
| Bank errors subtracted from both reconciliation sides                                     | Correct side-specific adjustment treatment          |
| Unpresented cheques always zero                                                           | Calculate from authoritative outstanding items      |
| Uncredited deposits always zero                                                           | Calculate from authoritative outstanding items      |
| Matching uses a fixed one-cent tolerance                                                  | Currency-aware, policy-governed matching            |
| Matching searches cash book entries across the Book rather than only the relevant account | Mandatory account and currency isolation            |
| Missing reference prevents automatic matching                                             | Support multiple evidence-based matching strategies |
| Outstanding items derived from the last reconciliation                                    | Current and historical outstanding-item queries     |
| Nine predefined statement-line types                                                      | Extensible banking transaction classifications      |
| Missing amounts may become zero                                                           | Reject incomplete authoritative monetary records    |

These behaviours must not be preserved merely because they existed in the earlier service.

### 2.5 Banking relationships

[Source: relationship.rs](https://github.com/Benwellonedge28/Vimbai/blob/d4f7f40b807ad8bd634440c791b87716118c6696/rust/crates/domains/banking/src/relationship.rs?utm_source=chatgpt.com)

The existing relationship service supports bank relationships, service-quality metrics and relationship summaries.

Its inspected source also establishes:

* Four predefined relationship statuses.

* A fixed one-to-five rating scale.

* Missing ratings defaulting to three.

* Missing relationship status defaulting to active.

* Fixed 2,000-record retrieval limits.

* Bank identity represented through bank names.

These shall evolve into canonical financial institution identities, explicit relationship lifecycle management and configurable service-quality assessments.

### 3\. Purpose of the Banking crate

Vimbai Banking shall become the authoritative domain for managing an individual's or organisation's relationships with banks and other financial institutions, understanding external financial account activity, and reconciling that activity against authoritative accounting records.

It shall support everything from a person manually recording a bank statement on an offline mobile device to a multinational organisation reconciling millions of transactions across thousands of financial accounts.

Vimbai Banking shall not require Vimbai itself to become a bank, payment processor, financial custodian or money-transfer intermediary.

Vimbai shall support independent relationships with financial institutions worldwide while preserving the user's control over financial information.

### 4\. Universal banking coverage

| Institution category                 | Supported scope                                              |
| ------------------------------------ | ------------------------------------------------------------ |
| Commercial banks                     | Personal and business accounts                               |
| Central banks                        | Institutional accounts and applicable settlement information |
| Investment banks                     | Banking relationships and account observations               |
| Development banks                    | Financing and institutional accounts                         |
| Cooperative banks                    | Member and cooperative accounts                              |
| Credit unions                        | Savings, credit and member accounts                          |
| Microfinance institutions            | Deposits, loans and financial relationships                  |
| Islamic banks                        | Sharia-compliant banking products                            |
| Digital banks                        | Digital financial accounts                                   |
| Postal banks                         | Postal savings and banking services                          |
| Mobile money providers               | Wallet balances and transaction records                      |
| Electronic money institutions        | Electronic money accounts                                    |
| Payment service providers            | Merchant accounts and settlement records                     |
| Brokerage institutions               | Cash and settlement account references                       |
| Custodial institutions               | Custody account references and observations                  |
| International financial institutions | Multinational financial relationships                        |
| Government banking institutions      | Public-sector banking accounts                               |
| Community financial institutions     | Community savings and credit relationships                   |
| Custom institutions                  | Validated user-defined financial institutions                |

No country, currency, institution category or economic sector shall be excluded merely because it is not supported by a particular commercial banking API.

For Zimbabwe, for example, users shall be able to maintain conventional bank accounts and mobile money accounts even where automated connectivity is unavailable.

Manual and offline banking shall remain first-class capabilities.

### 5\. Fundamental architectural principles

| Principle                 | Requirement                                               |
| ------------------------- | --------------------------------------------------------- |
| Universal                 | Support financial institutions worldwide                  |
| Sovereign                 | No compulsory dependence on central Vimbai services       |
| Offline-first             | Statements and reconciliation work without internet       |
| Exact                     | Authoritative monetary arithmetic                         |
| Secure                    | Zero-trust access and protected credentials               |
| Deterministic             | Reproducible matching and reconciliation                  |
| Historically reproducible | Preserve statements, observations and corrections         |
| Extensible                | Add institutions and providers without rewriting Banking  |
| Resilient                 | Isolate institution, connection and organisation failures |
| Idempotent                | Prevent duplicate imported and accounting effects         |
| Auditable                 | Preserve evidence and reconciliation decisions            |
| Interoperable             | Support international and local banking formats           |
| Privacy-first             | Minimise disclosure of financial information              |
| Scalable                  | Mobile devices through distributed organisations          |
| Modular                   | No duplication of specialist crates                       |
| Safe                      | Safe Rust implementation                                  |
| Non-custodial             | No compulsory custody or transfer of user funds           |

### 6\. Comprehensive proposed directory structure

### 6.1 Crate root

```text
rust/crates/domains/banking/
├── Cargo.toml
├── README.md
├── BANKING-DESIGN.md
├── CHANGELOG.md
├── SECURITY.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── CONFORMANCE.md
├── src/
├── contracts/
├── schemas/
├── data/
├── docs/
├── examples/
├── tests/
└── benches/
```

### 6.2 Main source structure

```text
src/
├── lib.rs
├── error.rs
├── foundation/
├── context/
├── configuration/
├── institutions/
├── identifiers/
├── jurisdictions/
├── relationship/
├── accounts/
├── account_products/
├── ownership/
├── mandates/
├── balances/
├── transactions/
├── statements/
├── cashbook/
├── bank_feed/
├── integration/
├── providers/
├── connectivity/
├── consent/
├── credentials/
├── imports/
├── exports/
├── normalisation/
├── deduplication/
├── classification/
├── matching/
├── reconciliation/
├── adjustments/
├── outstanding/
├── exceptions/
├── disputes/
├── returns/
├── reversals/
├── transfers/
├── settlement/
├── clearing/
├── payment_references/
├── collections/
├── cheques/
├── standing_orders/
├── direct_debits/
├── bank_charges/
├── interest/
├── deposits/
├── overdrafts/
├── credit_facilities/
├── guarantees/
├── trade_finance/
├── correspondent_banking/
├── mobile_money/
├── electronic_money/
├── islamic_banking/
├── cash_management/
├── cash_pooling/
├── virtual_accounts/
├── merchant_banking/
├── currency/
├── foreign_exchange/
├── service_quality/
├── relationship_analytics/
├── monitoring/
├── notifications/
├── automation_integration/
├── intelligence_integration/
├── accounting_integration/
├── ledger_integration/
├── treasury_integration/
├── risk_integration/
├── compliance_integration/
├── audit_integration/
├── reporting_integration/
├── economic_events/
├── security_integration/
├── privacy/
├── evidence/
├── history/
├── validation/
├── persistence/
├── concurrency/
├── idempotency/
├── recovery/
├── resources/
├── offline/
├── synchronisation/
├── distributed/
├── federation/
├── interoperability/
├── migration/
├── compatibility/
└── diagnostics/
```

The existing five functional modules shall be expanded into structured directories rather than discarded.

All structures below are proposed target architecture, not claims that the corresponding files already exist.

### 7\. Foundation

```text
src/foundation/
├── mod.rs
├── banking_id.rs
├── institution_id.rs
├── bank_account_id.rs
├── connection_id.rs
├── statement_id.rs
├── transaction_id.rs
├── observation_id.rs
├── reconciliation_id.rs
├── match_id.rs
├── banking_reference.rs
├── revision.rs
├── effective_time.rs
├── banking_status.rs
├── invariants.rs
└── extensions.rs
```

Banking identities shall reuse Vimbai's authoritative identity primitives.

An external bank account identifier shall not automatically become the internal Vimbai account identity.

Banking shall distinguish:

* Financial institution identity.

* External account identity.

* Internal banking account identity.

* Accounting account identity.

* Provider connection identity.

* External transaction identity.

* Imported observation identity.

* Reconciliation identity.

These identities describe different responsibilities and must not be conflated.

### 8\. Banking context and configuration

```text
src/context/
├── mod.rs
├── banking_context.rs
├── book_context.rs
├── organisation_context.rs
├── institution_context.rs
├── account_context.rs
├── currency_context.rs
├── jurisdiction_context.rs
├── temporal_context.rs
├── authority_context.rs
├── provider_context.rs
└── confidentiality_context.rs

src/configuration/
├── mod.rs
├── banking_configuration.rs
├── institution_configuration.rs
├── account_configuration.rs
├── connection_configuration.rs
├── matching_configuration.rs
├── reconciliation_configuration.rs
├── retention_configuration.rs
├── resource_configuration.rs
├── configuration_validation.rs
└── configuration_revision.rs
```

Every banking operation shall establish its applicable Book, organisation, financial account, currency and authority.

### 9\. Financial institutions

```text
src/institutions/
├── mod.rs
├── institution.rs
├── institution_definition.rs
├── institution_registry.rs
├── institution_classification.rs
├── institution_identity.rs
├── institution_name.rs
├── institution_alias.rs
├── institution_status.rs
├── institution_capability.rs
├── institution_jurisdiction.rs
│
├── categories/
│   ├── mod.rs
│   ├── commercial_bank.rs
│   ├── central_bank.rs
│   ├── development_bank.rs
│   ├── cooperative_bank.rs
│   ├── credit_union.rs
│   ├── microfinance.rs
│   ├── digital_bank.rs
│   ├── mobile_money_provider.rs
│   ├── electronic_money_provider.rs
│   ├── payment_service_provider.rs
│   └── custom_institution.rs
│
├── branches/
│   ├── mod.rs
│   ├── branch.rs
│   ├── branch_identity.rs
│   ├── branch_location_reference.rs
│   ├── branch_capabilities.rs
│   └── branch_lifecycle.rs
│
└── lifecycle/
    ├── mod.rs
    ├── institution_registration.rs
    ├── institution_rename.rs
    ├── institution_merger.rs
    ├── institution_acquisition.rs
    ├── institution_closure.rs
    └── successor_institution.rs
```

Institution records shall preserve historical identities through mergers, renaming, restructuring and closure.

Vimbai shall support every documented financial institution for which reliable and legally usable reference data is available.

It shall not claim that a bundled institution catalogue contains every institution worldwide when no such completeness has been established.

### 10\. Banking identifiers

```text
src/identifiers/
├── mod.rs
├── identifier.rs
├── identifier_namespace.rs
├── identifier_registry.rs
├── account_identifier.rs
├── institution_identifier.rs
├── branch_identifier.rs
├── identifier_validation.rs
│
├── international/
│   ├── mod.rs
│   ├── iban.rs
│   ├── bic.rs
│   ├── lei_reference.rs
│   └── international_account_reference.rs
│
├── national/
│   ├── mod.rs
│   ├── routing_number.rs
│   ├── sort_code.rs
│   ├── branch_code.rs
│   ├── clearing_code.rs
│   ├── national_account_number.rs
│   └── national_identifier_profile.rs
│
└── custom/
    ├── mod.rs
    ├── custom_identifier.rs
    ├── custom_namespace.rs
    └── custom_validation_profile.rs
```

Relevant standards include ISO 13616 for IBAN, ISO 9362 for BIC and ISO 17442 for LEI.

National identifier schemes shall be extensible.

A valid checksum shall not be treated as proof that an account exists or belongs to a particular person.

### 11\. Jurisdiction integration

```text
src/jurisdictions/
├── mod.rs
├── jurisdiction_reference.rs
├── banking_jurisdiction_profile.rs
├── institution_registration_reference.rs
├── banking_licence_reference.rs
├── deposit_protection_reference.rs
├── regulatory_authority_reference.rs
├── cross_border_profile.rs
└── jurisdiction_history.rs
```

The Common Jurisdiction crate shall own country, territory and legal jurisdiction definitions.

Banking shall own banking-specific associations and reference information.

Regulatory interpretation shall remain with the appropriate compliance infrastructure.

### 12\. Banking relationships

The existing `relationship.rs` shall be expanded.

```text
src/relationship/
├── mod.rs
├── banking_relationship.rs
├── relationship_definition.rs
├── relationship_owner.rs
├── relationship_scope.rs
├── relationship_status.rs
├── relationship_manager.rs
├── relationship_contact.rs
├── relationship_service.rs
├── relationship_agreement_reference.rs
├── relationship_review.rs
├── relationship_history.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── prospective_relationship.rs
│   ├── relationship_activation.rs
│   ├── relationship_suspension.rs
│   ├── dormant_relationship.rs
│   ├── relationship_termination.rs
│   └── relationship_reactivation.rs
│
└── portfolio/
    ├── mod.rs
    ├── relationship_portfolio.rs
    ├── institution_exposure_reference.rs
    ├── service_inventory.rs
    ├── relationship_summary.rs
    └── relationship_concentration_reference.rs
```

Banking relationships shall support individuals, households, communities, companies, governments and international organisations.

A relationship need not contain an active bank account.

### 13\. Banking accounts

```text
src/accounts/
├── mod.rs
├── bank_account.rs
├── account_definition.rs
├── account_registry.rs
├── account_identity.rs
├── account_name.rs
├── account_classification.rs
├── account_currency.rs
├── account_status.rs
├── account_capability.rs
├── account_restriction.rs
├── account_mapping.rs
├── account_history.rs
│
├── categories/
│   ├── mod.rs
│   ├── current_account.rs
│   ├── savings_account.rs
│   ├── deposit_account.rs
│   ├── credit_account.rs
│   ├── loan_account.rs
│   ├── overdraft_account.rs
│   ├── foreign_currency_account.rs
│   ├── multicurrency_account.rs
│   ├── escrow_account.rs
│   ├── trust_account.rs
│   ├── settlement_account.rs
│   ├── correspondent_account.rs
│   ├── merchant_account.rs
│   ├── mobile_wallet.rs
│   ├── virtual_account.rs
│   └── custom_account.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── account_registration.rs
│   ├── account_activation.rs
│   ├── account_suspension.rs
│   ├── account_restriction_change.rs
│   ├── dormant_account.rs
│   ├── account_closure.rs
│   └── account_archival.rs
│
└── mapping/
    ├── mod.rs
    ├── accounting_account_reference.rs
    ├── currency_mapping.rs
    ├── ledger_mapping_reference.rs
    ├── mapping_validation.rs
    └── mapping_history.rs
```

Banking account categories shall be registry-based rather than restricted to the four existing account types.

### 13.1 Banking account versus accounting account

| Banking account                          | Accounting account                                    |
| ---------------------------------------- | ----------------------------------------------------- |
| Represents an external financial account | Represents an accounting classification               |
| Has an institution and external identity | Belongs to a chart of accounts                        |
| Contains externally observed balances    | Contains authoritative ledger-derived balances        |
| May receive bank statements              | Receives accounting entries                           |
| Can have multiple provider connections   | Can receive postings from multiple authorised sources |

A mapping between the two shall be explicit, versioned and validated.

### 14\. Banking products

```text
src/account_products/
├── mod.rs
├── banking_product.rs
├── product_definition.rs
├── product_registry.rs
├── product_classification.rs
├── product_terms_reference.rs
├── product_currency.rs
├── product_eligibility_reference.rs
├── product_fee_reference.rs
├── product_interest_reference.rs
├── product_lifecycle.rs
└── product_history.rs
```

Banking shall maintain product-specific operational information.

Financial Instruments shall own reusable instrument definitions.

Contracts shall own authoritative contractual definitions.

### 15\. Ownership and mandates

```text
src/ownership/
├── mod.rs
├── account_holder_reference.rs
├── beneficial_owner_reference.rs
├── joint_account_reference.rs
├── trustee_reference.rs
├── nominee_reference.rs
├── authorised_signatory_reference.rs
└── ownership_history.rs

src/mandates/
├── mod.rs
├── banking_mandate.rs
├── mandate_scope.rs
├── mandate_authority_reference.rs
├── signatory_requirement.rs
├── joint_authorisation.rs
├── transaction_limit_reference.rs
├── mandate_expiry.rs
├── mandate_revocation.rs
└── mandate_evidence.rs
```

Banking shall consume authoritative identity, ownership and security information.

It shall not create an independent identity or permission system.

A banking mandate recorded in Vimbai does not itself grant authority at an external bank.

### 16\. Banking balances

```text
src/balances/
├── mod.rs
├── balance_observation.rs
├── balance_type.rs
├── balance_source.rs
├── balance_timestamp.rs
├── balance_currency.rs
├── balance_snapshot.rs
├── balance_history.rs
├── balance_freshness.rs
├── balance_validation.rs
│
├── categories/
│   ├── mod.rs
│   ├── current_balance.rs
│   ├── available_balance.rs
│   ├── booked_balance.rs
│   ├── pending_balance.rs
│   ├── opening_balance.rs
│   ├── closing_balance.rs
│   ├── restricted_balance.rs
│   ├── reserved_balance.rs
│   ├── value_dated_balance.rs
│   └── credit_available.rs
│
└── comparison/
    ├── mod.rs
    ├── ledger_balance_reference.rs
    ├── balance_difference.rs
    ├── balance_comparison.rs
    ├── balance_discrepancy.rs
    └── balance_comparison_evidence.rs
```

Every external balance shall identify its source, observation time, currency and applicable account.

### Illustrative banking account

Demonstration data — not a live bank account

Bank statement balance

### $12,450

Ledger balance

### $12,150

Unadjusted difference

$300

Unpresented payments

−$500

Deposits in transit

+$200

Adjusted bank balance $12,150

Remaining difference

$0

A stale balance must be identified as stale.

An unavailable balance must be identified as unavailable.

Neither shall be replaced with fabricated numbers.

### 17\. Banking transactions

```text
src/transactions/
├── mod.rs
├── bank_transaction.rs
├── transaction_observation.rs
├── transaction_identity.rs
├── transaction_reference.rs
├── transaction_amount.rs
├── transaction_currency.rs
├── transaction_direction.rs
├── transaction_status.rs
├── transaction_description.rs
├── transaction_counterparty.rs
├── transaction_channel.rs
├── transaction_source.rs
├── transaction_metadata.rs
├── transaction_history.rs
│
├── temporal/
│   ├── mod.rs
│   ├── transaction_date.rs
│   ├── booking_date.rs
│   ├── value_date.rs
│   ├── settlement_date.rs
│   ├── observation_time.rs
│   └── import_time.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── pending_transaction.rs
│   ├── booked_transaction.rs
│   ├── settled_transaction.rs
│   ├── cancelled_transaction.rs
│   ├── returned_transaction.rs
│   ├── reversed_transaction.rs
│   ├── disputed_transaction.rs
│   └── corrected_transaction.rs
│
└── relationships/
    ├── mod.rs
    ├── predecessor_transaction.rs
    ├── successor_transaction.rs
    ├── pending_to_booked.rs
    ├── reversal_reference.rs
    ├── fee_reference.rs
    └── related_transaction.rs
```

A bank transaction is an external financial observation.

It shall not automatically be considered an authoritative accounting entry.

Banking transaction status and reconciliation status shall be separate concepts.

A transaction can be booked at the bank but remain unreconciled in Vimbai.

### 18\. Bank statements

```text
src/statements/
├── mod.rs
├── bank_statement.rs
├── statement_identity.rs
├── statement_period.rs
├── statement_sequence.rs
├── statement_currency.rs
├── statement_source.rs
├── statement_line.rs
├── statement_balance.rs
├── statement_totals.rs
├── statement_metadata.rs
├── statement_validation.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── statement_import.rs
│   ├── statement_acceptance.rs
│   ├── statement_correction.rs
│   ├── statement_supersession.rs
│   └── statement_archival.rs
│
├── continuity/
│   ├── mod.rs
│   ├── opening_balance_validation.rs
│   ├── closing_balance_validation.rs
│   ├── sequence_validation.rs
│   ├── missing_statement.rs
│   ├── overlapping_statement.rs
│   └── statement_gap.rs
│
└── evidence/
    ├── mod.rs
    ├── source_document_reference.rs
    ├── source_digest_reference.rs
    ├── statement_provenance.rs
    └── statement_import_receipt.rs
```

For a statement using an account-holder signed-amount convention:

B_{\\text{closing}}
=
B_{\\text{opening}}
+
\\sum_{i=1}^{n}T_i

The applicable sign convention shall be explicitly normalised before validation.

Original statements shall remain available as evidence even when corrected or superseded.

### 19\. Cash book integration

```text
src/cashbook/
├── mod.rs
├── cashbook_reference.rs
├── cashbook_account_mapping.rs
├── cashbook_entry_reference.rs
├── cashbook_snapshot.rs
├── cashbook_balance_reference.rs
├── cashbook_transaction_query.rs
├── cashbook_outstanding_reference.rs
├── cashbook_source_watermark.rs
├── cashbook_reconciliation_view.rs
└── legacy_cashbook_adapter.rs
```

The existing `BANK_REC_CASH_ENTRY` representation shall be reconciled with authoritative ledger-derived cash book information.

Banking shall not maintain a competing financial ledger.

Imported cash book records may be retained as migration evidence or reconciliation inputs, but they must not silently become authoritative ledger entries.

### 20\. Bank feeds

The existing `bank_feed.rs` shall be expanded.

```text
src/bank_feed/
├── mod.rs
├── bank_feed.rs
├── feed_definition.rs
├── feed_registry.rs
├── feed_connection.rs
├── feed_transaction.rs
├── feed_batch.rs
├── feed_cursor.rs
├── feed_watermark.rs
├── feed_status.rs
├── feed_history.rs
│
├── ingestion/
│   ├── mod.rs
│   ├── ingestion_request.rs
│   ├── ingestion_pipeline.rs
│   ├── raw_observation.rs
│   ├── normalised_observation.rs
│   ├── ingestion_validation.rs
│   ├── ingestion_checkpoint.rs
│   └── ingestion_receipt.rs
│
├── rules/
│   ├── mod.rs
│   ├── feed_rule.rs
│   ├── rule_condition.rs
│   ├── rule_priority.rs
│   ├── rule_action_reference.rs
│   ├── rule_evaluation.rs
│   ├── rule_conflict.rs
│   └── rule_explanation.rs
│
├── webhooks/
│   ├── mod.rs
│   ├── webhook_event.rs
│   ├── webhook_verification_reference.rs
│   ├── webhook_replay_detection.rs
│   ├── webhook_deduplication.rs
│   ├── webhook_processing.rs
│   └── webhook_receipt.rs
│
└── synchronisation/
    ├── mod.rs
    ├── feed_sync_request.rs
    ├── feed_sync_session.rs
    ├── incremental_sync.rs
    ├── historical_sync.rs
    ├── feed_gap_recovery.rs
    └── feed_sync_receipt.rs
```

General workflow rules shall reuse Automation where appropriate.

Banking-specific matching and classification semantics shall remain within Banking.

### 21\. Banking integration and provider architecture

```text
src/integration/
├── mod.rs
├── banking_connection.rs
├── connection_definition.rs
├── connection_registry.rs
├── connection_capability.rs
├── connection_status.rs
├── connection_health.rs
├── connection_lifecycle.rs
├── connection_history.rs
├── account_discovery.rs
├── account_linking.rs
├── connection_sync.rs
├── connection_disconnect.rs
└── legacy_integration_adapter.rs

src/providers/
├── mod.rs
├── provider.rs
├── provider_id.rs
├── provider_descriptor.rs
├── provider_registry.rs
├── provider_capabilities.rs
├── provider_version.rs
├── provider_error.rs
├── provider_availability.rs
│
├── contracts/
│   ├── mod.rs
│   ├── account_discovery.rs
│   ├── account_balance.rs
│   ├── transaction_fetch.rs
│   ├── statement_fetch.rs
│   ├── consent_management.rs
│   └── provider_reconciliation.rs
│
└── profiles/
    ├── mod.rs
    ├── direct_bank.rs
    ├── open_banking.rs
    ├── aggregator.rs
    ├── mobile_money.rs
    ├── file_based.rs
    ├── manual.rs
    └── custom_provider.rs
```

Actual provider HTTP clients, authentication exchanges and network transport shall reside in approved adapters.

Banking shall define the capability contracts and coordinate their domain-level use.

### 21.1 Proposed provider interface

```rust
pub trait BankingProvider {
    fn capabilities(&self) -> ProviderCapabilities;

    fn discover_accounts(
        &self,
        request: &AccountDiscoveryRequest,
    ) -> Result<AccountDiscoveryResult, ProviderError>;

    fn fetch_balances(
        &self,
        request: &BalanceRequest,
    ) -> Result<BalanceResult, ProviderError>;

    fn fetch_transactions(
        &self,
        request: &TransactionRequest,
    ) -> Result<TransactionPage, ProviderError>;

    fn fetch_statements(
        &self,
        request: &StatementRequest,
    ) -> Result<StatementPage, ProviderError>;
}
```

This is a conceptual interface. Its final synchronous or asynchronous form shall be reconciled with Vimbai's runtime contracts.

No provider shall be considered operational merely because its name appears in a registry.

### 22\. Connectivity

```text
src/connectivity/
├── mod.rs
├── connectivity_profile.rs
├── connectivity_status.rs
├── connection_availability.rs
├── connection_requirements.rs
├── connection_failure.rs
├── connection_backoff_reference.rs
├── provider_rate_limit.rs
├── provider_maintenance.rs
├── connectivity_recovery.rs
└── connectivity_evidence.rs
```

Provider failure must not prevent users from accessing previously imported statements or performing local reconciliation.

### 23\. Consent and credentials

```text
src/consent/
├── mod.rs
├── banking_consent.rs
├── consent_scope.rs
├── consent_purpose.rs
├── consent_grant.rs
├── consent_expiry.rs
├── consent_revocation.rs
├── consent_renewal.rs
├── consent_validation.rs
└── consent_evidence.rs

src/credentials/
├── mod.rs
├── credential_reference.rs
├── credential_scope.rs
├── credential_availability.rs
├── credential_expiry.rs
├── credential_rotation_reference.rs
├── credential_revocation_reference.rs
└── credential_access_evidence.rs
```

Banking shall not store raw banking passwords, API secrets or access tokens in ordinary financial records.

Credentials shall be managed through authoritative security infrastructure.

Read-only access shall be the preferred capability for account aggregation and reconciliation.

### 24\. Universal statement imports

```text
src/imports/
├── mod.rs
├── import_request.rs
├── import_session.rs
├── import_format.rs
├── format_detection.rs
├── import_validation.rs
├── import_mapping.rs
├── import_checkpoint.rs
├── import_error.rs
├── import_receipt.rs
│
├── structured/
│   ├── mod.rs
│   ├── csv.rs
│   ├── json.rs
│   ├── xml.rs
│   ├── spreadsheet.rs
│   ├── ofx.rs
│   └── qif.rs
│
├── swift/
│   ├── mod.rs
│   ├── mt940.rs
│   ├── mt942.rs
│   ├── mt950.rs
│   ├── swift_field_mapping.rs
│   └── swift_validation.rs
│
├── iso20022/
│   ├── mod.rs
│   ├── camt052.rs
│   ├── camt053.rs
│   ├── camt054.rs
│   ├── message_version.rs
│   └── message_mapping.rs
│
├── documents/
│   ├── mod.rs
│   ├── pdf_reference.rs
│   ├── image_reference.rs
│   ├── scanned_statement.rs
│   ├── multimodal_result.rs
│   └── extraction_review.rs
│
└── custom/
    ├── mod.rs
    ├── custom_import_profile.rs
    ├── column_mapping.rs
    ├── field_transformation.rs
    └── mapping_validation.rs
```

Where general file parsing belongs to another crate, these modules shall consume parsed representations rather than duplicate parsers.

### 24.1 Supported import channels

| Channel        | Target capability                       |
| -------------- | --------------------------------------- |
| CSV            | Configurable column mapping             |
| Excel          | Structured statement imports            |
| OFX            | Financial transaction interchange       |
| QIF            | Legacy personal finance migration       |
| MT940          | Customer statement imports              |
| MT942          | Interim transaction reports             |
| MT950          | Statement message imports               |
| CAMT.052       | Account reports                         |
| CAMT.053       | Account statements                      |
| CAMT.054       | Debit and credit notifications          |
| PDF            | Statement extraction through Multimodal |
| Images         | Scanned statement extraction            |
| Manual entry   | Offline banking                         |
| Provider API   | Direct or aggregated connectivity       |
| Custom formats | Institution-specific mapping profiles   |

Vimbai shall help users migrate from existing banking systems, spreadsheets, accounting software and physical records.

### 25\. Banking data normalisation

```text
src/normalisation/
├── mod.rs
├── normalisation_pipeline.rs
├── amount_normalisation.rs
├── sign_normalisation.rs
├── currency_normalisation.rs
├── date_normalisation.rs
├── reference_normalisation.rs
├── counterparty_normalisation.rs
├── description_normalisation.rs
├── status_normalisation.rs
├── identifier_normalisation.rs
├── normalisation_profile.rs
└── normalisation_evidence.rs
```

Different institutions represent transactions differently.

For example, a withdrawal may appear as:

```text
-500.00
500.00 DR
Debit: 500.00
Withdrawal: 500.00
```

Banking shall convert these into a consistent representation while preserving the original observation.

No malformed amount shall silently become zero.

### 26\. Deduplication

```text
src/deduplication/
├── mod.rs
├── duplicate_detection.rs
├── external_identity_match.rs
├── canonical_fingerprint.rs
├── statement_duplicate.rs
├── transaction_duplicate.rs
├── overlapping_feed.rs
├── cross_connection_duplicate.rs
├── probable_duplicate.rs
├── duplicate_conflict.rs
├── duplicate_resolution.rs
└── duplicate_evidence.rs
```

Deduplication shall distinguish:

| Situation                                           | Treatment                                      |
| --------------------------------------------------- | ---------------------------------------------- |
| Same provider transaction ID and same account       | Recover existing observation where appropriate |
| Same transaction imported through CSV and API       | Identify overlapping observations              |
| Same amount and date but different genuine payments | Preserve both transactions                     |
| Pending transaction becomes booked                  | Link lifecycle observations                    |
| Provider corrects an existing transaction           | Preserve correction history                    |
| Conflicting material information                    | Require reconciliation                         |

A fingerprint alone must not cause two legitimate identical-value transactions to be merged.

### 27\. Banking classification

```text
src/classification/
├── mod.rs
├── transaction_classification.rs
├── classification_registry.rs
├── classification_profile.rs
├── transaction_channel.rs
├── transaction_purpose.rs
├── bank_transaction_code.rs
├── merchant_category_reference.rs
├── counterparty_classification.rs
├── classification_rule.rs
├── classification_result.rs
└── classification_evidence.rs
```

Banking shall support classifications including deposits, withdrawals, transfers, fees, interest, card purchases, cheques, direct debits, standing orders, refunds, reversals, settlement transactions and custom banking transaction types.

Banking classifications shall not determine final accounting recognition without the applicable Accounting rules.

### 28\. Advanced transaction matching

```text
src/matching/
├── mod.rs
├── match_request.rs
├── match_context.rs
├── match_candidate.rs
├── match_result.rs
├── match_status.rs
├── match_policy.rs
├── match_explanation.rs
│
├── strategies/
│   ├── mod.rs
│   ├── exact_reference.rs
│   ├── exact_amount.rs
│   ├── date_window.rs
│   ├── counterparty_match.rs
│   ├── description_match.rs
│   ├── external_identifier.rs
│   ├── settlement_reference.rs
│   ├── transfer_reference.rs
│   ├── invoice_reference.rs
│   └── combined_evidence.rs
│
├── cardinality/
│   ├── mod.rs
│   ├── one_to_one.rs
│   ├── one_to_many.rs
│   ├── many_to_one.rs
│   ├── many_to_many.rs
│   ├── partial_match.rs
│   └── grouped_match.rs
│
├── tolerance/
│   ├── mod.rs
│   ├── amount_tolerance.rs
│   ├── date_tolerance.rs
│   ├── currency_tolerance.rs
│   ├── rounding_difference.rs
│   └── tolerance_policy.rs
│
├── scoring/
│   ├── mod.rs
│   ├── match_score.rs
│   ├── scoring_profile.rs
│   ├── confidence_assessment.rs
│   ├── ambiguity_detection.rs
│   └── score_explanation.rs
│
└── resolution/
    ├── mod.rs
    ├── automatic_match.rs
    ├── suggested_match.rs
    ├── manual_match.rs
    ├── match_confirmation.rs
    ├── match_rejection.rs
    ├── match_release.rs
    └── match_conflict.rs
```

### 28.1 Matching relationships

### Supported reconciliation matching patterns

One-to-one

One-to-many

Many-to-one

Many-to-many

Bank transactionsAccounting entries

Every confirmed match shall preserve its supporting evidence.

Ambiguous matches shall remain suggestions unless an approved deterministic policy establishes a unique acceptable match.

Matching shall never cross unrelated accounts or currencies without an explicit validated relationship.

### 29\. Bank reconciliation

The existing `reconciliation.rs` shall become the authoritative banking reconciliation module.

```text
src/reconciliation/
├── mod.rs
├── bank_reconciliation.rs
├── reconciliation_definition.rs
├── reconciliation_context.rs
├── reconciliation_scope.rs
├── reconciliation_period.rs
├── reconciliation_snapshot.rs
├── reconciliation_status.rs
├── reconciliation_policy.rs
├── reconciliation_result.rs
│
├── preparation/
│   ├── mod.rs
│   ├── statement_selection.rs
│   ├── ledger_snapshot_selection.rs
│   ├── opening_balance.rs
│   ├── closing_balance.rs
│   ├── reconciliation_population.rs
│   └── completeness_validation.rs
│
├── execution/
│   ├── mod.rs
│   ├── automatic_reconciliation.rs
│   ├── manual_reconciliation.rs
│   ├── incremental_reconciliation.rs
│   ├── continuous_reconciliation.rs
│   ├── historical_reconciliation.rs
│   └── batch_reconciliation.rs
│
├── differences/
│   ├── mod.rs
│   ├── reconciliation_difference.rs
│   ├── timing_difference.rs
│   ├── bank_error.rs
│   ├── book_error.rs
│   ├── missing_transaction.rs
│   ├── duplicate_transaction.rs
│   ├── foreign_exchange_difference.rs
│   └── unexplained_difference.rs
│
├── completion/
│   ├── mod.rs
│   ├── reconciliation_validation.rs
│   ├── reconciliation_review.rs
│   ├── reconciliation_approval.rs
│   ├── reconciliation_finalisation.rs
│   ├── reconciliation_reopening.rs
│   └── reconciliation_certificate.rs
│
└── history/
    ├── mod.rs
    ├── reconciliation_revision.rs
    ├── reconciliation_history.rs
    ├── reconciliation_comparison.rs
    └── historical_reconstruction.rs
```

### 29.1 Correct reconciliation mathematics

The adjusted bank balance shall reflect applicable bank-side timing differences and corrections.

B_a=B_s+D_t-P_o+E_b

Where:

* : statement balance.

* : deposits in transit.

* : outstanding payments.

* : signed bank-side corrections.

The adjusted book balance shall reflect applicable book-side adjustments.

L_a=L_b+A_l

Where is the ledger-derived balance and represents signed applicable book adjustments.

The remaining reconciliation difference is:

R=B_a-L_a

Bank errors shall not automatically be applied to both sides.

### 29.2 Interactive reconciliation example

### Bank reconciliation simulator

Illustrative USD calculation

Bank statement balance

Ledger balance

Deposits in transit

Outstanding payments

Signed bank corrections

Signed book adjustments

Adjusted bank balance

$12,200.00

Adjusted book balance

$12,200.00

Remaining difference

### $0.00

The illustrative adjusted balances agree.This demonstration uses ordinary numeric calculations. Production Vimbai must use authoritative exact Money arithmetic and verified adjustment evidence.

A zero difference alone does not prove reconciliation completeness or correctness.

The underlying transactions, adjustments and matching evidence must also be validated.

### 30\. Continuous reconciliation

Vimbai shall not require users to wait until month-end to reconcile their banking accounts.

Bank transaction received

API, statement, document or manual import

Validate, normalise and deduplicate

Search authoritative accounting records

MatchedConfirm eligible match

AmbiguousRequest review

UnmatchedInvestigate or request posting

Update reconciliation position and evidence

Users shall be able to retrieve reconciliation information for any supported date or time, subject to the availability of bank observations and ledger records.

Vimbai shall distinguish:

* Current accounting position.

* Latest observed external banking position.

* Current reconciliation position.

* Last formally approved reconciliation.

* Outstanding and unresolved differences.

Continuous reconciliation shall not falsely imply that an offline bank balance is current.

### 31\. Banking adjustments

```text
src/adjustments/
├── mod.rs
├── adjustment_proposal.rs
├── adjustment_type.rs
├── adjustment_reason.rs
├── adjustment_evidence.rs
├── adjustment_authority.rs
│
├── categories/
│   ├── mod.rs
│   ├── bank_charge_adjustment.rs
│   ├── interest_adjustment.rs
│   ├── direct_debit_adjustment.rs
│   ├── direct_credit_adjustment.rs
│   ├── book_error_adjustment.rs
│   ├── bank_error_adjustment.rs
│   ├── rounding_adjustment.rs
│   └── foreign_exchange_adjustment.rs
│
└── lifecycle/
    ├── mod.rs
    ├── adjustment_review.rs
    ├── adjustment_approval.rs
    ├── accounting_request.rs
    ├── adjustment_receipt.rs
    ├── adjustment_rejection.rs
    └── adjustment_reconciliation.rs
```

Banking shall identify adjustment requirements and submit authorised requests.

Accounting shall determine appropriate journal treatment.

Ledger Core and Ledger Services shall validate and establish the authoritative financial effects.

### 32\. Outstanding banking items

```text
src/outstanding/
├── mod.rs
├── outstanding_item.rs
├── outstanding_registry.rs
├── outstanding_status.rs
├── outstanding_age.rs
├── outstanding_query.rs
│
├── categories/
│   ├── mod.rs
│   ├── unpresented_cheque.rs
│   ├── deposit_in_transit.rs
│   ├── unsettled_payment.rs
│   ├── unrecorded_bank_charge.rs
│   ├── unrecorded_interest.rs
│   ├── unidentified_receipt.rs
│   ├── unidentified_payment.rs
│   └── unresolved_difference.rs
│
└── lifecycle/
    ├── mod.rs
    ├── outstanding_creation.rs
    ├── outstanding_carry_forward.rs
    ├── outstanding_resolution.rs
    ├── outstanding_expiry_review.rs
    └── outstanding_history.rs
```

Outstanding items shall be derived from the relevant reconciliation population and historical evidence, not restricted to the last reconciliation record.

### 33\. Exceptions, disputes, returns and reversals

```text
src/exceptions/
├── mod.rs
├── banking_exception.rs
├── exception_classification.rs
├── exception_priority.rs
├── exception_assignment.rs
├── exception_resolution.rs
└── exception_evidence.rs

src/disputes/
├── mod.rs
├── banking_dispute.rs
├── disputed_transaction.rs
├── dispute_reason.rs
├── dispute_submission_reference.rs
├── dispute_evidence.rs
├── dispute_status.rs
├── dispute_resolution.rs
└── dispute_history.rs

src/returns/
├── mod.rs
├── returned_transaction.rs
├── return_reason.rs
├── return_reference.rs
├── return_observation.rs
├── return_reconciliation.rs
└── return_history.rs

src/reversals/
├── mod.rs
├── bank_reversal_observation.rs
├── original_transaction_reference.rs
├── reversal_reason.rs
├── reversal_matching.rs
├── accounting_reversal_request.rs
├── reversal_receipt_reference.rs
└── reversal_history.rs
```

An external bank reversal shall not directly delete or modify a committed ledger entry.

It shall initiate the applicable accounting correction process.

### 34\. Transfers between financial accounts

```text
src/transfers/
├── mod.rs
├── transfer_observation.rs
├── transfer_reference.rs
├── source_account_reference.rs
├── destination_account_reference.rs
├── internal_transfer.rs
├── external_transfer.rs
├── multicurrency_transfer.rs
├── transfer_in_transit.rs
├── transfer_fee_reference.rs
├── transfer_matching.rs
├── transfer_reconciliation.rs
└── transfer_history.rs
```

Banking shall support the observation and reconciliation of transfers without requiring Vimbai to execute the actual transfer.

For example, transferring $500 from a savings account to a current account should be recognised as an applicable internal asset movement, not automatically classified as income or expenditure.

Accounting remains authoritative for that determination.

### 35\. Settlement and clearing

```text
src/settlement/
├── mod.rs
├── settlement_observation.rs
├── settlement_reference.rs
├── settlement_batch.rs
├── settlement_status.rs
├── settlement_date.rs
├── gross_settlement.rs
├── net_settlement.rs
├── settlement_fee_reference.rs
├── settlement_difference.rs
├── settlement_reconciliation.rs
└── settlement_history.rs

src/clearing/
├── mod.rs
├── clearing_reference.rs
├── clearing_system_reference.rs
├── clearing_observation.rs
├── clearing_status.rs
├── clearing_cycle_reference.rs
├── clearing_exception.rs
└── clearing_history.rs
```

Banking shall record and interpret settlement information.

It shall not operate a clearing house, interbank settlement network or payment-processing infrastructure.

### 36\. Payment references and collections

```text
src/payment_references/
├── mod.rs
├── payment_reference.rs
├── remittance_reference.rs
├── end_to_end_reference.rs
├── payment_instruction_reference.rs
├── payment_status_observation.rs
├── payment_confirmation.rs
└── payment_evidence.rs

src/collections/
├── mod.rs
├── collection_observation.rs
├── collection_reference.rs
├── collection_batch.rs
├── collection_status.rs
├── collection_failure.rs
├── collection_matching.rs
└── collection_reconciliation.rs
```

Vimbai may track payment instructions and confirmations received from external systems.

It must not report that money has moved merely because an instruction was prepared.

### 37\. Cheques, standing orders and direct debits

```text
src/cheques/
├── mod.rs
├── cheque_reference.rs
├── cheque_issue_observation.rs
├── cheque_deposit_observation.rs
├── cheque_presentment.rs
├── cheque_clearance.rs
├── cheque_return.rs
├── cheque_cancellation.rs
├── cheque_outstanding.rs
└── cheque_reconciliation.rs

src/standing_orders/
├── mod.rs
├── standing_order_reference.rs
├── standing_order_definition.rs
├── standing_order_schedule_reference.rs
├── standing_order_status.rs
├── standing_order_observation.rs
├── missed_occurrence.rs
└── standing_order_reconciliation.rs

src/direct_debits/
├── mod.rs
├── direct_debit_reference.rs
├── mandate_reference.rs
├── debit_schedule_reference.rs
├── debit_observation.rs
├── debit_failure.rs
├── debit_return.rs
├── mandate_revocation_reference.rs
└── direct_debit_reconciliation.rs
```

Calendar shall own recurrence calculations.

Automation shall own workflow scheduling.

Banking shall own the banking-specific observations and reconciliation relationships.

### 38\. Bank charges and interest

```text
src/bank_charges/
├── mod.rs
├── bank_charge.rs
├── charge_classification.rs
├── charge_schedule_reference.rs
├── expected_charge.rs
├── observed_charge.rs
├── charge_comparison.rs
├── unexpected_charge.rs
├── charge_dispute_reference.rs
└── charge_reconciliation.rs

src/interest/
├── mod.rs
├── banking_interest_reference.rs
├── interest_terms_reference.rs
├── interest_rate_reference.rs
├── expected_interest_reference.rs
├── observed_interest.rs
├── interest_difference.rs
├── interest_reconciliation.rs
└── interest_history.rs
```

Financial Mathematics shall calculate interest.

Banking shall compare expected and externally observed interest and fees.

Accounting shall determine recognition and presentation.

### 39\. Deposits, overdrafts and credit facilities

```text
src/deposits/
├── mod.rs
├── deposit_account_reference.rs
├── demand_deposit.rs
├── savings_deposit.rs
├── term_deposit.rs
├── deposit_certificate_reference.rs
├── deposit_maturity_reference.rs
├── deposit_interest_reference.rs
├── deposit_renewal_observation.rs
└── deposit_reconciliation.rs

src/overdrafts/
├── mod.rs
├── overdraft_facility_reference.rs
├── overdraft_limit_observation.rs
├── overdraft_utilisation.rs
├── available_facility.rs
├── overdraft_interest_reference.rs
├── overdraft_breach_observation.rs
└── overdraft_reconciliation.rs

src/credit_facilities/
├── mod.rs
├── credit_facility_reference.rs
├── lender_reference.rs
├── facility_limit_observation.rs
├── facility_drawdown_observation.rs
├── repayment_observation.rs
├── facility_availability.rs
├── facility_fee_reference.rs
├── covenant_reference.rs
└── facility_reconciliation.rs
```

Banking shall manage the operational relationship with the financial institution.

Liabilities, Treasury, Financial Instruments and Contracts shall retain their authoritative responsibilities.

Banking shall not implement a competing loan amortisation or effective interest engine.

### 40\. Guarantees and trade finance

```text
src/guarantees/
├── mod.rs
├── bank_guarantee_reference.rs
├── guarantee_issuer_reference.rs
├── guarantee_beneficiary_reference.rs
├── guarantee_status_observation.rs
├── guarantee_expiry_reference.rs
├── guarantee_fee_observation.rs
├── guarantee_claim_reference.rs
└── guarantee_history.rs

src/trade_finance/
├── mod.rs
├── trade_finance_relationship.rs
├── letter_of_credit_reference.rs
├── documentary_collection_reference.rs
├── bill_of_exchange_reference.rs
├── trade_document_reference.rs
├── financing_status_observation.rs
├── settlement_observation.rs
├── discrepancy_observation.rs
└── trade_finance_reconciliation.rs
```

Financial Instruments and Contracts shall own the underlying contractual terms.

Banking shall own institution-specific operational observations.

### 41\. Correspondent banking

```text
src/correspondent_banking/
├── mod.rs
├── correspondent_relationship.rs
├── correspondent_institution_reference.rs
├── nostro_account_reference.rs
├── vostro_account_reference.rs
├── intermediary_institution_reference.rs
├── correspondent_fee_observation.rs
├── settlement_reference.rs
├── correspondent_reconciliation.rs
└── relationship_history.rs
```

This shall allow applicable financial institutions using Vimbai to manage correspondent account information.

It shall not require Vimbai to participate directly in interbank payment networks.

### 42\. Mobile money and electronic money

```text
src/mobile_money/
├── mod.rs
├── mobile_money_account.rs
├── wallet_identifier.rs
├── mobile_money_provider_reference.rs
├── wallet_balance_observation.rs
├── wallet_transaction.rs
├── cash_in_observation.rs
├── cash_out_observation.rs
├── merchant_payment_observation.rs
├── wallet_transfer_observation.rs
├── wallet_fee_observation.rs
├── agent_reference.rs
└── wallet_reconciliation.rs

src/electronic_money/
├── mod.rs
├── electronic_money_account.rs
├── electronic_money_issuer_reference.rs
├── stored_value_observation.rs
├── redemption_observation.rs
├── issuance_observation.rs
├── electronic_money_transaction.rs
└── electronic_money_reconciliation.rs
```

This is particularly important for markets where mobile money is widely used alongside conventional banking.

Mobile money accounts shall support manual statements, imported transaction messages, provider feeds where available and offline reconciliation.

Vimbai shall not hold users' wallet funds.

### 43\. Islamic banking

```text
src/islamic_banking/
├── mod.rs
├── islamic_banking_relationship.rs
├── sharia_product_reference.rs
├── murabaha_reference.rs
├── mudarabah_reference.rs
├── musharakah_reference.rs
├── ijara_reference.rs
├── wadiah_reference.rs
├── qard_reference.rs
├── profit_distribution_observation.rs
├── financing_settlement_observation.rs
└── islamic_banking_reconciliation.rs
```

Banking shall support applicable Islamic banking products without assuming every financing arrangement is interest-based.

Contractual definitions, accounting treatment and applicable AAOIFI or national requirements shall remain with their authoritative owners.

### 44\. Cash management and cash pooling

```text
src/cash_management/
├── mod.rs
├── banking_cash_position.rs
├── available_cash_observation.rs
├── restricted_cash_observation.rs
├── bank_balance_aggregation.rs
├── account_position_snapshot.rs
├── liquidity_reference.rs
└── cash_position_evidence.rs

src/cash_pooling/
├── mod.rs
├── cash_pool_reference.rs
├── participating_account.rs
├── master_account_reference.rs
├── physical_pool_observation.rs
├── notional_pool_observation.rs
├── sweep_observation.rs
├── intercompany_reference.rs
└── cash_pool_reconciliation.rs
```

Banking shall supply account observations.

Treasury shall own liquidity strategy, funding decisions, cash optimisation and cash-pooling policy.

### 45\. Virtual accounts and merchant banking

```text
src/virtual_accounts/
├── mod.rs
├── virtual_account_reference.rs
├── parent_account_reference.rs
├── virtual_account_mapping.rs
├── virtual_account_transaction.rs
├── virtual_account_lifecycle.rs
└── virtual_account_reconciliation.rs

src/merchant_banking/
├── mod.rs
├── merchant_account_reference.rs
├── merchant_settlement.rs
├── acquiring_institution_reference.rs
├── gross_receipt_observation.rs
├── processing_fee_observation.rs
├── net_settlement_observation.rs
├── chargeback_observation.rs
├── reserve_observation.rs
└── merchant_reconciliation.rs
```

Merchant settlement reconciliation shall support gross receipts, provider fees, refunds, reserves, chargebacks and net bank deposits.

It shall not duplicate point-of-sale or payment-processing infrastructure.

### 46\. Currency architecture migration

The existing `currency.rs` requires architectural restructuring.

```text
src/currency/
├── mod.rs
├── banking_currency_reference.rs
├── account_currency_configuration.rs
├── supported_currency_profile.rs
├── currency_availability.rs
├── currency_validation.rs
├── currency_precision_reference.rs
├── currency_registry_reference.rs
└── legacy_currency_adapter.rs
```

### 46.1 Required ownership changes

| Existing Banking currency responsibility   | Target owner                                          |
| ------------------------------------------ | ----------------------------------------------------- |
| Global currency definitions                | Common Currency                                       |
| Currency identities and ISO codes          | Common Currency                                       |
| Currency minor units                       | Common Currency                                       |
| Monetary arithmetic                        | Common Money                                          |
| Exchange-rate observations                 | Common Market Data or authoritative FX infrastructure |
| Currency conversion                        | Authoritative shared FX infrastructure                |
| Currency formatting                        | Common localisation and formatting                    |
| Rate alerts                                | Automation                                            |
| Bank-supported currencies                  | Banking                                               |
| Account denomination                       | Banking                                               |
| Bank-specific exchange-rate observations   | Banking                                               |
| Bank conversion transaction reconciliation | Banking                                               |

The existing fifteen-currency seed catalogue shall not become Vimbai's universal currency registry.

The predefined exchange rates shall be removed from production rate selection.

Historical seed-derived records shall be migrated with explicit provenance rather than represented as verified market observations.

### 47\. Foreign exchange integration

```text
src/foreign_exchange/
├── mod.rs
├── bank_exchange_observation.rs
├── source_currency_reference.rs
├── destination_currency_reference.rs
├── source_amount.rs
├── destination_amount.rs
├── quoted_rate_reference.rs
├── executed_rate_observation.rs
├── exchange_fee_observation.rs
├── exchange_spread_reference.rs
├── conversion_receipt_reference.rs
├── foreign_exchange_reconciliation.rs
└── exchange_observation_history.rs
```

Banking shall distinguish the actual rate used by a financial institution from a market reference rate or accounting translation rate.

These may legitimately differ.

### 48\. Service quality and relationship analytics

```text
src/service_quality/
├── mod.rs
├── service_quality_metric.rs
├── metric_definition.rs
├── rating_scale.rs
├── service_availability.rs
├── service_reliability.rs
├── response_time_observation.rs
├── dispute_resolution_observation.rs
├── fee_transparency_assessment.rs
├── service_review.rs
└── quality_history.rs

src/relationship_analytics/
├── mod.rs
├── relationship_summary.rs
├── institution_count.rs
├── account_distribution.rs
├── service_usage.rs
├── banking_cost_reference.rs
├── service_quality_summary.rs
├── concentration_reference.rs
└── analytics_result_reference.rs
```

A missing rating shall remain unknown or unrated.

A configurable assessment scale shall replace the assumption that every relationship must be rated from one to five.

General statistical calculations shall be delegated to Statistics.

Broader financial analysis shall remain with Analytics and Risk.

### 49\. Monitoring and notifications

```text
src/monitoring/
├── mod.rs
├── banking_health.rs
├── connection_health.rs
├── statement_completeness.rs
├── stale_balance.rs
├── reconciliation_health.rs
├── unmatched_transaction_monitor.rs
├── unexpected_charge_monitor.rs
├── overdue_item_monitor.rs
├── facility_breach_observation.rs
└── monitoring_snapshot.rs

src/notifications/
├── mod.rs
├── banking_notification_request.rs
├── balance_alert_reference.rs
├── transaction_alert_reference.rs
├── reconciliation_alert.rs
├── statement_gap_alert.rs
├── connection_failure_alert.rs
├── consent_expiry_alert.rs
└── notification_receipt_reference.rs
```

Automation shall coordinate notification timing.

Communication infrastructure shall deliver notifications.

Banking shall supply the applicable banking conditions and evidence.

### 50\. Automation integration

```text
src/automation_integration/
├── mod.rs
├── banking_action_descriptor.rs
├── banking_trigger_descriptor.rs
├── statement_import_request.rs
├── bank_feed_sync_request.rs
├── reconciliation_request.rs
├── outstanding_review_request.rs
├── balance_monitoring_request.rs
├── consent_renewal_request.rs
├── banking_action_receipt.rs
└── automation_evidence.rs
```

Applicable automation examples include:

| Trigger                                     | Banking operation                        |
| ------------------------------------------- | ---------------------------------------- |
| New bank transaction received               | Attempt eligible matching                |
| Statement becomes available                 | Import and validate statement            |
| Balance observation becomes stale           | Request refresh                          |
| Outstanding cheque exceeds review threshold | Request investigation                    |
| Bank charges exceed expected terms          | Request review                           |
| Consent approaches expiry                   | Notify responsible user                  |
| Accounting transaction committed            | Reassess relevant unmatched observations |
| Month-end reached                           | Request formal reconciliation review     |

Continuous reconciliation shall not depend exclusively on scheduled automation.

### 51\. Vimbai Intelligence integration

```text
src/intelligence_integration/
├── mod.rs
├── banking_signal.rs
├── matching_recommendation.rs
├── classification_recommendation.rs
├── duplicate_recommendation.rs
├── unexpected_charge_signal.rs
├── recurring_transaction_signal.rs
├── missing_statement_signal.rs
├── reconciliation_explanation.rs
├── human_confirmation.rs
└── intelligence_evidence.rs
```

Vimbai Intelligence may help identify recurring transactions, probable duplicates, unexpected charges, missing records and possible reconciliation matches.

The Banking crate shall remain fully operational without AI.

Intelligence recommendations shall not automatically override financial correctness, security requirements or applicable approval policies.

### 52\. Accounting integration

```text
src/accounting_integration/
├── mod.rs
├── banking_economic_event_reference.rs
├── accounting_account_mapping.rs
├── transaction_recognition_request.rs
├── bank_charge_recognition_request.rs
├── interest_recognition_request.rs
├── transfer_recognition_request.rs
├── adjustment_request.rs
├── foreign_exchange_request.rs
├── accounting_receipt_reference.rs
└── accounting_reconciliation.rs
```

Banking shall provide external observations and evidence.

Accounting shall determine whether an observation represents income, expenditure, an asset movement, a liability movement, an adjustment or another applicable accounting event.

### 53\. Ledger Core integration

```text
src/ledger_integration/
├── mod.rs
├── ledger_account_reference.rs
├── ledger_transaction_reference.rs
├── ledger_entry_reference.rs
├── ledger_balance_reference.rs
├── ledger_snapshot_reference.rs
├── ledger_query_contract.rs
├── posting_request_reference.rs
├── posting_receipt_reference.rs
├── reversal_request_reference.rs
├── operation_idempotency_reference.rs
└── ledger_reconciliation_reference.rs
```

### 53.1 Strict separation

| Operation                              | Authoritative owner         |
| -------------------------------------- | --------------------------- |
| Import bank transaction                | Banking                     |
| Preserve external transaction evidence | Banking                     |
| Identify possible accounting match     | Banking                     |
| Determine accounting treatment         | Accounting                  |
| Validate double-entry                  | Ledger Core                 |
| Commit financial entry                 | Ledger Services and Storage |
| Calculate authoritative ledger balance | Ledger infrastructure       |
| Reverse committed journal              | Ledger infrastructure       |
| Reconcile bank and ledger observations | Banking                     |
| Independently examine reconciliation   | Audit                       |

Banking shall never implement another journal engine, ledger hash chain or double-entry system.

### 54\. Treasury integration

```text
src/treasury_integration/
├── mod.rs
├── bank_position_reference.rs
├── available_cash_reference.rs
├── restricted_cash_reference.rs
├── credit_facility_reference.rs
├── deposit_maturity_reference.rs
├── banking_exposure_reference.rs
├── cash_pool_reference.rs
├── treasury_data_snapshot.rs
└── treasury_evidence.rs
```

Treasury shall consume banking information for funding, liquidity, cash forecasting and financial resource management.

Banking shall not duplicate Treasury's decision-making engine.

### 55\. Risk and compliance integration

```text
src/risk_integration/
├── mod.rs
├── institution_exposure_reference.rs
├── counterparty_risk_reference.rs
├── banking_concentration_reference.rs
├── liquidity_risk_reference.rs
├── operational_risk_signal.rs
├── fraud_signal_reference.rs
└── risk_assessment_reference.rs

src/compliance_integration/
├── mod.rs
├── banking_requirement_reference.rs
├── institution_licence_reference.rs
├── customer_due_diligence_reference.rs
├── transaction_monitoring_reference.rs
├── sanctions_assessment_reference.rs
├── regulatory_reporting_reference.rs
├── compliance_exception_reference.rs
└── compliance_evidence.rs
```

Banking shall supply evidence and observations.

Risk and Compliance shall own their specialist assessments.

Vimbai must not claim that an institution or transaction is legally compliant merely because Banking accepted its data.

### 56\. Audit and reporting integration

```text
src/audit_integration/
├── mod.rs
├── banking_audit_event.rs
├── statement_evidence_reference.rs
├── balance_evidence_reference.rs
├── reconciliation_evidence_reference.rs
├── match_evidence_reference.rs
├── adjustment_evidence_reference.rs
├── approval_evidence_reference.rs
└── audit_procedure_request.rs

src/reporting_integration/
├── mod.rs
├── banking_report_request.rs
├── bank_account_summary.rs
├── bank_reconciliation_report.rs
├── outstanding_items_report.rs
├── banking_relationship_report.rs
├── bank_charges_report.rs
├── balance_observation_report.rs
├── banking_exceptions_report.rs
└── report_snapshot_reference.rs
```

Banking shall define banking-specific report datasets and reconciliation results.

Reporting shall render and distribute them.

Audit shall independently assess the reliability and completeness of the evidence.

### 57\. Economic events

```text
src/economic_events/
├── mod.rs
├── bank_transaction_observed.rs
├── bank_statement_imported.rs
├── bank_balance_observed.rs
├── bank_transaction_matched.rs
├── reconciliation_completed.rs
├── reconciliation_reopened.rs
├── banking_adjustment_requested.rs
├── banking_exception_detected.rs
├── banking_connection_changed.rs
├── event_correlation.rs
└── event_provenance.rs
```

Banking shall publish banking-specific event contracts using authoritative shared economic event definitions.

General event transport and distributed delivery shall remain outside Banking.

### 58\. Security integration

```text
src/security_integration/
├── mod.rs
├── banking_resource_descriptor.rs
├── institution_access.rs
├── account_access.rs
├── statement_access.rs
├── transaction_access.rs
├── connection_authority.rs
├── reconciliation_authority.rs
├── adjustment_authority.rs
├── approval_authority.rs
├── delegated_authority_reference.rs
├── cross_book_authority.rs
├── provider_trust_reference.rs
├── webhook_authenticity_reference.rs
├── security_decision_reference.rs
└── security_evidence.rs
```

Mandatory security requirements include account-level isolation, Book-level isolation, organisation-level isolation, verified provider communications, replay protection, protected credentials, applicable segregation of duties and authority revalidation.

Banking shall consume Vimbai's authoritative RBAC, ABAC, identity and zero-trust security decisions.

### 59\. Privacy

```text
src/privacy/
├── mod.rs
├── banking_privacy_context.rs
├── account_number_masking.rs
├── sensitive_identifier.rs
├── transaction_redaction.rs
├── counterparty_redaction.rs
├── statement_access_reference.rs
├── data_minimisation.rs
├── purpose_limitation.rs
├── retention_reference.rs
└── privacy_evidence.rs
```

Bank account numbers, credentials, transaction descriptions and counterparty details shall receive appropriate protection.

Financial information shall not be uploaded to a central service merely to perform local reconciliation.

### 60\. Evidence and history

```text
src/evidence/
├── mod.rs
├── banking_evidence.rs
├── source_reference.rs
├── provider_observation_evidence.rs
├── statement_evidence.rs
├── import_evidence.rs
├── matching_evidence.rs
├── reconciliation_evidence.rs
├── adjustment_evidence.rs
├── approval_evidence.rs
└── evidence_manifest.rs

src/history/
├── mod.rs
├── banking_history.rs
├── account_history.rs
├── balance_history.rs
├── transaction_history.rs
├── statement_history.rs
├── relationship_history.rs
├── reconciliation_history.rs
├── effective_time_query.rs
├── recorded_time_query.rs
└── historical_reconstruction.rs
```

Vimbai shall preserve the distinction between:

* When an economic event occurred.

* When the bank recorded it.

* When Vimbai received the information.

* When accounting recognised it.

* When reconciliation established the relationship.

* When a correction became known.

Historical reconstruction shall support both the information known at a previous time and the subsequently corrected understanding of that time.

### 61\. Persistence

```text
src/persistence/
├── mod.rs
├── institution_repository.rs
├── relationship_repository.rs
├── account_repository.rs
├── connection_repository.rs
├── balance_repository.rs
├── transaction_repository.rs
├── statement_repository.rs
├── match_repository.rs
├── reconciliation_repository.rs
├── outstanding_repository.rs
├── evidence_repository.rs
├── query_contract.rs
├── pagination.rs
├── atomic_operation_contract.rs
└── persistence_error.rs
```

The existing `vimbai_store` integration shall be retained and strengthened.

Banking shall not implement database engines.

All authoritative banking queries shall support complete, consistent pagination or streaming.

The existing fixed 2,000-record retrieval pattern must not become a permanent scalability ceiling.

### 62\. Concurrency and idempotency

```text
src/concurrency/
├── mod.rs
├── account_revision.rs
├── transaction_revision.rs
├── reconciliation_revision.rs
├── concurrent_import.rs
├── concurrent_matching.rs
├── match_reservation.rs
├── expected_revision.rs
├── atomic_match_contract.rs
└── concurrency_conflict.rs

src/idempotency/
├── mod.rs
├── import_identity.rs
├── external_transaction_identity.rs
├── observation_identity.rs
├── statement_identity.rs
├── reconciliation_operation_identity.rs
├── adjustment_operation_identity.rs
├── duplicate_request.rs
├── conflicting_payload.rs
└── operation_receipt.rs
```

Two concurrent workers shall not be able to allocate the same transaction amount to incompatible reconciliation matches.

Financial posting idempotency shall remain authoritative within the financial operation owner.

Banking shall preserve stable operation references across retries.

### 63\. Recovery

```text
src/recovery/
├── mod.rs
├── interrupted_import.rs
├── interrupted_sync.rs
├── interrupted_reconciliation.rs
├── missing_statement_recovery.rs
├── provider_cursor_recovery.rs
├── incomplete_match_recovery.rs
├── uncertain_adjustment_outcome.rs
├── authoritative_receipt_lookup.rs
├── recovery_checkpoint.rs
└── recovery_evidence.rs
```

If an accounting adjustment commits successfully but Banking crashes before receiving its receipt, Banking shall reconcile the original operation identity against the authoritative financial infrastructure.

It must not blindly post the adjustment again.

### 64\. Offline-first banking

```text
src/offline/
├── mod.rs
├── offline_banking_context.rs
├── local_account_registry.rs
├── local_statement_import.rs
├── local_transaction_observation.rs
├── local_reconciliation.rs
├── local_match_review.rs
├── local_balance_snapshot.rs
├── pending_provider_sync.rs
├── pending_remote_confirmation.rs
├── offline_authority_reference.rs
└── offline_recovery.rs
```

| Capability                            | Offline support target       |
| ------------------------------------- | ---------------------------- |
| Register financial accounts           | Yes                          |
| Import locally available statements   | Yes                          |
| Manually record banking observations  | Yes                          |
| View previously imported transactions | Yes                          |
| Perform local reconciliation          | Yes                          |
| Review suggested matches              | Yes                          |
| Retrieve historical reconciliation    | Yes                          |
| Generate applicable local reports     | Yes                          |
| Fetch a new remote bank balance       | Requires connectivity        |
| Verify a new external transaction     | Requires applicable evidence |
| Refresh expired external consent      | May require connectivity     |

Offline-first does not mean pretending that remote financial information has been verified.

### 65\. Synchronisation, distributed operation and federation

```text
src/synchronisation/
├── mod.rs
├── banking_sync_contract.rs
├── account_change.rs
├── transaction_observation_change.rs
├── statement_change.rs
├── match_change.rs
├── reconciliation_change.rs
├── duplicate_observation_conflict.rs
├── concurrent_match_conflict.rs
└── synchronisation_evidence.rs

src/distributed/
├── mod.rs
├── banking_partition.rs
├── account_partition.rs
├── organisation_partition.rs
├── ingestion_partition.rs
├── reconciliation_partition.rs
├── worker_ownership_reference.rs
├── partition_recovery.rs
└── distributed_evidence.rs

src/federation/
├── mod.rs
├── federated_banking_context.rs
├── participating_organisation.rs
├── shared_account_reference.rs
├── cross_organisation_reconciliation.rs
├── federated_authority_reference.rs
├── federated_evidence_reference.rs
└── federation_conflict.rs
```

Banking shall support independent organisations operating their own infrastructure.

Failure in one bank, provider, Book or organisation must not bring down all of Vimbai Banking.

General replication and consensus protocols shall remain outside this crate.

### 66\. Resource management

```text
src/resources/
├── mod.rs
├── banking_resource_profile.rs
├── import_budget.rs
├── matching_budget.rs
├── reconciliation_budget.rs
├── memory_budget.rs
├── storage_budget.rs
├── network_budget.rs
├── batch_policy.rs
├── streaming_policy.rs
├── backpressure.rs
└── resource_exhaustion.rs
```

Large statements shall be processed incrementally.

Matching shall use indexed candidate selection rather than comparing every transaction against every accounting entry.

Resource exhaustion shall produce recoverable, explicit outcomes.

No arbitrary hardcoded number of accounts, statements, currencies, transactions or institutions shall define the architecture's maximum capacity.

### 67\. Interoperability and exports

```text
src/interoperability/
├── mod.rs
├── banking_interchange_profile.rs
├── schema_reference.rs
├── provider_mapping.rs
├── transaction_code_mapping.rs
├── account_type_mapping.rs
├── identifier_mapping.rs
├── standard_version_reference.rs
└── compatibility_assessment.rs

src/exports/
├── mod.rs
├── export_request.rs
├── statement_export.rs
├── transaction_export.rs
├── reconciliation_export.rs
├── outstanding_export.rs
├── relationship_export.rs
├── evidence_export.rs
├── export_manifest.rs
└── export_validation.rs
```

### 67.1 Applicable international standards

| Standard or framework | Banking application                        |
| --------------------- | ------------------------------------------ |
| ISO 20022             | Financial messages and account reporting   |
| ISO 13616             | IBAN                                       |
| ISO 9362              | BIC                                        |
| ISO 17442             | Legal entity identifiers                   |
| ISO 4217              | Currency references                        |
| ISO 3166              | Jurisdiction references                    |
| ISO 8601              | Temporal interchange                       |
| ISO 18245             | Merchant category classification           |
| SWIFT MT formats      | Legacy banking statements                  |
| OFX                   | Financial data interchange                 |
| Open Banking profiles | Authorised account connectivity            |
| FAPI                  | Applicable financial API security profiles |
| IFRS and IPSAS        | Accounting integration references          |
| AAOIFI                | Applicable Islamic finance references      |

Standards metadata shall remain with the Common Standards infrastructure.

Conformance shall be established separately for each implemented version and profile.

### 68\. Validation

```text
src/validation/
├── mod.rs
├── institution_validation.rs
├── identifier_validation.rs
├── account_validation.rs
├── account_mapping_validation.rs
├── connection_validation.rs
├── consent_validation.rs
├── transaction_validation.rs
├── amount_validation.rs
├── currency_validation.rs
├── statement_validation.rs
├── balance_validation.rs
├── match_validation.rs
├── reconciliation_validation.rs
├── adjustment_validation.rs
├── evidence_validation.rs
└── validation_report.rs
```

Validation shall reject missing authoritative values, invalid monetary amounts, conflicting identities, unauthorised account access and inconsistent reconciliation allocations.

Unknown values must remain distinguishable from valid zero values.

### 69\. Migration of existing implementation

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── legacy_connection_migration.rs
├── legacy_account_migration.rs
├── legacy_transaction_migration.rs
├── legacy_statement_migration.rs
├── legacy_cashbook_migration.rs
├── legacy_reconciliation_migration.rs
├── legacy_relationship_migration.rs
├── legacy_currency_migration.rs
├── legacy_exchange_rate_migration.rs
├── placeholder_balance_migration.rs
├── legacy_feed_rule_migration.rs
├── identity_mapping.rs
├── historical_preservation.rs
├── migration_validation.rs
├── cutover.rs
├── rollback.rs
└── migration_evidence.rs
```

| Existing file     | Target migration                                                       |
| ----------------- | ---------------------------------------------------------------------- |
| bank_feed.rs      | Expand into feed, ingestion, transaction and provider modules          |
| integration.rs    | Expand into canonical connection and integration contracts             |
| currency.rs       | Delegate global currency and FX responsibilities to shared foundations |
| reconciliation.rs | Expand into statements, matching, reconciliation and adjustments       |
| relationship.rs   | Expand into institutions, relationships and service quality            |
| lib.rs            | Preserve compatible public interfaces during migration                 |

Historical placeholder balances shall be identified as non-authoritative.

Existing synthetic exchange rates shall retain their provenance and shall not be silently promoted into verified market data.

### 70\. Compatibility and diagnostics

```text
src/compatibility/
├── mod.rs
├── legacy_bank_feed_api.rs
├── legacy_integration_api.rs
├── legacy_currency_api.rs
├── legacy_reconciliation_api.rs
├── legacy_relationship_api.rs
├── legacy_status_mapping.rs
├── legacy_record_mapping.rs
├── schema_compatibility.rs
└── deprecation.rs

src/diagnostics/
├── mod.rs
├── banking_diagnostic.rs
├── connection_diagnostic.rs
├── import_diagnostic.rs
├── statement_diagnostic.rs
├── balance_diagnostic.rs
├── matching_diagnostic.rs
├── reconciliation_diagnostic.rs
├── migration_diagnostic.rs
└── diagnostic_redaction.rs
```

Compatibility shall preserve valid historical information and necessary consumer interfaces, not incorrect financial behaviour.

### 71\. Reference data

```text
data/
├── institutions/
│   ├── africa/
│   ├── asia/
│   ├── europe/
│   ├── north_america/
│   ├── south_america/
│   ├── oceania/
│   ├── international/
│   └── historical/
│
├── identifier-schemes/
│   ├── international/
│   ├── national/
│   └── custom/
│
├── account-classifications/
├── transaction-classifications/
├── banking-product-profiles/
├── jurisdiction-profiles/
├── provider-profiles/
├── statement-format-profiles/
├── transaction-code-mappings/
├── matching-profiles/
├── reconciliation-profiles/
├── service-quality-profiles/
├── synthetic-statements/
├── reference-reconciliations/
├── provenance/
├── licences/
├── snapshots/
└── manifests/
```

Geographical directories shall reference canonical institution identities rather than create duplicate institutions.

Reference datasets shall be versioned, authenticated where applicable and legally distributable.

### 72\. Machine-readable contracts

```text
contracts/
├── crate-contract.toml
├── dependencies.toml
├── invariants.toml
├── institution-contract.toml
├── account-contract.toml
├── connection-contract.toml
├── provider-contract.toml
├── consent-contract.toml
├── balance-observation.toml
├── transaction-observation.toml
├── statement-contract.toml
├── import-contract.toml
├── normalisation-contract.toml
├── deduplication-contract.toml
├── matching-contract.toml
├── reconciliation-contract.toml
├── adjustment-contract.toml
├── outstanding-contract.toml
├── accounting-integration.toml
├── ledger-integration.toml
├── concurrency-contract.toml
├── idempotency-contract.toml
├── security-contract.toml
├── privacy-contract.toml
├── offline-contract.toml
├── recovery-contract.toml
└── compatibility.toml
```

The final machine-readable format shall follow approved Vimbai repository conventions.

### 73\. Schemas

```text
schemas/
├── institution.schema.json
├── institution-identifier.schema.json
├── banking-relationship.schema.json
├── bank-account.schema.json
├── banking-product.schema.json
├── bank-connection.schema.json
├── provider-capability.schema.json
├── banking-consent.schema.json
├── balance-observation.schema.json
├── bank-transaction.schema.json
├── bank-statement.schema.json
├── statement-line.schema.json
├── import-profile.schema.json
├── import-receipt.schema.json
├── match-candidate.schema.json
├── confirmed-match.schema.json
├── reconciliation.schema.json
├── adjustment-proposal.schema.json
├── outstanding-item.schema.json
├── banking-dispute.schema.json
├── settlement-observation.schema.json
├── banking-evidence.schema.json
└── export-manifest.schema.json
```

Monetary fields shall follow Vimbai's authoritative Money and wire-format contracts.

### 74\. Universal Book integration

| Book                       | Banking capabilities                                         |
| -------------------------- | ------------------------------------------------------------ |
| Personal                   | Bank accounts, mobile wallets, statements and reconciliation |
| Household                  | Joint accounts and shared banking records                    |
| Community                  | Membership receipts, community accounts and reconciliation   |
| Sole trader                | Business banking, fees, merchant settlements                 |
| Company                    | Multiple banks, accounts, currencies and credit facilities   |
| Financial institution      | Correspondent banking and institutional reconciliation       |
| Insurance                  | Premium receipts and claim-payment reconciliation            |
| Pension fund               | Contributions, benefit payments and banking observations     |
| Government                 | Public accounts and treasury banking reconciliation          |
| International organisation | Multicurrency and cross-jurisdiction banking                 |

Adding another Book shall not require rewriting Banking.

The applicable capabilities, account mappings, security policies and entitlement references shall be registered through the existing Book infrastructure.

### 75\. Proposed user interface

The Banking crate shall expose domain contracts rather than implement graphical interfaces.

### Banking

Illustrative Vimbai Company Book

Total observed bank balances — USD accounts

### $84,750.00

Example data only

Operating account

Current account · Reconciled

$45,000.00

Reserve account

Savings account · Reconciled

$30,000.00

Merchant account

Settlement account · Review required

$7,500.00

Mobile money account

Wallet · Offline statement

$2,250.00

Accounts

### 4

Unmatched

### 12

Exceptions

### 3

Users shall be able to inspect each account's transactions, statements, balance observations, reconciliation history, outstanding items, fees and applicable banking relationships.

Different currencies shall not be summed without an explicitly selected conversion basis.

### 76\. Architectural dependency model

### Vimbai Banking architecture

Financial institutions

Statement files

Manual and offline records

Approved connectivity and import adapters

Banking domain

Institution relationships

Bank account registry

Transaction observations

Bank statements

Matching

Reconciliation

Banking exceptions

Execution evidence

Application orchestration and authoritative contracts

Accounting

Ledger Core

Treasury

Security

Audit

Automation

Intelligence

Risk

Reporting

Shared foundations: Money, Currency, Calendar, Jurisdiction, Financial Instruments, Contracts, Market Data and Standards.

This represents information flow and responsibility separation, not a verified direct Cargo dependency graph.

### 77\. Prohibited duplication

| Responsibility                            | Authoritative owner                       |
| ----------------------------------------- | ----------------------------------------- |
| Global currency registry                  | Common Currency                           |
| Monetary arithmetic                       | Common Money                              |
| Exchange-rate calculation                 | Shared FX infrastructure                  |
| Market exchange-rate observations         | Market Data                               |
| Calendar and date arithmetic              | Calendar                                  |
| Interest and amortisation mathematics     | Financial Mathematics                     |
| Financial instrument definitions          | Financial Instruments                     |
| Contractual definitions                   | Contracts                                 |
| Valuation calculations                    | Valuation                                 |
| Accounting recognition                    | Accounting                                |
| Double-entry validation                   | Ledger Core                               |
| Authoritative financial posting           | Ledger infrastructure                     |
| Ledger hash chains                        | Ledger Core                               |
| Financial reversals                       | Ledger infrastructure                     |
| Cash and funding strategy                 | Treasury                                  |
| Loan and liability administration         | Liabilities                               |
| Investment administration                 | Investment                                |
| General financial risk assessment         | Risk                                      |
| Statistical mathematics                   | Statistics                                |
| Independent audit conclusions             | Audit                                     |
| Regulatory compliance assessment          | Compliance                                |
| Identity and permissions                  | Identity and authorisation infrastructure |
| Zero-trust enforcement                    | Security                                  |
| Workflow scheduling                       | Automation                                |
| Pattern-based recommendations             | Intelligence                              |
| OCR and document extraction               | Multimodal                                |
| General report rendering                  | Reporting                                 |
| Database engines                          | Storage                                   |
| Network transport                         | Adapters                                  |
| General replication                       | Synchronisation                           |
| Banking institution relationships         | Banking                                   |
| External financial account administration | Banking                                   |
| Bank connection domain state              | Banking                                   |
| Bank transaction observations             | Banking                                   |
| Bank statement semantics                  | Banking                                   |
| Banking transaction matching              | Banking                                   |
| Bank reconciliation                       | Banking                                   |
| Banking-specific adjustment proposals     | Banking                                   |
| Outstanding banking items                 | Banking                                   |
| Banking disputes and exceptions           | Banking                                   |
| Banking service-quality observations      | Banking                                   |

### 78\. Fundamental banking invariants

| Invariant                  | Mandatory guarantee                                       |
| -------------------------- | --------------------------------------------------------- |
| Account isolation          | Transactions cannot be matched across unrelated accounts  |
| Currency correctness       | Incompatible currencies cannot be silently combined       |
| Observation integrity      | Original external observations remain traceable           |
| Monetary exactness         | No floating-point authoritative money                     |
| Balance honesty            | No fabricated authoritative balances                      |
| Rate honesty               | No synthetic rates represented as verified rates          |
| Deduplication              | Duplicate imports cannot duplicate economic effects       |
| Matching integrity         | Confirmed allocations cannot exceed available amounts     |
| Reconciliation correctness | Differences and adjustments remain explainable            |
| Ledger integrity           | Banking cannot bypass authoritative financial recording   |
| Historical preservation    | Corrections do not erase original evidence                |
| Consent                    | External access remains within granted scope              |
| Security                   | Every operation respects applicable authority             |
| Privacy                    | Sensitive financial information is protected              |
| Recoverability             | Interrupted operations can be resumed or reconciled       |
| Completeness               | Retrieval cannot silently omit records                    |
| Determinism                | Equivalent declared inputs produce equivalent decisions   |
| Resilience                 | Independent institution failures remain isolated          |
| Non-custodial operation    | Banking does not require custody of user funds            |
| Extensibility              | New institutions and providers require no engine redesign |

### 79\. Testing architecture

```text
tests/
├── institutions/
│   ├── institution_identity.rs
│   ├── institution_aliases.rs
│   ├── historical_institutions.rs
│   └── custom_institutions.rs
│
├── accounts/
│   ├── account_identity.rs
│   ├── account_currency.rs
│   ├── account_mapping.rs
│   └── account_lifecycle.rs
│
├── imports/
│   ├── csv_import.rs
│   ├── mt940_import.rs
│   ├── mt940_without_narrative.rs
│   ├── mt942_import.rs
│   ├── camt052_import.rs
│   ├── camt053_import.rs
│   ├── camt054_import.rs
│   ├── ofx_import.rs
│   ├── malformed_statement.rs
│   └── large_statement.rs
│
├── balances/
│   ├── authoritative_balance.rs
│   ├── stale_balance.rs
│   ├── unavailable_balance.rs
│   └── placeholder_rejection.rs
│
├── deduplication/
│   ├── duplicate_external_id.rs
│   ├── overlapping_connections.rs
│   ├── overlapping_statements.rs
│   ├── legitimate_identical_transactions.rs
│   └── pending_to_booked.rs
│
├── matching/
│   ├── one_to_one.rs
│   ├── one_to_many.rs
│   ├── many_to_one.rs
│   ├── many_to_many.rs
│   ├── partial_matching.rs
│   ├── ambiguous_matching.rs
│   ├── account_isolation.rs
│   ├── currency_isolation.rs
│   └── tolerance_policy.rs
│
├── reconciliation/
│   ├── bank_error.rs
│   ├── book_error.rs
│   ├── deposits_in_transit.rs
│   ├── outstanding_cheques.rs
│   ├── bank_charges.rs
│   ├── bank_interest.rs
│   ├── continuous_reconciliation.rs
│   ├── historical_reconciliation.rs
│   ├── reconciliation_reopening.rs
│   └── false_zero_difference.rs
│
├── security/
│   ├── cross_book_access.rs
│   ├── cross_account_access.rs
│   ├── expired_consent.rs
│   ├── revoked_authority.rs
│   ├── credential_redaction.rs
│   ├── webhook_authenticity.rs
│   └── webhook_replay.rs
│
├── concurrency/
│   ├── concurrent_import.rs
│   ├── concurrent_matching.rs
│   ├── duplicate_adjustment.rs
│   └── reconciliation_revision.rs
│
├── recovery/
│   ├── interrupted_import.rs
│   ├── interrupted_sync.rs
│   ├── interrupted_reconciliation.rs
│   ├── committed_adjustment_timeout.rs
│   └── provider_cursor_recovery.rs
│
├── offline/
│   ├── offline_statement_import.rs
│   ├── offline_reconciliation.rs
│   ├── stale_remote_balance.rs
│   └── synchronisation_conflict.rs
│
├── integration/
│   ├── accounting.rs
│   ├── ledger.rs
│   ├── treasury.rs
│   ├── security.rs
│   ├── audit.rs
│   └── automation.rs
│
├── migration/
│   ├── legacy_connections.rs
│   ├── legacy_transactions.rs
│   ├── legacy_currency_records.rs
│   ├── synthetic_exchange_rates.rs
│   ├── placeholder_balances.rs
│   └── legacy_reconciliations.rs
│
├── property/
│   ├── monetary_invariants.rs
│   ├── matching_invariants.rs
│   ├── reconciliation_invariants.rs
│   ├── identity_stability.rs
│   └── deterministic_reconstruction.rs
│
└── fixtures/
    ├── institutions/
    ├── statements/
    ├── transactions/
    ├── ledger_snapshots/
    ├── reconciliation_cases/
    └── legacy_records/
```

Cross-domain integration tests shall reside at the approved application or workspace layer where necessary to prevent prohibited dependencies.

### 80\. Performance benchmarks

```text
benches/
├── statement_parsing.rs
├── streaming_import.rs
├── transaction_normalisation.rs
├── transaction_deduplication.rs
├── indexed_matching.rs
├── grouped_matching.rs
├── incremental_reconciliation.rs
├── historical_reconciliation.rs
├── balance_aggregation.rs
├── concurrent_import.rs
├── concurrent_matching.rs
├── large_account_history.rs
├── distributed_reconciliation.rs
└── resource_constrained_banking.rs
```

Performance shall be measured across representative deployment profiles, from low-power mobile devices to large institutional servers.

Scalability shall be demonstrated through actual benchmarks, not inferred from directory structure.

### 81\. Documentation architecture

```text
docs/
├── ARCHITECTURE.md
├── DOMAIN-BOUNDARIES.md
├── DEPENDENCIES.md
├── DATA-MODEL.md
├── INVARIANTS.md
├── INSTITUTION-REGISTRY.md
├── BANKING-IDENTIFIERS.md
├── BANK-ACCOUNTS.md
├── ACCOUNT-MAPPING.md
├── BANKING-RELATIONSHIPS.md
├── BALANCE-OBSERVATIONS.md
├── TRANSACTION-OBSERVATIONS.md
├── BANK-STATEMENTS.md
├── BANK-FEEDS.md
├── PROVIDER-CONTRACTS.md
├── CONSENT-MODEL.md
├── IMPORT-ARCHITECTURE.md
├── NORMALISATION.md
├── DEDUPLICATION.md
├── MATCHING-ALGORITHMS.md
├── RECONCILIATION-MATHEMATICS.md
├── CONTINUOUS-RECONCILIATION.md
├── BANKING-ADJUSTMENTS.md
├── OUTSTANDING-ITEMS.md
├── MOBILE-MONEY.md
├── ISLAMIC-BANKING.md
├── CORRESPONDENT-BANKING.md
├── MERCHANT-SETTLEMENT.md
├── CURRENCY-MIGRATION.md
├── ACCOUNTING-INTEGRATION.md
├── LEDGER-INTEGRATION.md
├── TREASURY-INTEGRATION.md
├── AUTOMATION-INTEGRATION.md
├── SECURITY-MODEL.md
├── PRIVACY-MODEL.md
├── CONCURRENCY-MODEL.md
├── IDEMPOTENCY.md
├── RECOVERY-MODEL.md
├── OFFLINE-MODEL.md
├── DISTRIBUTED-MODEL.md
├── FEDERATION.md
├── INTEROPERABILITY.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── PERFORMANCE.md
├── TESTING.md
├── VERIFICATION.md
└── FREEZE-CRITERIA.md
```

Every source file shall additionally receive an implementation contract covering purpose, ownership, dependencies, inputs, outputs, algorithms, invariants, precision, security, concurrency, errors, recovery, compatibility, testing and freeze criteria.

### 82\. Implementation sequence

| Phase | Required implementation                                     |
| ----- | ----------------------------------------------------------- |
| 1     | Complete repository-wide consumer and dependency inspection |
| 2     | Approve Banking domain boundaries                           |
| 3     | Establish canonical banking identities                      |
| 4     | Remove authoritative use of placeholder balances            |
| 5     | Reconcile currency and FX ownership                         |
| 6     | Establish financial institution registry                    |
| 7     | Establish canonical banking account model                   |
| 8     | Unify existing connection representations                   |
| 9     | Establish canonical transaction observations                |
| 10    | Correct transaction lifecycle semantics                     |
| 11    | Implement authoritative balance observations                |
| 12    | Implement complete pagination                               |
| 13    | Implement statement continuity validation                   |
| 14    | Correct MT940 parsing                                       |
| 15    | Expand international statement formats                      |
| 16    | Implement streaming import                                  |
| 17    | Implement strict normalisation                              |
| 18    | Implement atomic deduplication                              |
| 19    | Implement provider capability contracts                     |
| 20    | Implement consent and credential integration                |
| 21    | Implement actual provider synchronisation                   |
| 22    | Establish authoritative cash book references                |
| 23    | Correct reconciliation mathematics                          |
| 24    | Enforce account and currency isolation                      |
| 25    | Implement advanced matching                                 |
| 26    | Implement partial and grouped matching                      |
| 27    | Implement outstanding item management                       |
| 28    | Implement adjustment proposals                              |
| 29    | Implement ledger operation reconciliation                   |
| 30    | Implement continuous reconciliation                         |
| 31    | Implement disputes, returns and reversals                   |
| 32    | Implement settlement reconciliation                         |
| 33    | Implement mobile money support                              |
| 34    | Implement merchant banking support                          |
| 35    | Implement institutional banking profiles                    |
| 36    | Implement relationship and service-quality expansion        |
| 37    | Implement Automation integration                            |
| 38    | Implement Intelligence integration                          |
| 39    | Implement Treasury, Risk and Audit integration              |
| 40    | Implement security and privacy controls                     |
| 41    | Implement concurrency and idempotency                       |
| 42    | Implement failure recovery                                  |
| 43    | Implement offline-first operation                           |
| 44    | Implement synchronisation conflict handling                 |
| 45    | Implement distributed and federated operation               |
| 46    | Migrate existing banking records                            |
| 47    | Complete compatibility verification                         |
| 48    | Execute financial correctness tests                         |
| 49    | Execute security and failure-injection tests                |
| 50    | Validate production performance                             |

Every phase shall deliver working functionality rather than empty directories or placeholder implementations.

### 83\. Production acceptance criteria

### Banking acceptance checklist

0/23

No fabricated authoritative bank balances

No synthetic exchange rates used as verified market data

Canonical bank account and connection identities

Complete and consistent paginated retrieval

Strict exact monetary validation

Correct statement opening and closing balances

Correct MT940 parsing without optional narratives

Atomic duplicate detection

Account and currency isolation

One-to-one and grouped matching

Correct bank-side and book-side adjustments

Continuous reconciliation

Complete outstanding item tracking

Authoritative ledger-derived cash book information

No duplicate financial postings during recovery

Provider synchronisation reports honest outcomes

Verified consent and protected credentials

Offline statement import and reconciliation

Concurrent matching correctness

Historical evidence preservation

No duplication of Ledger Core

Safe Rust enforcement

Passing financial, security and integration tests

These are proposed acceptance requirements, not verified implementation results.

### 84\. D4 design readiness

| Requirement                               | Current assessment |
| ----------------------------------------- | ------------------ |
| Actual repository accessed                | Completed          |
| Commit pinned                             | Completed          |
| Banking directory inventory               | Completed          |
| Cargo manifest inspection                 | Completed          |
| Public module inspection                  | Completed          |
| Bank-feed source retrieval                | Completed          |
| Currency source retrieval                 | Completed          |
| Integration source retrieval              | Completed          |
| Reconciliation source inspection          | Partial            |
| Relationship source inspection            | Partial            |
| Existing architecture expansion           | Drafted            |
| Complete workspace dependency audit       | Outstanding        |
| Ledger Services contract reconciliation   | Outstanding        |
| Database atomicity contract verification  | Outstanding        |
| Complete AGENTS.md reconciliation         | Outstanding        |
| Individual file implementation contracts  | Outstanding        |
| Formal security threat model              | Outstanding        |
| Formal matching correctness specification | Outstanding        |
| D4 freeze approval                        | Outstanding        |

### 85\. Repository verification limitations

The repository was actually accessed and the Banking directory was verified at commit `d4f7f40b807ad8bd634440c791b87716118c6696`.

A bulk-reading request initially exceeded the Repository Manager's output budget. Smaller requests succeeded, and the remaining source of the bank-feed, currency and integration modules was subsequently retrieved and analysed through extracted functions and relevant source lines.

The Repository Manager's tool-call limit prevented completion of the remaining reconciliation and relationship source inspection.

Consequently:

* The existing directory structure and Cargo dependencies are verified.

* The identified legacy behaviours are grounded in inspected source.

* The proposed expanded architecture is a design specification.

* Complete repository-wide compatibility has not been established.

* Tests have not been executed.

* No Rust code or repository files have been modified.

* Production readiness and D4 readiness have not been established.

The proposed module decomposition, provider contracts, institution registry and continuous reconciliation architecture are design decisions requiring final repository-wide reconciliation.

### 86\. Final architectural decision

Retain the existing crate:

```text
rust/crates/domains/banking/
```

Retain the existing Cargo package:

```text
vimbai_service_banking
```

Do not introduce a separate V2 Banking crate.

Vimbai Banking shall become a universal, non-custodial banking management and reconciliation domain that connects external financial information with authoritative accounting infrastructure.

The most important architectural distinction shall remain:

| Component    | Fundamental responsibility                           |
| ------------ | ---------------------------------------------------- |
| Banking      | What external financial institutions report          |
| Ledger Core  | Integrity of authoritative financial recording       |
| Accounting   | What economic events mean financially                |
| Treasury     | How financial resources are managed                  |
| Automation   | When authorised operations should occur              |
| Intelligence | What patterns and recommendations can be established |
| Security     | What operations are permitted                        |
| Audit        | Whether evidence and controls are reliable           |

The highest-priority corrections are the placeholder balances, synthetic exchange rates, incorrect reconciliation arithmetic, cross-account matching, incomplete record retrieval and synchronisation that reports completion without verified provider activity.

Vimbai Banking shall enable users to manage and reconcile their relationships with financial institutions anywhere in the world, without requiring Vimbai to become a bank or take possession of their money.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 092 implementation handoff reconciliation.** External payment observation including cleared status is separate from owner allocation and posting. See [operation contracts](../../../../review/BATCH-092-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-092-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 091 implementation handoff reconciliation.** Payment evidence requires account, direction and scoped matching, not amount equality. See [operation contracts](../../../../review/BATCH-091-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-091-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 082 implementation handoff reconciliation.** Personal funding and transfers are observed evidence, never Household cash mutations. See [operation contracts](../../../../review/BATCH-082-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-082-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 081 implementation handoff reconciliation.** Bank observation, funding and refund application have separate typed receipts. See [operation contracts](../../../../review/BATCH-081-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-081-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 079 implementation handoff reconciliation.** External movement observations never directly reduce a payable. See [operation contracts](../../../../review/BATCH-079-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-079-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 078 implementation handoff reconciliation.** Observed and cleared external activity cannot establish posted cash alone. See [operation contracts](../../../../review/BATCH-078-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-078-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 075 implementation handoff reconciliation.** Transport quote, proof of delivery and invoice are not bank credit or ownership of funds; only independent bank activity qualifies settlement. See [operation contracts](../../../../review/BATCH-075-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-075-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 074 implementation handoff reconciliation.** Use independently observed account debit and scoped installment allocation, without inferring a principal or interest breakdown from value alone. See [operation contracts](../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 073 implementation handoff reconciliation.** A posted independent recovery credit still requires scoped matching to the correct source loss; never use amount alone or reopen AR. See [operation contracts](../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 071 implementation handoff reconciliation.** Customer receipt and owner remittance require independent signed account events and matching lineage. See [operation contracts](../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 070 implementation handoff reconciliation.** Independent native-account debit and credit qualify separately. Own-account ownership, paired lineage and signed directions must be explicit. See [operation contracts](../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** Qualify existing bank credit and later external debit separately; applying deposit changes no cash, and receipt/backflow lineage requires independent proof. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** A debit on one side and credit on the other need independently scoped line proof and exact attributable settlement. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 065 implementation handoff reconciliation.** Actual credits are independent of donor pledge fulfilment and restriction classification; internal assigned capacity is not a bank balance. See [operation contracts](../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 063 implementation handoff reconciliation.** Opening bank control describes an existing balance, not a new cash event or invented statement line. See [operation contracts](../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 062 implementation handoff reconciliation.** Independent Bank evidence qualifies a scoped settlement; printed paid text and receipt amount do not establish payment. See [operation contracts](../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Bank reconciled scope and cut qualify independently of trial balance equality; an unmatched observation is not an Accounting adjustment. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 059 implementation handoff reconciliation.** Only independent scoped account activity matched to the buyer obligation supports cash settlement; do not infer bank credit from sale consideration. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Verify independent outflow and payroll allocation separately; batch totals do not uniquely prove an employee-level payment. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Independent account credit remains in account currency; a provider notice, gross estimate or translated amount does not establish a match. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** Keep original positive bank settlement and observed later debit/recovery separately. Match exact signed roles and uniquely supported scope instead of amount equality or cleared status. See [operation contracts](../../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Link bank credits to scoped provider batches using verified provenance and capacity, never amount-only or provider-cleared status. See [operation contracts](../../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Provider cleared and source-row identity do not prove AP or posting. Observe provider corrections as versioned successors; retain revision and exact signs independently from scope mapping. See [operation contracts](../../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Refund-shaped debits require independently scoped matching and allocation. Equality or provider-cleared status cannot establish settlement, posting or income effect. See [operation contracts](../../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Keep provider and Book balances separate at the frozen import cut, including unmatched fees and coverage gaps; matching figures cannot repair missing records. See [operation contracts](../../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Pin the existing Banking compatibility behavior separately. Its automatic matcher uses a reference and one-cent tolerance across caller entries rather than only the account; its outstanding report reflects the last reconciliation. Neither result is qualified month coverage. New match confirmation must use explicitly scoped revisions and exact allocation, without retroactively replacing legacy output. See [operation contracts](../../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 112 reconciliation.** Do not equate imported, reported cleared or matched candidate with proven settlement, reconciliation or durable posting. See [depth review](../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md).


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns external observations, matching and reconciliation.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/banking/src/lib.rs:28` (`pub mod reconciliation;`): Current Banking crate root declares relationship, feed, integration and reconciliation as distinct modules.

Revision 56 source observation at 2187ba166dcc (blob 5601247e722108249673ec253c9aca5752205055): Banking splits feed, relationship, currency and reconciliation modules.
Proposed qualified behavior: Separate ingest, independently verified settlement, matched, approved reconciliation and posted; receipt at one boundary cannot qualify another.

Reconciliation rule: Master design preserves each existing source module as a verified implementation boundary separate from planned namespace expansion; new designs must not imply current implementation of their proposed functions.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
external observations, matching and reconciliation
   ↓
qualified reconciliation and treasury consumers
```

# Scalability

No semantic limit is imposed on qualified accounts, source lines or historical revisions. Apply explicit budgets and never silently truncate.

# Determinism

Pin approved revisions, units, method and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

# Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

# Testing

File-specific proposed acceptance (NotRun): Synthetic inventory of Banking capabilities includes an existing reconciliation interface and an as-yet-unimplemented planned document family; show implemented source boundary separately from planned design, no runtime claim.

Proposed acceptance IDs LQX01, LQX03, LQX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

## Revision 56 qualified bank intake and reconciliation

Use independent state axes: source status, completeness, match, approved reconciliation, external settlement evidence and Ledger posting evidence. In particular, legacy cleared and locally reconciled labels are not evidence of settlement or posting.

1. Authorize the immutable account-link ID, tenant, Book and purpose before fetching statement bytes. Stage with provider identity, statement ID and revision/digest plus schema/parser version. Preserve the raw input and normalized lines with scoped issuer line ID, observed and value dates, signed exact amount/currency and source kind. Missing input is not a zero amount.
2. Accept one effect for an identical scoped statement/line revision. Conflicting content on the same external ID must be quarantined or introduced as an explicit issuer amendment. Never deduplicate by amount or rewrite approved history. Carry opening/closing balances, terminal coverage proof and page continuity separately. Matching balances are necessary where applicable, not proof of completeness.
3. Build candidate matches against an independently qualified Book/ledger cut. Match only authorized mapped accounts with same currency, direction and an admissible date/reference window. Require explicit source-to-ledger links and policy for split or tolerance. Never consume a line twice unless independently allocated partitions exhaust its exact eligible amount. Candidate score, accounting approval and durable book effect remain different.
4. Commit an approved reconciliation against expected cut/revision with actor, policy and receipt. On a lost reply, query the original scoped operation; identical retry reuses the original receipt, changed bytes conflict. Before export, recheck current recipient and purpose. Revocation or ambiguous recovery does not cause a second mutation or disclosure.

Validate exact decimal arithmetic plus independently scoped provider completeness/settlement and Ledger evidence. Use Safe Rust, bounded reads and resumable cursor bound to source revision/authorization epoch. No live source or external effect is authorized by the proposed scenarios.


### Revision 77: Qualified bank evidence and reconciliation

**Status:** implementation design; acceptance BT77-01–08, BT77-12, BT77-16 NotRun. Keep existing routes, models and compatibility behavior. Existing flat `bank_feed.rs`, `integration.rs` and `reconciliation.rs` must not be compiled alongside a same-named directory root `mod.rs` by accident. Introduce nested modules by explicit paths while keeping legacy roots, or migrate the root and re-export existing names in a single reviewed change; preserve the public API. No files are moved in this handoff.

- Intake reserves `(Book, provider account namespace, original operation ID)` and pins content digest, raw source epoch, mapper version and consent revision. Stage source observations before qualification. Activate only after checking current consent against exact account/purpose. A stale revision leaves staged data unqualified and eligible for cleanup according to validated retention policy.
- One transaction durably records admitted observation identities, rejection evidence, contiguous checkpoint and operation outcome. If backend cannot supply that guarantee, reject qualified activation before writes. Resolve retry using original operation ID and digest. Same operation plus different meaning is Conflict; a lost reply does not prove abort. A later provider amendment links a scoped predecessor or remains disputed.
- Normalize exact signed amount, currency, source and dates without overwriting original evidence. Missing, invalid, unknown, unverified and exact zero are distinct. Deduplicate only authoritative source identity and equivalent material meaning. Distinct IDs sharing a memo remain distinct. Prefer evidence from the admitted scope; qualified native cash is never filled by the legacy placeholder.
- Matching operates on a frozen statement edition, cashbook cut, policy and scoped candidates. Accept only independently authorized exact candidates or policy-approved unique matches. Reserving a match consumes remaining capacity atomically and only once; incomplete or ambiguous inputs return explicit state. A cashbook match cannot be read as final settlement or ledger posting. Close through independently confirmed adjustments and complete source continuity, preserving original open items. Before activation of a migration, compare IDs and linked owner/currency evidence, not balance totals only.

## Rev157: Banking file-level implementation readiness

The pinned map contains 1,345 Rust paths. This overlay adds the remaining 1,248 colocated contracts and preserves original source and design content. [Acceptance and compatibility](BANKING-ACCEPTANCE-157.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
