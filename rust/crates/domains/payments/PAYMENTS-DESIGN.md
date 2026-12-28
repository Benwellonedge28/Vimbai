**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI PAYMENTS

### Comprehensive domain architecture and engineering design specification

| Specification           | Definition                                                                         |
| ----------------------- | ---------------------------------------------------------------------------------- |
| Target directory        | rust/crates/domains/payments/                                                      |
| Existing package        | vimbai_service_payments                                                            |
| Target readiness        | D4 — implementation readiness                                                      |
| Implementation language | Safe Rust                                                                          |
| Architecture            | Offline-first, distributed, federated, modular and resilient                       |
| Financial authority     | Ledger Core                                                                        |
| Domain responsibility   | Payment recording, payment evidence, POS integration and settlement reconciliation |
| Money custody           | Prohibited                                                                         |
| Direct money transfers  | Outside the crate's responsibility                                                 |
| Implementation strategy | Expand the existing crate without introducing a competing V2                       |

### PART I — ACTUAL REPOSITORY VERIFICATION

### 1\. Existing repository structure

I inspected the actual Vimbai repository using the Repository Manager.

Verified commit:

`68d22f34f8667b19d9bea887a26350c1241215df`

[View the verified Payments crate](https://github.com/Benwellonedge28/Vimbai/tree/68d22f34f8667b19d9bea887a26350c1241215df/rust/crates/domains/payments)

```text
rust/crates/domains/payments/
├── Cargo.toml
└── src/
    ├── lib.rs
    └── pos.rs
```

Existing Rust source

### 35,709 bytes

pos.rs

35,234 bytes

lib.rs

475 bytes

The existing crate primarily implements point-of-sale integration rather than comprehensive payment administration.

### 2\. Existing package manifest

The actual `Cargo.toml` contains:

```toml
[package]
name = "vimbai_service_payments"
version = "0.1.0"
edition = "2021"
description = "Vimbai Pay records: the point-of-sale devices a Book runs and the takings their terminals report"
license = "MIT"

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = { workspace = true }
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
```

The package name shall be preserved. Manifest conventions should be reconciled with the workspace before implementation.

### 3\. Existing architectural mandate

The actual `lib.rs` explicitly states:

> Vimbai is a record-keeping system and never moves money.

This is a fundamental architectural boundary.

The Payments crate shall become a comprehensive payment-recording and payment-interoperability domain without turning Vimbai into a bank, payment processor, electronic money issuer or custodian of user funds.

The existing crate also enforces:

```rust
#![forbid(unsafe_code)]
```

This requirement shall remain mandatory.

### 4\. Existing functionality

| Existing function         | Responsibility                         |
| ------------------------- | -------------------------------------- |
| pos_register_device()     | Register a POS device                  |
| pos_devices()             | List registered devices                |
| pos_device()              | Retrieve a device                      |
| pos_set_status()          | Update device status                   |
| pos_ingest()              | Record POS transactions                |
| pos_batch()               | Receive batches of transactions        |
| pos_transactions()        | List transactions                      |
| pos_transaction()         | Retrieve a transaction                 |
| pos_mark_synced()         | Mark transaction synchronisation state |
| pos_inventory_sync()      | Inventory integration                  |
| pos_reconcile_inventory() | Inventory reconciliation interface     |
| pos_sales_summary()       | Summarise POS takings                  |
| pos_webhook()             | Receive external provider information  |
| pos_metrics()             | POS operational metrics                |

The existing source recognises external reports from Square, Stripe and Shopify.

### 5\. Existing supported classifications

| Classification         | Current values                                  |
| ---------------------- | ----------------------------------------------- |
| Device states          | Online, offline, syncing, error                 |
| Transaction types      | Sale, refund, void, adjustment, layaway, return |
| Payment methods        | Cash, card, mobile, split, gift card, loyalty   |
| Synchronisation states | Pending, synced, failed, partial                |

These shall become extensible, typed and versioned classifications rather than permanently fixed vocabularies.

### 6\. Identified architectural limitations

| Existing behaviour                                         | Required improvement                                  |
| ---------------------------------------------------------- | ----------------------------------------------------- |
| Fixed 5,000-record retrieval limits                        | Indexed queries, pagination and complete aggregates   |
| Device status accepts arbitrary values                     | Validated state transitions                           |
| Inventory reconciliation always reports zero discrepancies | Actual evidence-based reconciliation                  |
| Caller can mark transactions synced                        | Authoritative synchronisation and accounting evidence |
| Fixed payment method vocabulary                            | Extensible payment method registry                    |
| Fixed transaction classifications                          | Versioned economic event classifications              |
| Duplicate POS records produce conflicts                    | Idempotent replay with payload-conflict detection     |
| Provider-specific mapping resides in pos.rs                | Isolated provider contracts and adapter bindings      |
| Missing provider amounts can default to zero               | Explicit validation and quarantine                    |
| Floating-point timestamp handling                          | Exact, typed timestamp representation                 |
| Unstructured payment details                               | Validated, privacy-preserving payment evidence        |

The source documentation also confirms that a previous implementation generated artificial journal references without actually posting transactions.

The current implementation deliberately removed that behaviour.

The expanded Payments crate must never generate fictitious journal references, settlement confirmations or financial success responses.

### PART II — PURPOSE AND RESPONSIBILITIES

### 7\. Fundamental purpose

Vimbai Payments shall provide a universal system for recording, validating, classifying, tracking, allocating and reconciling payments across every supported Book type, irrespective of the payment method, financial institution, currency, country or external payment provider.

Vimbai shall be able to understand payments without necessarily being involved in moving money.

The crate shall answer:

* Who paid whom?

* How much was paid?

* What payment method was used?

* What was the economic purpose?

* When did the payment occur?

* Which external institution processed it?

* Has the payment been independently confirmed?

* Which obligations or invoices does it relate to?

* Were processing fees deducted?

* Has the payment been reversed, refunded or disputed?

* Has Accounting recognised it?

* Does it reconcile with the authoritative ledger?

### 8\. Universal payment coverage

| Payment category       | Examples                                              |
| ---------------------- | ----------------------------------------------------- |
| Cash                   | Physical notes and coins                              |
| Banking                | Bank transfers, deposits, standing orders             |
| Mobile money           | Mobile wallets and mobile financial services          |
| Cards                  | Debit, credit and prepaid cards                       |
| Digital wallets        | External electronic wallets                           |
| Cheques                | Cheque receipts and payments                          |
| Direct debit           | Externally authorised collections                     |
| QR payments            | Merchant and person-to-person payments                |
| Contactless            | NFC-based payment evidence                            |
| POS                    | Retail and commercial terminal transactions           |
| Online payments        | E-commerce and external gateways                      |
| International payments | Cross-border transfers and remittances                |
| Gift cards             | Redemption and settlement evidence                    |
| Loyalty                | Points-based payment components                       |
| Vouchers               | Commercial and institutional vouchers                 |
| Split payments         | Multiple payment methods                              |
| Instalments            | Payments against scheduled obligations                |
| Non-cash settlement    | Barter, offset and other authorised settlements       |
| Digital assets         | Externally recorded digital asset settlement evidence |
| Custom methods         | Extensible jurisdiction-specific methods              |

Support for a payment method means Vimbai can accurately record and reconcile its economic effects. It does not imply Vimbai operates that payment network.

### 9\. Supported entities

Payments shall support personal, household, community, sole trader, partnership, company, cooperative, NPO, government, financial institution and international organisation Books.

A person recording a $1 cash payment and an international organisation reconciling millions of externally processed payments shall use the same underlying domain architecture.

### PART III — NON-DUPLICATION ARCHITECTURE

### 10\. Authoritative responsibility boundaries

| Component           | Responsibility                                                |
| ------------------- | ------------------------------------------------------------- |
| ledger_core         | Authoritative financial transactions and integrity            |
| ledger-services     | Ledger operations and account-purpose resolution              |
| Accounting          | Recognition, measurement and accounting treatment             |
| Payments            | Payment facts, evidence, status and external interoperability |
| Payables            | Supplier obligations and payable allocations                  |
| Receivables         | Customer obligations and receivable allocations               |
| Invoicing           | Invoice documents and lifecycle                               |
| Treasury            | Cash positions, liquidity and treasury operations             |
| Finance             | Financing and financial analysis                              |
| Inventory           | Stock quantities and inventory movements                      |
| Sales               | Commercial sales lifecycle                                    |
| Procurement         | Purchasing lifecycle                                          |
| Taxation            | Tax calculation and statutory obligations                     |
| Payroll             | Employment compensation                                       |
| Equity              | Ownership and capital transactions                            |
| Monetization        | Vimbai subscriptions and commercial entitlements              |
| Documents           | Document generation, rendering and storage                    |
| Multimodal and OCR+ | Extraction of payment evidence                                |
| Identity            | Authoritative participant identities                          |
| Security            | Security policy decisions and enforcement                     |
| RBAC and ABAC       | Access authorisation                                          |
| Risk                | Risk assessment and risk management                           |
| Compliance          | Regulatory requirements                                       |
| Audit               | Independent assurance                                         |
| Intelligence        | General intelligence and recommendations                      |
| Runtime             | Execution, scheduling and resource management                 |
| Database adapters   | Persistence and transaction isolation                         |
| Synchronisation     | Replication and distributed synchronisation                   |
| External adapters   | Provider-specific transport and communication                 |
| Application         | Cross-domain orchestration                                    |
| Common              | Shared types and exact monetary representation                |

The exact neighbouring package names and dependency directions require repository-wide verification. The table defines intended ownership, not claims that every named component already exists.

### 11\. Logical architecture

Cash

Banks

Mobile money

POS terminals

Online gateways

Other providers

External adapters and evidence intake

Read-only reports, authorised evidence and user records

### Vimbai Payments

Payment records and classifications

POS devices and transactions

Payment evidence and verification

External provider interoperability

Refunds, reversals and disputes

Settlement and reconciliation

Application orchestration

Payables

Receivables

Treasury

Accounting

Inventory

Taxation

Ledger Core

Authoritative financial transaction integrity

Common · Storage · Runtime · Synchronisation

### 12\. Prohibited responsibilities

The Payments crate shall not independently implement:

* Money custody or payment processing.

* Bank account operation.

* Card acquiring or card issuing.

* Electronic money issuance.

* Cryptocurrency wallets or private-key custody.

* Interbank clearing networks.

* General ledger or double-entry posting engines.

* Financial account balance authority.

* Tax calculation engines.

* Accounts payable or receivable subledgers.

* Inventory movement engines.

* Network transport or WebSocket servers.

* Cryptographic algorithms.

* Distributed consensus.

* Vimbai subscription pricing and entitlements.

### PART IV — ROOT DIRECTORY STRUCTURE

### 13\. Proposed crate root

```text
rust/crates/domains/payments/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── PAYMENTS-DESIGN.md
├── CHANGELOG.md
├── contracts/
├── policies/
├── standards/
├── profiles/
├── docs/
├── src/
├── tests/
├── benches/
└── examples/
```

All additional directories below represent proposed expansion of the verified existing crate.

### 14\. Foundation and shared domain models

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── payment_context.rs
│   ├── book_context.rs
│   ├── organisation_context.rs
│   ├── effective_time.rs
│   ├── provenance.rs
│   ├── version.rs
│   ├── invariants.rs
│   └── validation.rs
│
├── model/
│   ├── mod.rs
│   ├── payment.rs
│   ├── payment_component.rs
│   ├── payment_method.rs
│   ├── payment_direction.rs
│   ├── payment_status.rs
│   ├── payment_reference.rs
│   ├── participant.rs
│   ├── provider_reference.rs
│   ├── settlement.rs
│   ├── payment_evidence.rs
│   ├── refund.rs
│   ├── reversal.rs
│   ├── dispute.rs
│   └── reconciliation.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── repository.rs
    ├── provider_contract.rs
    ├── evidence_provider.rs
    ├── accounting_provider.rs
    ├── settlement_provider.rs
    ├── identity_provider.rs
    ├── policy_provider.rs
    └── operation_outcome.rs
```

Shared domain types shall be defined once and reused across all payment subsystems.

### PART V — PAYMENT REGISTRY

### 15\. Universal payment records

```text
src/registry/
├── mod.rs
├── payment_registry.rs
├── payment_identity.rs
├── payment_reference.rs
├── external_reference.rs
├── payment_source.rs
├── payment_classification.rs
├── payment_direction.rs
├── payment_purpose.rs
├── payment_relationship.rs
├── payment_history.rs
│
├── creation/
│   ├── mod.rs
│   ├── payment_request.rs
│   ├── payment_validation.rs
│   ├── participant_validation.rs
│   ├── amount_validation.rs
│   ├── currency_validation.rs
│   ├── evidence_validation.rs
│   └── duplicate_payment_guard.rs
│
└── lifecycle/
    ├── mod.rs
    ├── payment_recording.rs
    ├── payment_confirmation.rs
    ├── payment_correction.rs
    ├── payment_cancellation.rs
    ├── payment_reversal_binding.rs
    └── payment_closure.rs
```

Each payment shall retain its internal identity, external references, Book scope, participant references, monetary amount, currency, method, economic purpose, evidence and accounting relationships.

### PART VI — PAYMENT LIFECYCLE

### 16\. Independent state dimensions

```text
src/lifecycle/
├── mod.rs
├── lifecycle_context.rs
├── observation_state.rs
├── verification_state.rs
├── provider_state.rs
├── settlement_state.rs
├── accounting_state.rs
├── allocation_state.rs
├── reconciliation_state.rs
├── dispute_state.rs
├── synchronisation_state.rs
├── transition_validation.rs
├── transition_evidence.rs
└── lifecycle_history.rs
```

A single `synced` flag is insufficient to represent a payment's actual financial state.

| State dimension | Example states                                  |
| --------------- | ----------------------------------------------- |
| Observation     | Draft, recorded, corrected                      |
| Verification    | Unverified, verified, rejected                  |
| Provider        | Pending, authorised, captured, failed           |
| Settlement      | Unsettled, partially settled, settled, returned |
| Accounting      | Unrecognised, pending, committed, reversed      |
| Allocation      | Unallocated, partially allocated, allocated     |
| Reconciliation  | Unreconciled, matched, discrepancy              |
| Dispute         | None, open, resolved                            |
| Synchronisation | Local, pending, synchronised, conflict          |

These states must not be confused with one another.

Payment observed

User or external provider supplies payment information

Evidence validated

Identity, amount, currency and provenance checked

Payment recorded

Durable and idempotent domain record

Accounting recognition

Applicable financial treatment determined

Ledger commit

Authoritative financial receipt obtained

Settlement reconciliation

External settlement evidence compared

Reconciled payment

Applicable financial and external records agree

This illustrates one successful lifecycle. Accounting recognition may occur at different stages depending on the economic event and applicable accounting policies.

### PART VII — PAYMENT METHODS

### 17\. Extensible payment method registry

```text
src/methods/
├── mod.rs
├── method_registry.rs
├── method_definition.rs
├── method_classification.rs
├── method_capabilities.rs
├── method_validation.rs
├── method_version.rs
│
├── physical/
│   ├── mod.rs
│   ├── cash.rs
│   ├── cheque.rs
│   ├── money_order.rs
│   └── physical_voucher.rs
│
├── banking/
│   ├── mod.rs
│   ├── bank_transfer.rs
│   ├── bank_deposit.rs
│   ├── direct_debit.rs
│   ├── standing_order.rs
│   ├── domestic_transfer.rs
│   └── international_transfer.rs
│
├── cards/
│   ├── mod.rs
│   ├── debit_card.rs
│   ├── credit_card.rs
│   ├── prepaid_card.rs
│   ├── virtual_card.rs
│   └── contactless_card.rs
│
├── digital/
│   ├── mod.rs
│   ├── mobile_money.rs
│   ├── digital_wallet.rs
│   ├── qr_payment.rs
│   ├── online_payment.rs
│   └── digital_asset_evidence.rs
│
├── alternatives/
│   ├── mod.rs
│   ├── gift_card.rs
│   ├── loyalty_points.rs
│   ├── voucher.rs
│   ├── barter.rs
│   ├── offset.rs
│   └── non_cash_settlement.rs
│
└── composite/
    ├── mod.rs
    ├── split_payment.rs
    ├── mixed_currency_payment.rs
    ├── mixed_method_payment.rs
    └── custom_method.rs
```

Adding a new payment method shall not require rewriting the entire Payments crate.

### PART VIII — PAYMENT PARTICIPANTS

### 18\. Participant relationships

```text
src/participants/
├── mod.rs
├── payer_reference.rs
├── payee_reference.rs
├── merchant_reference.rs
├── customer_reference.rs
├── supplier_reference.rs
├── intermediary_reference.rs
├── financial_institution_reference.rs
├── beneficiary_reference.rs
├── agent_reference.rs
├── identity_binding.rs
├── participant_validation.rs
├── participant_relationship.rs
└── participant_privacy.rs
```

Identity shall remain responsible for authoritative identities.

Payments owns only the participant's role and relationship to a payment.

### PART IX — POINT-OF-SALE INTEGRATION

### 19\. Expansion of the existing `pos.rs`

```text
src/pos/
├── mod.rs
├── pos_context.rs
├── pos_registry.rs
├── pos_transaction.rs
├── pos_capabilities.rs
│
├── devices/
│   ├── mod.rs
│   ├── device_registry.rs
│   ├── device_identity.rs
│   ├── device_registration.rs
│   ├── device_configuration.rs
│   ├── device_status.rs
│   ├── device_capabilities.rs
│   ├── device_assignment.rs
│   ├── device_activation.rs
│   ├── device_suspension.rs
│   ├── device_revocation.rs
│   └── device_history.rs
│
├── terminals/
│   ├── mod.rs
│   ├── terminal_reference.rs
│   ├── physical_terminal.rs
│   ├── mobile_terminal.rs
│   ├── virtual_terminal.rs
│   ├── self_service_terminal.rs
│   └── terminal_status.rs
│
├── transactions/
│   ├── mod.rs
│   ├── transaction_intake.rs
│   ├── transaction_validation.rs
│   ├── transaction_identity.rs
│   ├── sale_binding.rs
│   ├── refund_binding.rs
│   ├── void_binding.rs
│   ├── adjustment_binding.rs
│   ├── layaway_binding.rs
│   ├── return_binding.rs
│   ├── split_tender_binding.rs
│   └── transaction_history.rs
│
├── batches/
│   ├── mod.rs
│   ├── batch_intake.rs
│   ├── batch_identity.rs
│   ├── batch_validation.rs
│   ├── batch_result.rs
│   ├── partial_batch.rs
│   ├── batch_replay.rs
│   └── batch_reconciliation.rs
│
├── sessions/
│   ├── mod.rs
│   ├── terminal_session.rs
│   ├── cashier_binding.rs
│   ├── session_opening.rs
│   ├── session_takings.rs
│   ├── session_closing.rs
│   └── session_reconciliation.rs
│
├── inventory/
│   ├── mod.rs
│   ├── sold_item_binding.rs
│   ├── returned_item_binding.rs
│   ├── inventory_movement_binding.rs
│   ├── inventory_sync_binding.rs
│   ├── inventory_discrepancy.rs
│   └── inventory_reconciliation.rs
│
├── synchronisation/
│   ├── mod.rs
│   ├── terminal_sequence.rs
│   ├── replay_detection.rs
│   ├── missing_transaction.rs
│   ├── out_of_order_transaction.rs
│   ├── offline_taking.rs
│   ├── sync_evidence.rs
│   └── sync_reconciliation.rs
│
└── summaries/
    ├── mod.rs
    ├── sales_summary.rs
    ├── terminal_summary.rs
    ├── cashier_summary.rs
    ├── tender_summary.rs
    ├── refund_summary.rs
    ├── session_summary.rs
    └── operational_metrics.rs
```

### 20\. Supported POS environments

Retail stores

Supermarkets

Mobile merchants

Restaurants

Fuel stations

Multi-branch businesses

Self-service terminals

Online commerce

Vimbai may provide its own POS recording interface while remaining independent of the external financial networks that execute card, banking and mobile money payments.

### PART X — CASH PAYMENTS

### 21\. Cash recording

```text
src/cash/
├── mod.rs
├── cash_payment.rs
├── cash_receipt.rs
├── cash_tender.rs
├── denomination_binding.rs
├── amount_tendered.rs
├── change_given.rs
├── cash_refund.rs
├── petty_cash_binding.rs
│
├── drawers/
│   ├── mod.rs
│   ├── drawer_reference.rs
│   ├── opening_float_binding.rs
│   ├── cash_takings.rs
│   ├── cash_removal_binding.rs
│   ├── closing_count.rs
│   └── drawer_reconciliation.rs
│
└── discrepancies/
    ├── mod.rs
    ├── cash_shortage.rs
    ├── cash_surplus.rs
    ├── counting_difference.rs
    └── discrepancy_resolution_binding.rs
```

Treasury owns cash balances and cash management. Payments owns evidence of individual cash payments and tender reconciliation.

### PART XI — BANK PAYMENTS

### 22\. Banking integration

```text
src/banking/
├── mod.rs
├── bank_reference.rs
├── bank_account_binding.rs
├── transfer_reference.rs
├── bank_payment_evidence.rs
│
├── transfers/
│   ├── mod.rs
│   ├── incoming_transfer.rs
│   ├── outgoing_transfer.rs
│   ├── domestic_transfer.rs
│   ├── international_transfer.rs
│   ├── internal_transfer_binding.rs
│   ├── transfer_confirmation.rs
│   └── returned_transfer.rs
│
├── collections/
│   ├── mod.rs
│   ├── direct_debit_evidence.rs
│   ├── standing_order_evidence.rs
│   ├── recurring_collection.rs
│   └── failed_collection.rs
│
└── statements/
    ├── mod.rs
    ├── bank_statement_binding.rs
    ├── statement_transaction_binding.rs
    ├── bank_reference_matching.rs
    ├── unidentified_payment.rs
    └── payment_reconciliation.rs
```

No bank transfer execution API shall be implemented inside this domain.

### PART XII — MOBILE MONEY AND DIGITAL WALLETS

### 23\. Mobile financial service integration

```text
src/mobile_money/
├── mod.rs
├── mobile_money_provider.rs
├── wallet_reference.rs
├── mobile_transaction_reference.rs
├── merchant_payment.rs
├── person_to_person_evidence.rs
├── agent_transaction_evidence.rs
├── cash_in_evidence.rs
├── cash_out_evidence.rs
├── transaction_confirmation.rs
├── provider_fee_binding.rs
├── transaction_reversal.rs
└── mobile_money_reconciliation.rs
```

### 24\. Digital wallets

```text
src/wallets/
├── mod.rs
├── external_wallet_reference.rs
├── wallet_provider_binding.rs
├── wallet_payment_evidence.rs
├── wallet_receipt_evidence.rs
├── wallet_funding_evidence.rs
├── wallet_withdrawal_evidence.rs
├── wallet_transfer_evidence.rs
├── wallet_refund_evidence.rs
└── wallet_reconciliation.rs
```

Vimbai shall support payment evidence from systems such as EcoCash and other regional and international providers when suitable integrations are available.

This does not require Vimbai to maintain custodial wallets or hold users' money.

### PART XIII — CARD PAYMENTS

### 25\. Card transaction evidence

```text
src/cards/
├── mod.rs
├── card_payment_reference.rs
├── masked_instrument_reference.rs
├── card_network_binding.rs
├── merchant_reference.rs
├── terminal_reference.rs
│
├── authorisations/
│   ├── mod.rs
│   ├── authorisation_evidence.rs
│   ├── authorisation_status.rs
│   ├── authorisation_expiry.rs
│   ├── declined_authorisation.rs
│   └── authorisation_reversal.rs
│
├── captures/
│   ├── mod.rs
│   ├── capture_evidence.rs
│   ├── partial_capture.rs
│   ├── multiple_capture.rs
│   ├── capture_failure.rs
│   └── capture_reconciliation.rs
│
├── clearing/
│   ├── mod.rs
│   ├── clearing_reference.rs
│   ├── clearing_evidence.rs
│   ├── clearing_difference.rs
│   └── clearing_reconciliation.rs
│
└── settlement/
    ├── mod.rs
    ├── acquirer_binding.rs
    ├── settlement_batch_binding.rs
    ├── merchant_fee_binding.rs
    └── card_settlement_reconciliation.rs
```

The crate shall not store card PINs, CVVs, full magnetic-stripe data or unnecessary full card numbers.

Provider-issued references and appropriately masked identifiers shall be preferred.

### PART XIV — CHEQUES AND PAYMENT INSTRUMENTS

### 26\. Cheque lifecycle

```text
src/cheques/
├── mod.rs
├── cheque_reference.rs
├── cheque_number.rs
├── drawer_reference.rs
├── drawee_reference.rs
├── cheque_received.rs
├── cheque_issued.rs
├── postdated_cheque.rs
├── cheque_deposit.rs
├── cheque_clearing.rs
├── dishonoured_cheque.rs
├── stale_cheque.rs
├── cancelled_cheque.rs
├── replacement_cheque.rs
└── cheque_reconciliation.rs
```

A cheque received is not automatically equivalent to cleared cash.

The crate must preserve the distinction between instrument receipt, deposit, clearance and final settlement.

### PART XV — SPLIT AND COMPOSITE PAYMENTS

### 27\. Composite payment subsystem

```text
src/composite/
├── mod.rs
├── composite_payment.rs
├── payment_component.rs
├── component_identity.rs
├── component_method.rs
├── component_amount.rs
├── component_currency.rs
├── component_evidence.rs
├── component_status.rs
├── partial_completion.rs
├── mixed_currency_binding.rs
├── component_refund.rs
├── component_reversal.rs
└── composite_reconciliation.rs
```

### 28\. Split payment illustration

### Composite payment example

Total purchase amount (USD)

Cash

Card

Mobile money

Cash

$50.00

Card

$60.00

Mobile money

$40.00

Total recorded tender

### $150.00

Remaining amount

### $0.00

Tender amounts reconcile

Illustrative calculation only. Actual completion requires valid evidence for every payment component.

Each component shall have its own identity, confirmation state, provider reference and reconciliation history.

### PART XVI — EXTERNAL PROVIDER INTEROPERABILITY

### 29\. Provider subsystem

```text
src/providers/
├── mod.rs
├── provider_registry.rs
├── provider_definition.rs
├── provider_identity.rs
├── provider_capabilities.rs
├── provider_configuration_binding.rs
├── provider_account_binding.rs
├── provider_version.rs
├── provider_health_binding.rs
│
├── contracts/
│   ├── mod.rs
│   ├── transaction_contract.rs
│   ├── refund_contract.rs
│   ├── dispute_contract.rs
│   ├── settlement_contract.rs
│   ├── statement_contract.rs
│   └── event_contract.rs
│
├── mapping/
│   ├── mod.rs
│   ├── transaction_mapping.rs
│   ├── amount_mapping.rs
│   ├── currency_mapping.rs
│   ├── timestamp_mapping.rs
│   ├── status_mapping.rs
│   ├── fee_mapping.rs
│   ├── refund_mapping.rs
│   └── settlement_mapping.rs
│
├── compatibility/
│   ├── mod.rs
│   ├── square_legacy.rs
│   ├── stripe_legacy.rs
│   └── shopify_legacy.rs
│
└── verification/
    ├── mod.rs
    ├── provider_identity_validation.rs
    ├── capability_validation.rs
    ├── schema_validation.rs
    ├── mapping_validation.rs
    └── provider_conformance.rs
```

### 30\. Extensible provider ecosystem

Potential integrations include:

| Provider category              | Examples                              |
| ------------------------------ | ------------------------------------- |
| Existing mappings              | Square, Stripe, Shopify               |
| African payment services       | EcoCash, Paynow, Flutterwave, M-Pesa  |
| International payment services | PayPal, Adyen, Worldpay               |
| Banking                        | Domestic and international banks      |
| Retail                         | External POS and merchant systems     |
| E-commerce                     | Online shops and marketplaces         |
| Custom                         | Organisation-specific payment systems |

Only the first row is verified in the existing source. The others are potential integrations, subject to provider access, contractual requirements and technical verification.

Provider-specific HTTP clients, authentication, webhook transport and network retry mechanisms shall belong to external adapters and Runtime.

Adding another provider shall require implementing its adapter and mapping contract, not rewriting the Payments domain.

### PART XVII — EXTERNAL EVENTS AND WEBHOOKS

### 31\. Event intake

```text
src/intake/
├── mod.rs
├── intake_context.rs
├── intake_envelope.rs
├── source_identity.rs
├── source_event_identity.rs
├── source_event_version.rs
│
├── validation/
│   ├── mod.rs
│   ├── source_validation.rs
│   ├── authenticity_binding.rs
│   ├── signature_evidence_binding.rs
│   ├── schema_validation.rs
│   ├── replay_validation.rs
│   └── timestamp_validation.rs
│
├── normalisation/
│   ├── mod.rs
│   ├── event_normalisation.rs
│   ├── amount_normalisation.rs
│   ├── currency_normalisation.rs
│   ├── reference_normalisation.rs
│   └── status_normalisation.rs
│
└── processing/
    ├── mod.rs
    ├── event_acceptance.rs
    ├── duplicate_event.rs
    ├── conflicting_event.rs
    ├── out_of_order_event.rs
    ├── unsupported_event.rs
    ├── quarantined_event.rs
    └── intake_receipt.rs
```

External events must be treated as untrusted until their source and evidence have been validated.

An external webhook must not directly bypass Accounting and create authoritative ledger entries.

### PART XVIII — PAYMENT EVIDENCE

### 32\. Evidence subsystem

```text
src/evidence/
├── mod.rs
├── evidence_registry.rs
├── evidence_identity.rs
├── evidence_type.rs
├── evidence_provenance.rs
├── evidence_integrity_binding.rs
│
├── sources/
│   ├── mod.rs
│   ├── user_declaration.rs
│   ├── payment_receipt_binding.rs
│   ├── bank_confirmation_binding.rs
│   ├── mobile_confirmation_binding.rs
│   ├── terminal_receipt_binding.rs
│   ├── provider_report_binding.rs
│   ├── statement_binding.rs
│   └── counterparty_confirmation.rs
│
├── verification/
│   ├── mod.rs
│   ├── evidence_validation.rs
│   ├── amount_verification.rs
│   ├── currency_verification.rs
│   ├── participant_verification.rs
│   ├── reference_verification.rs
│   ├── evidence_conflict.rs
│   └── verification_result.rs
│
└── history/
    ├── mod.rs
    ├── evidence_history.rs
    ├── evidence_revision.rs
    ├── superseded_evidence.rs
    └── evidence_access_binding.rs
```

### 33\. Evidence assurance levels

| Evidence                     | Interpretation                           |
| ---------------------------- | ---------------------------------------- |
| User declaration             | Payment reported by a user               |
| Receipt image                | Supporting document requiring validation |
| Counterparty confirmation    | Confirmation from another participant    |
| Authenticated provider event | Verified source reporting an event       |
| Provider settlement report   | Evidence of external settlement          |
| Bank statement match         | Independent reconciliation evidence      |
| Ledger receipt               | Authoritative internal accounting commit |

No single evidence type shall be assumed universally sufficient.

The applicable evidence requirements shall depend on the payment method, organisation and financial risk.

### PART XIX — PAYMENT MATCHING AND ALLOCATION

### 34\. Payment matching

```text
src/matching/
├── mod.rs
├── matching_context.rs
├── matching_request.rs
├── matching_policy.rs
├── matching_candidate.rs
├── matching_result.rs
│
├── methods/
│   ├── mod.rs
│   ├── exact_reference_match.rs
│   ├── invoice_reference_match.rs
│   ├── amount_match.rs
│   ├── participant_match.rs
│   ├── date_range_match.rs
│   ├── composite_match.rs
│   └── assisted_match_binding.rs
│
└── exceptions/
    ├── mod.rs
    ├── unmatched_payment.rs
    ├── ambiguous_payment.rs
    ├── duplicate_reference.rs
    ├── amount_difference.rs
    ├── currency_difference.rs
    └── manual_resolution.rs
```

### 35\. Allocation boundaries

```text
src/allocation/
├── mod.rs
├── payment_availability.rs
├── allocation_request.rs
├── allocation_reference.rs
├── payable_allocation_binding.rs
├── receivable_allocation_binding.rs
├── invoice_allocation_binding.rs
├── payroll_allocation_binding.rs
├── tax_allocation_binding.rs
├── capital_allocation_binding.rs
├── unapplied_payment.rs
├── partial_application.rs
├── allocation_capacity_guard.rs
├── allocation_receipt.rs
└── allocation_reconciliation.rs
```

Payments owns the available payment amount and its application references.

Payables and Receivables own their respective obligation-level allocation rules.

A payment must not be independently consumed by several domains beyond its available amount.

### PART XX — SETTLEMENT MANAGEMENT

### 36\. External settlement evidence

```text
src/settlements/
├── mod.rs
├── settlement_registry.rs
├── settlement_identity.rs
├── settlement_reference.rs
├── settlement_context.rs
├── settlement_status.rs
│
├── batches/
│   ├── mod.rs
│   ├── settlement_batch.rs
│   ├── batch_transaction_binding.rs
│   ├── batch_gross_amount.rs
│   ├── batch_net_amount.rs
│   ├── batch_fee_binding.rs
│   ├── batch_adjustment_binding.rs
│   └── batch_reconciliation.rs
│
├── positions/
│   ├── mod.rs
│   ├── pending_settlement.rs
│   ├── partial_settlement.rs
│   ├── completed_settlement.rs
│   ├── delayed_settlement.rs
│   ├── withheld_settlement.rs
│   ├── failed_settlement.rs
│   └── returned_settlement.rs
│
└── confirmation/
    ├── mod.rs
    ├── settlement_evidence.rs
    ├── provider_confirmation.rs
    ├── bank_confirmation_binding.rs
    ├── accounting_confirmation_binding.rs
    ├── settlement_discrepancy.rs
    └── settlement_reconciliation.rs
```

### 37\. Gross-to-net settlement

Illustrative merchant settlement

### $10,000.00

Gross customer payments

Net bank settlement

$9,100

Processing fees

$300

Customer refunds

$400

Provider reserve withheld

$200

Unexplained difference

$0.00

The crate shall preserve gross payments, fees, refunds, reserves and net settlement separately.

A net bank deposit must not automatically be treated as gross sales revenue.

### PART XXI — PAYMENT FEES

### 38\. Fees and deductions

```text
src/fees/
├── mod.rs
├── fee_reference.rs
├── fee_classification.rs
├── processing_fee.rs
├── merchant_service_fee.rs
├── bank_charge.rs
├── mobile_money_fee.rs
├── transfer_fee.rs
├── interchange_fee_binding.rs
├── network_fee_binding.rs
├── currency_conversion_fee.rs
├── fee_tax_binding.rs
├── fee_refund.rs
├── fee_adjustment.rs
├── fee_allocation.rs
├── accounting_binding.rs
└── fee_reconciliation.rs
```

Fees shall be recorded using actual provider evidence or explicitly identified estimates.

General pricing engines and tax calculations shall not be duplicated.

### PART XXII — REFUNDS, VOIDS AND REVERSALS

### 39\. Refunds

```text
src/refunds/
├── mod.rs
├── refund_registry.rs
├── refund_identity.rs
├── original_payment_binding.rs
├── refund_request_record.rs
├── refund_reason.rs
├── refund_eligibility.rs
├── refundable_amount.rs
├── full_refund.rs
├── partial_refund.rs
├── multiple_refunds.rs
├── refund_component.rs
├── refund_confirmation.rs
├── failed_refund.rs
├── refund_reversal.rs
├── accounting_binding.rs
└── refund_reconciliation.rs
```

### 40\. Voids and reversals

```text
src/reversals/
├── mod.rs
├── reversal_reference.rs
├── original_payment_reference.rs
├── authorisation_void.rs
├── capture_reversal.rs
├── settlement_reversal.rs
├── returned_payment.rs
├── duplicate_payment_correction.rs
├── reversal_evidence.rs
├── reversal_validation.rs
├── accounting_reversal_binding.rs
└── reversal_reconciliation.rs
```

The system must distinguish a voided authorisation from a refund of an already completed payment.

Committed financial history must never be silently deleted.

### PART XXIII — DISPUTES AND CHARGEBACKS

### 41\. Payment dispute management

```text
src/disputes/
├── mod.rs
├── dispute_registry.rs
├── dispute_reference.rs
├── dispute_reason.rs
├── dispute_status.rs
├── disputed_payment.rs
├── disputed_amount.rs
│
├── chargebacks/
│   ├── mod.rs
│   ├── chargeback_reference.rs
│   ├── chargeback_notice.rs
│   ├── provisional_chargeback.rs
│   ├── chargeback_fee.rs
│   ├── chargeback_confirmation.rs
│   ├── chargeback_reversal.rs
│   └── chargeback_reconciliation.rs
│
├── evidence/
│   ├── mod.rs
│   ├── transaction_evidence.rs
│   ├── delivery_evidence_binding.rs
│   ├── customer_confirmation.rs
│   ├── dispute_document_binding.rs
│   └── evidence_submission_binding.rs
│
└── resolution/
    ├── mod.rs
    ├── dispute_deadline.rs
    ├── resolution_reference.rs
    ├── dispute_accepted.rs
    ├── dispute_rejected.rs
    ├── partial_resolution.rs
    ├── accounting_binding.rs
    └── dispute_reconciliation.rs
```

Payments tracks the financial dispute lifecycle. It does not operate the provider's chargeback network or independently adjudicate disputes.

### PART XXIV — GIFT CARDS, VOUCHERS AND LOYALTY

### 42\. Alternative tender evidence

```text
src/alternative_tender/
├── mod.rs
│
├── gift_cards/
│   ├── mod.rs
│   ├── gift_card_reference.rs
│   ├── issuance_binding.rs
│   ├── redemption_evidence.rs
│   ├── partial_redemption.rs
│   ├── remaining_value_binding.rs
│   └── redemption_reconciliation.rs
│
├── vouchers/
│   ├── mod.rs
│   ├── voucher_reference.rs
│   ├── voucher_classification.rs
│   ├── voucher_redemption.rs
│   ├── voucher_settlement.rs
│   └── voucher_reconciliation.rs
│
└── loyalty/
    ├── mod.rs
    ├── loyalty_program_binding.rs
    ├── points_redemption.rs
    ├── monetary_value_binding.rs
    ├── mixed_tender_binding.rs
    └── loyalty_reconciliation.rs
```

Payments shall record redemption and settlement facts. It shall not duplicate loyalty-program management, stored-value issuance or authoritative outstanding liabilities.

### PART XXV — RECURRING AND SCHEDULED PAYMENTS

### 43\. Recurring payment observations

```text
src/recurring/
├── mod.rs
├── recurring_payment_reference.rs
├── mandate_reference_binding.rs
├── subscription_reference_binding.rs
├── expected_payment_schedule.rs
├── occurrence_identity.rs
├── observed_occurrence.rs
├── missed_payment.rs
├── duplicate_occurrence.rs
├── variable_payment.rs
├── cancelled_mandate_binding.rs
├── recurring_payment_reconciliation.rs
└── scheduler_binding.rs
```

Payments may track expected and observed recurring payments.

It shall not initiate automatic debits, duplicate Payables' recurring obligations or implement Vimbai's monetization engine.

### PART XXVI — MULTI-CURRENCY PAYMENTS

### 44\. Currency integration

```text
src/currency/
├── mod.rs
├── payment_currency.rs
├── original_currency.rs
├── settlement_currency.rs
├── functional_currency_binding.rs
├── presentation_currency_binding.rs
├── exchange_rate_binding.rs
├── exchange_rate_evidence.rs
├── converted_amount_binding.rs
├── cross_currency_payment.rs
├── cross_currency_refund.rs
├── conversion_fee_binding.rs
├── realised_difference_binding.rs
└── currency_reconciliation.rs
```

The original payment amount and currency must remain preserved even when a payment is settled in a different currency.

Accounting owns authoritative foreign exchange recognition and measurement.

### PART XXVII — CROSS-BORDER PAYMENTS

### 45\. International payment evidence

```text
src/cross_border/
├── mod.rs
├── cross_border_reference.rs
├── originating_jurisdiction.rs
├── destination_jurisdiction.rs
├── originating_institution_binding.rs
├── intermediary_institution_binding.rs
├── beneficiary_institution_binding.rs
├── remittance_evidence.rs
├── correspondent_payment_evidence.rs
├── intermediary_fee_binding.rs
├── settlement_delay.rs
├── regulatory_evidence_binding.rs
└── cross_border_reconciliation.rs
```

International payment records shall support different currencies, settlement conventions, jurisdictions and reporting requirements without hardcoding individual countries.

### PART XXVIII — PAYMENT RECONCILIATION

### 46\. Reconciliation subsystem

```text
src/reconciliation/
├── mod.rs
├── reconciliation_context.rs
├── reconciliation_request.rs
├── reconciliation_snapshot.rs
├── reconciliation_result.rs
│
├── sources/
│   ├── mod.rs
│   ├── pos_reconciliation.rs
│   ├── bank_reconciliation_binding.rs
│   ├── provider_reconciliation.rs
│   ├── mobile_money_reconciliation.rs
│   ├── cash_reconciliation.rs
│   ├── settlement_reconciliation.rs
│   ├── refund_reconciliation.rs
│   └── ledger_reconciliation_binding.rs
│
├── matching/
│   ├── mod.rs
│   ├── one_to_one.rs
│   ├── one_to_many.rs
│   ├── many_to_one.rs
│   ├── many_to_many.rs
│   ├── batch_matching.rs
│   └── partial_matching.rs
│
├── discrepancies/
│   ├── mod.rs
│   ├── missing_payment.rs
│   ├── missing_settlement.rs
│   ├── duplicate_payment.rs
│   ├── amount_difference.rs
│   ├── fee_difference.rs
│   ├── currency_difference.rs
│   ├── timing_difference.rs
│   ├── unexplained_deduction.rs
│   └── accounting_difference.rs
│
└── resolution/
    ├── mod.rs
    ├── discrepancy_investigation.rs
    ├── correction_request.rs
    ├── tolerance_policy_binding.rs
    ├── authorised_resolution.rs
    ├── reconciliation_approval.rs
    └── reconciliation_evidence.rs
```

### 47\. Reconciliation architecture

POS and merchant records

Provider settlement reports

Bank and cash evidence

Payment reconciliation

Match references, amounts, currencies, fees and settlement evidence

Matched

Discrepancy

Authoritative accounting and ledger verification

A reconciliation result must distinguish exact agreement, authorised tolerance, unresolved discrepancy, incomplete evidence and stale information.

An unimplemented comparison must never report that everything reconciles.

### PART XXIX — ACCOUNTING INTEGRATION

### 48\. Accounting facts and recognition

```text
src/accounting/
├── mod.rs
├── accounting_context.rs
├── account_purpose_binding.rs
├── payment_dimension_binding.rs
├── provider_dimension_binding.rs
│
├── facts/
│   ├── mod.rs
│   ├── incoming_payment_fact.rs
│   ├── outgoing_payment_fact.rs
│   ├── cash_payment_fact.rs
│   ├── card_capture_fact.rs
│   ├── mobile_payment_fact.rs
│   ├── settlement_fact.rs
│   ├── provider_fee_fact.rs
│   ├── refund_fact.rs
│   ├── chargeback_fact.rs
│   ├── reserve_withholding_fact.rs
│   ├── reserve_release_fact.rs
│   └── reversal_fact.rs
│
├── recognition/
│   ├── mod.rs
│   ├── recognition_request.rs
│   ├── recognition_policy_binding.rs
│   ├── journal_draft_binding.rs
│   ├── committed_receipt.rs
│   ├── rejected_receipt.rs
│   ├── uncertain_outcome.rs
│   └── reversal_binding.rs
│
└── verification/
    ├── mod.rs
    ├── ledger_reference_validation.rs
    ├── committed_amount_validation.rs
    ├── accounting_state_validation.rs
    └── accounting_reconciliation.rs
```

### 49\. Example: externally processed card sale

A business makes a $100 sale through an external card processor. The processor deducts a $3 fee and subsequently deposits $97 into the business bank account.

Illustrative accounting treatment, assuming immediate revenue recognition and no tax:

When the sale is recognised:

| Account                      | Debit | Credit |
| ---------------------------- | ----- | ------ |
| Payment processor receivable | $100  |        |
| Sales revenue                |       | $100   |

When settlement occurs:

| Account                      | Debit | Credit |
| ---------------------------- | ----- | ------ |
| Bank                         | $97   |        |
| Payment processing expense   | $3    |        |
| Payment processor receivable |       | $100   |

Payments provides the facts and supporting evidence.

Accounting determines the applicable accounting treatment.

Ledger Core commits the authoritative entries.

### 50\. Immediate end-to-end processing

When a valid payment is entered, Vimbai shall process all applicable financial consequences without waiting for the end of a month or financial year.

Where evidence or authority is missing, the payment shall remain explicitly pending rather than being falsely represented as complete.

### PART XXX — EXACT MONETARY ARITHMETIC

### 51\. Payment-specific monetary invariants

```text
src/figures/
├── mod.rs
├── payment_total.rs
├── gross_amount.rs
├── net_amount.rs
├── fee_total.rs
├── tax_amount_binding.rs
├── refunded_amount.rs
├── refundable_amount.rs
├── reversed_amount.rs
├── disputed_amount.rs
├── available_amount.rs
├── allocated_amount.rs
├── settlement_total.rs
├── residual_amount.rs
└── monetary_reconciliation.rs
```

The crate shall use `vimbai_common::Money` and preserve Vimbai's six-decimal wire-boundary policy.

Mandatory rules include exact arithmetic, deterministic rounding, explicit currency compatibility, no binary floating-point financial calculations, no silent zero fallbacks and no unexplained over-allocation.

The original provider monetary representation must also be preserved where required for verification.

For example, a provider reporting an amount in minor units must be converted according to the actual currency and provider contract—not an assumption that every currency has two decimal places.

### PART XXXI — DOCUMENTS AND MULTIMODAL INTEGRATION

### 52\. Payment documents

```text
src/documents/
├── mod.rs
├── payment_receipt_binding.rs
├── cash_receipt_binding.rs
├── terminal_receipt_binding.rs
├── bank_transfer_receipt_binding.rs
├── mobile_money_receipt_binding.rs
├── remittance_advice_binding.rs
├── settlement_statement_binding.rs
├── refund_receipt_binding.rs
├── chargeback_notice_binding.rs
├── payment_voucher_binding.rs
├── reconciliation_report_binding.rs
└── document_verification_binding.rs
```

### 53\. OCR and multimodal evidence

```text
src/extraction/
├── mod.rs
├── receipt_extraction_binding.rs
├── bank_slip_extraction_binding.rs
├── terminal_receipt_extraction_binding.rs
├── payment_screenshot_binding.rs
├── mobile_confirmation_binding.rs
├── statement_extraction_binding.rs
├── extracted_field_mapping.rs
├── extraction_confidence_binding.rs
├── human_review_binding.rs
└── extraction_provenance.rs
```

Users shall be able to capture payment evidence from physical receipts, photographs, screenshots, statements and electronic documents.

Extracted information shall produce a draft or evidence record, not an automatically confirmed payment.

### PART XXXII — SECURITY AND PRIVACY

### 54\. Security integration

```text
src/security/
├── mod.rs
├── actor_context_binding.rs
├── book_scope_binding.rs
├── organisation_scope_binding.rs
├── device_authority_binding.rs
├── provider_authority_binding.rs
├── payment_access_binding.rs
├── evidence_access_binding.rs
├── settlement_access_binding.rs
├── refund_authority_binding.rs
├── correction_authority_binding.rs
├── segregation_of_duties.rs
├── sensitive_data_guard.rs
├── export_authorisation.rs
└── security_evidence.rs
```

### 55\. Privacy requirements

```text
src/privacy/
├── mod.rs
├── payment_data_classification.rs
├── participant_data_minimisation.rs
├── instrument_masking.rs
├── sensitive_reference_binding.rs
├── redaction_binding.rs
├── retention_policy_binding.rs
├── disclosure_authorisation.rs
└── privacy_evidence.rs
```

Payments shall consume authoritative identity, RBAC, ABAC and Security decisions.

It shall never trust a client-supplied role, approval or verification flag as authoritative proof.

Cryptography, key management and secure storage shall remain with their respective infrastructure components.

### PART XXXIII — FRAUD INDICATORS

### 56\. Payment-specific fraud evidence

```text
src/fraud_evidence/
├── mod.rs
├── duplicate_payment_signal.rs
├── duplicate_refund_signal.rs
├── altered_receipt_signal.rs
├── conflicting_provider_event_signal.rs
├── excessive_refund_signal.rs
├── unexpected_fee_signal.rs
├── unusual_chargeback_signal.rs
├── terminal_identity_conflict.rs
├── unauthorised_device_signal.rs
├── unexplained_settlement_signal.rs
├── abnormal_payment_sequence.rs
├── repeated_failed_payment_signal.rs
├── payment_reference_reuse_signal.rs
├── risk_escalation_binding.rs
└── incident_binding.rs
```

These are explainable indicators, not definitive findings of fraud.

Risk, Security and Compliance shall own the applicable assessment and response policies.

### PART XXXIV — OFFLINE-FIRST PAYMENTS

### 57\. Offline recording

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── local_payment_record.rs
├── local_cash_payment.rs
├── local_receipt_evidence.rs
├── local_pos_taking.rs
├── cached_method_registry.rs
├── cached_provider_mapping.rs
├── cached_authority_binding.rs
├── provisional_payment.rs
├── deferred_verification.rs
├── deferred_accounting_binding.rs
├── offline_batch.rs
├── replay_identity.rs
├── synchronisation_binding.rs
└── offline_reconciliation.rs
```

### 58\. Offline capabilities

| Operation                           | Offline support                          |
| ----------------------------------- | ---------------------------------------- |
| Record cash payment                 | Yes                                      |
| Record receipt evidence             | Yes                                      |
| Record POS sale                     | Yes                                      |
| Record external payment declaration | Yes                                      |
| View local payment history          | Yes                                      |
| Generate payment summaries          | Yes, from available records              |
| Commit authorised local accounting  | Yes, where local authority permits       |
| Confirm external bank transfer      | Requires sufficient evidence             |
| Verify live provider status         | Requires provider access                 |
| Synchronise shared records          | When permitted connectivity is available |
| Execute external money transfer     | Outside Payments responsibility          |

Vimbai shall not require an internet connection merely to record a payment that has already occurred.

### PART XXXV — DISTRIBUTED AND FEDERATED OPERATIONS

### 59\. Distributed domain contracts

```text
src/distributed/
├── mod.rs
├── distributed_context.rs
├── payment_authority_scope.rs
├── device_authority_binding.rs
├── provider_authority_binding.rs
├── delegated_recording.rs
├── authority_epoch_binding.rs
├── shared_payment_reference.rs
├── distributed_event_identity.rs
├── partition_context.rs
├── conflicting_payment.rs
├── conflicting_refund.rs
├── conflicting_allocation.rs
├── duplicate_event_detection.rs
├── authoritative_confirmation.rs
├── cross_entity_reconciliation.rs
└── federation_binding.rs
```

Offline mobile

Merchant POS

Self-hosted organisation

Managed deployment

Authorised synchronisation and federation

Independent Books, organisations and deployment authorities

A failure in one merchant, provider, organisation or deployment must not bring the entire Vimbai ecosystem down.

Payments defines domain conflict semantics. Runtime and Synchronisation own the distributed infrastructure.

### PART XXXVI — CONCURRENCY AND IDEMPOTENCY

### 60\. Concurrency contracts

```text
src/concurrency/
├── mod.rs
├── operation_identity.rs
├── expected_version.rs
├── payment_identity_guard.rs
├── provider_event_guard.rs
├── terminal_sequence_guard.rs
├── payment_state_guard.rs
├── refund_capacity_guard.rs
├── allocation_capacity_guard.rs
├── settlement_version_guard.rs
├── batch_identity_guard.rs
├── evidence_version_guard.rs
├── conflict_classification.rs
└── reconciliation_binding.rs
```

### 61\. Concurrent refund example

Original refundable payment

### $1,000

Refund record A

### $700

Refund record B

### $500

Refund capacity validation

Combined requests exceed the refundable amount

A accepted first

$700

B conflicts

Only $300 remains

Illustrative commit ordering. If both refunds have already occurred externally, both facts must be preserved and the excess reported as a discrepancy.

### 62\. Idempotency semantics

| Repeated operation                  | Required outcome                           |
| ----------------------------------- | ------------------------------------------ |
| Same identity and same payload      | Return existing outcome                    |
| Same identity and different payload | Explicit conflict                          |
| Duplicate provider event            | No duplicate financial effect              |
| Repeated POS batch                  | Previously accepted items remain unchanged |
| Repeated accounting request         | No duplicate ledger posting                |
| Out-of-order event                  | Preserve evidence and resolve valid state  |
| Concurrent allocation               | No unexplained over-allocation             |
| Repeated settlement report          | No duplicate settlement recognition        |

Database adapters provide atomic persistence and isolation. Payments defines the domain invariants.

### PART XXXVII — RESILIENCE AND RECOVERY

### 63\. Recovery subsystem

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_payment_record.rs
├── interrupted_pos_batch.rs
├── interrupted_provider_intake.rs
├── interrupted_verification.rs
├── interrupted_accounting.rs
├── interrupted_allocation.rs
├── interrupted_settlement.rs
├── interrupted_refund.rs
├── uncertain_provider_outcome.rs
├── uncertain_accounting_outcome.rs
├── uncertain_settlement_outcome.rs
├── projection_recovery_binding.rs
├── duplicate_operation_detection.rs
├── recovery_plan.rs
├── recovery_verification.rs
└── recovery_evidence.rs
```

### 64\. Failure requirements

| Failure                       | Required behaviour                      |
| ----------------------------- | --------------------------------------- |
| Power loss                    | Recover durable payment records         |
| Duplicate terminal submission | No duplicate financial effect           |
| Provider unavailable          | Preserve pending verification           |
| Webhook arrives out of order  | Validate against authoritative evidence |
| Invalid provider payload      | Reject or quarantine                    |
| Accounting timeout            | Preserve uncertain accounting outcome   |
| Settlement timeout            | Do not invent settlement confirmation   |
| Partial batch failure         | Preserve individual item outcomes       |
| Database failure              | No false success                        |
| Projection corruption         | Rebuild from authoritative records      |
| Network partition             | Protect shared financial authority      |
| Provider shutdown             | Preserve historical payment records     |
| Organisation failure          | Contain the affected failure domain     |

Where cross-component atomicity is unavailable, durable workflow state, idempotency and reconciliation shall prevent duplicate financial effects.

### PART XXXVIII — REPORTING AND CONTINUOUS VISIBILITY

### 65\. Payment reporting

```text
src/reporting/
├── mod.rs
├── reporting_context.rs
├── reporting_snapshot.rs
├── reporting_period.rs
│
├── payments/
│   ├── mod.rs
│   ├── payment_register.rs
│   ├── incoming_payments.rs
│   ├── outgoing_payments.rs
│   ├── payment_method_summary.rs
│   ├── participant_payment_history.rs
│   └── historical_payment_position.rs
│
├── merchants/
│   ├── mod.rs
│   ├── terminal_takings.rs
│   ├── branch_takings.rs
│   ├── cashier_takings.rs
│   ├── merchant_payment_summary.rs
│   └── tender_summary.rs
│
├── settlements/
│   ├── mod.rs
│   ├── pending_settlements.rs
│   ├── completed_settlements.rs
│   ├── settlement_batch_report.rs
│   ├── fee_report.rs
│   └── settlement_delay_report.rs
│
├── exceptions/
│   ├── mod.rs
│   ├── refund_report.rs
│   ├── reversal_report.rs
│   ├── chargeback_report.rs
│   ├── dispute_report.rs
│   ├── unmatched_payment_report.rs
│   └── discrepancy_report.rs
│
└── freshness/
    ├── mod.rs
    ├── committed_version.rs
    ├── projection_progress.rs
    ├── consistency_status.rs
    └── report_provenance.rs
```

### 66\. Illustrative Payments dashboard

### Payments overview

Illustrative data

Gross incoming payments

### $128,450

Outgoing payments

### $84,200

Pending settlements

### $12,600

Processing fees

### $2,150

Refunds

### $1,280

Unreconciled amount

### $450

### Incoming and outgoing payments

### Payment methods

Production reports shall disclose their accounting and reconciliation freshness. Incoming payments are not automatically revenue.

Users must be able to retrieve payment information at any authorised minute, hour, day, month or year without waiting for conventional closing periods.

### PART XXXIX — PAYMENT ANALYTICS AND INTELLIGENCE

### 67\. Domain-specific analytics

```text
src/analytics/
├── mod.rs
├── payment_volume.rs
├── payment_method_distribution.rs
├── provider_distribution.rs
├── provider_fee_analysis.rs
├── settlement_duration.rs
├── settlement_failure_rate.rs
├── refund_frequency.rs
├── chargeback_frequency.rs
├── terminal_performance.rs
├── payment_completion_rate.rs
├── reconciliation_rate.rs
├── historical_comparison.rs
└── analytics_evidence.rs
```

### 68\. Intelligence signals

```text
src/signals/
├── mod.rs
├── delayed_settlement_signal.rs
├── missing_payment_signal.rs
├── duplicate_payment_signal.rs
├── increasing_fee_signal.rs
├── unusual_refund_signal.rs
├── unusual_chargeback_signal.rs
├── provider_failure_signal.rs
├── terminal_discrepancy_signal.rs
├── unreconciled_payment_signal.rs
├── recurring_payment_change_signal.rs
└── intelligence_binding.rs
```

Vimbai Intelligence may consume these signals to explain payment patterns and recommend appropriate actions.

General forecasting, AI inference and intelligence execution remain outside Payments.

### PART XL — COMPLIANCE AND AUDIT

### 69\. Compliance bindings

```text
src/compliance/
├── mod.rs
├── payment_jurisdiction_binding.rs
├── payment_method_requirement.rs
├── provider_eligibility_binding.rs
├── merchant_requirement_binding.rs
├── transaction_reporting_binding.rs
├── cross_border_requirement_binding.rs
├── sanctions_screening_binding.rs
├── financial_crime_policy_binding.rs
├── card_data_requirement_binding.rs
├── record_retention_binding.rs
└── compliance_evidence.rs
```

### 70\. Audit evidence

```text
src/audit/
├── mod.rs
├── payment_record_evidence.rs
├── participant_evidence.rs
├── provider_event_evidence.rs
├── terminal_evidence.rs
├── verification_evidence.rs
├── accounting_evidence.rs
├── allocation_evidence.rs
├── settlement_evidence.rs
├── refund_evidence.rs
├── dispute_evidence.rs
├── reconciliation_evidence.rs
├── historical_provenance.rs
└── audit_binding.rs
```

Payments must expose independently verifiable records without becoming an independent compliance or audit engine.

### PART XLI — POLICY AND CONFIGURATION

### 71\. Payment policies

```text
src/policies/
├── mod.rs
├── payment_policy.rs
├── policy_registry.rs
├── policy_version.rs
├── policy_resolution.rs
├── policy_validation.rs
│
├── methods/
│   ├── mod.rs
│   ├── method_eligibility.rs
│   ├── method_capability.rs
│   └── currency_compatibility.rs
│
├── evidence/
│   ├── mod.rs
│   ├── evidence_requirement.rs
│   ├── verification_requirement.rs
│   └── source_trust_binding.rs
│
├── settlement/
│   ├── mod.rs
│   ├── settlement_requirement.rs
│   ├── settlement_tolerance.rs
│   └── fee_classification.rs
│
├── corrections/
│   ├── mod.rs
│   ├── refund_requirement.rs
│   ├── reversal_requirement.rs
│   └── correction_requirement.rs
│
└── reconciliation/
    ├── mod.rs
    ├── matching_policy.rs
    ├── discrepancy_policy.rs
    └── freshness_requirement.rs
```

No arbitrary hardcoded business limits shall exist for payment amounts, providers, terminals, currencies, participants, transaction volumes, payment methods or reporting periods.

Resource limits must nevertheless be enforced through configurable, deployment-aware policies.

### PART XLII — BOOK-SPECIFIC PROFILES

### 72\. Profile configuration

```text
payments/profiles/
├── profile.schema.json
├── personal/
│   └── default.json
├── household/
│   └── default.json
├── community/
│   └── default.json
├── sole_trader/
│   └── default.json
├── partnership/
│   └── default.json
├── company/
│   └── default.json
├── npo/
│   └── default.json
├── government/
│   └── default.json
├── enterprise/
│   └── default.json
└── custom/
```

### 73\. Different user experiences

Personal

Money received, money paid, receipts, payment methods and payment history.

Household

Shared bills, household contributions, family payments and supporting receipts.

Community

Member contributions, subscriptions, donations and community expenditure.

Small business

Cash sales, mobile money, POS records, supplier payments and reconciliation.

Enterprise

Multiple providers, terminals, branches, settlement batches, fees and chargebacks.

Government

Public receipts, expenditure evidence, institutional settlements and accountability.

Adding a new Book type shall require adapting its profile and application integration rather than rewriting Payments.

### PART XLIII — DOMAIN EVENTS AND QUERIES

### 74\. Domain events

```text
src/events/
├── mod.rs
├── payment_event.rs
├── payment_recorded.rs
├── payment_verified.rs
├── payment_corrected.rs
├── payment_reversed.rs
├── device_registered.rs
├── device_status_changed.rs
├── pos_transaction_received.rs
├── provider_event_received.rs
├── provider_event_rejected.rs
├── settlement_observed.rs
├── settlement_confirmed.rs
├── settlement_failed.rs
├── fee_recorded.rs
├── refund_observed.rs
├── refund_confirmed.rs
├── chargeback_received.rs
├── dispute_opened.rs
├── dispute_resolved.rs
├── accounting_confirmed.rs
├── reconciliation_completed.rs
├── discrepancy_detected.rs
└── publication_binding.rs
```

### 75\. Query subsystem

```text
src/queries/
├── mod.rs
├── payment_lookup.rs
├── external_reference_lookup.rs
├── participant_payment_lookup.rs
├── provider_payment_lookup.rs
├── terminal_lookup.rs
├── terminal_transaction_lookup.rs
├── settlement_lookup.rs
├── refund_lookup.rs
├── dispute_lookup.rs
├── pending_payment_query.rs
├── unreconciled_payment_query.rs
├── historical_payment_query.rs
├── committed_snapshot.rs
├── pagination_binding.rs
├── streaming_query.rs
└── aggregate_query.rs
```

The platform Events component owns event delivery infrastructure.

All aggregates must cover the complete applicable dataset, not an arbitrarily truncated list.

### PART XLIV — IMPORT, EXPORT AND MIGRATION

### 76\. Payment import

```text
src/import/
├── mod.rs
├── import_request.rs
├── source_mapping.rs
├── bank_statement_mapping.rs
├── mobile_money_mapping.rs
├── pos_transaction_mapping.rs
├── provider_statement_mapping.rs
├── historical_payment_mapping.rs
├── fee_mapping.rs
├── refund_mapping.rs
├── settlement_mapping.rs
├── duplicate_detection.rs
├── import_preview.rs
├── import_validation.rs
└── import_reconciliation.rs
```

### 77\. Payment export

```text
src/export/
├── mod.rs
├── export_request.rs
├── export_scope.rs
├── payment_export.rs
├── terminal_export.rs
├── settlement_export.rs
├── refund_export.rs
├── fee_export.rs
├── dispute_export.rs
├── reconciliation_export.rs
├── regulatory_export_binding.rs
├── redaction_binding.rs
└── export_receipt.rs
```

Generic CSV, spreadsheet, PDF and encrypted Book serialization shall remain with their respective components.

### 78\. Legacy migration

```text
src/migration/
├── mod.rs
├── legacy_pos_device.rs
├── legacy_pos_transaction.rs
├── legacy_device_status.rs
├── legacy_payment_method.rs
├── legacy_transaction_kind.rs
├── legacy_sync_status.rs
├── legacy_payment_details.rs
├── legacy_timestamp.rs
├── legacy_provider_mapping.rs
├── legacy_amount_conversion.rs
├── legacy_inventory_reconciliation.rs
├── legacy_journal_reference.rs
├── legacy_record_limit.rs
├── ledger_link_reconciliation.rs
├── migration_validation.rs
└── migration_receipt.rs
```

### 79\. Compatibility subsystem

```text
src/compatibility/
├── mod.rs
├── legacy_pos_exports.rs
├── legacy_commands.rs
├── legacy_responses.rs
├── legacy_service_routes.rs
├── legacy_provider_contracts.rs
├── contract_versions.rs
├── deprecation.rs
└── compatibility_validation.rs
```

### 80\. Existing function migration mapping

| Existing function         | Proposed destination                          |
| ------------------------- | --------------------------------------------- |
| pos_register_device()     | pos/devices/device_registration.rs            |
| pos_devices()             | pos/devices/ and queries/                     |
| pos_device()              | queries/terminal_lookup.rs                    |
| pos_set_status()          | pos/devices/device_status.rs                  |
| pos_ingest()              | pos/transactions/transaction_intake.rs        |
| pos_batch()               | pos/batches/                                  |
| pos_transactions()        | queries/terminal_transaction_lookup.rs        |
| pos_transaction()         | queries/payment_lookup.rs                     |
| pos_mark_synced()         | pos/synchronisation/ and compatibility façade |
| pos_inventory_sync()      | pos/inventory/inventory_sync_binding.rs       |
| pos_reconcile_inventory() | pos/inventory/inventory_reconciliation.rs     |
| pos_sales_summary()       | pos/summaries/sales_summary.rs                |
| pos_webhook()             | intake/ and providers/                        |
| pos_metrics()             | pos/summaries/operational_metrics.rs          |

Existing callers and persisted records must be reconciled before removing legacy exports.

Historical artificial journal references, if present in migrated data, must not be accepted as proof of actual ledger commits.

### PART XLV — SCALABILITY AND RESOURCE MANAGEMENT

### 81\. Workload contracts

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── bulk_payment_intake.rs
├── bulk_pos_intake.rs
├── bulk_provider_intake.rs
├── bulk_statement_import.rs
├── bulk_verification.rs
├── settlement_batch_processing.rs
├── reconciliation_workload.rs
├── historical_reporting_workload.rs
├── projection_rebuild_workload.rs
├── streaming_contract.rs
├── partitioning_contract.rs
├── cancellation_contract.rs
└── resource_requirements.rs
```

### 82\. Scalability targets

Single offline device

Personal cash payments and receipts

Small merchant

Multiple payment methods and POS records

Multi-branch enterprise

Concurrent terminals and provider settlements

Large institutional deployment

Partitioned payment intake and reconciliation

Government infrastructure

Distributed institutional payment evidence

Global Vimbai ecosystem

Billions of financial events across independent organisations

Required capabilities include indexed lookups, incremental projections, cursor pagination, streaming imports, bounded memory consumption, backpressure, workload cancellation, independent organisation partitions and reconstructible financial views.

Actual throughput guarantees must be established through representative benchmarks.

### PART XLVI — MACHINE-READABLE CONTRACTS

### 83\. Contract directory

```text
payments/contracts/
├── payment.schema.json
├── payment-component.schema.json
├── payment-method.schema.json
├── payment-participant.schema.json
├── payment-evidence.schema.json
├── payment-status.schema.json
├── pos-device.schema.json
├── pos-terminal.schema.json
├── pos-transaction.schema.json
├── pos-batch.schema.json
├── terminal-session.schema.json
├── provider.schema.json
├── provider-event.schema.json
├── provider-mapping.schema.json
├── cash-payment.schema.json
├── bank-payment.schema.json
├── mobile-money-payment.schema.json
├── card-payment.schema.json
├── cheque-payment.schema.json
├── composite-payment.schema.json
├── payment-allocation.schema.json
├── settlement.schema.json
├── settlement-batch.schema.json
├── payment-fee.schema.json
├── refund.schema.json
├── reversal.schema.json
├── dispute.schema.json
├── chargeback.schema.json
├── recurring-payment.schema.json
├── reconciliation-result.schema.json
├── accounting-fact.schema.json
├── committed-receipt.schema.json
├── operation-outcome.schema.json
└── payment-event.schema.json
```

Each contract shall define versioning, scope, validation, monetary representation, provenance, authorisation, failure semantics and compatibility requirements.

### PART XLVII — TESTING AND VERIFICATION

### 84\. Test directory

```text
payments/tests/
├── conformance/
├── integration/
├── registry/
├── lifecycle/
├── methods/
├── participants/
├── pos/
│   ├── devices/
│   ├── transactions/
│   ├── batches/
│   ├── sessions/
│   ├── inventory/
│   └── synchronisation/
├── cash/
├── banking/
├── mobile_money/
├── wallets/
├── cards/
├── cheques/
├── composite/
├── providers/
├── intake/
├── evidence/
├── matching/
├── allocation/
├── settlements/
├── fees/
├── refunds/
├── reversals/
├── disputes/
├── alternative_tender/
├── recurring/
├── currency/
├── cross_border/
├── reconciliation/
├── accounting/
├── security/
├── privacy/
├── concurrency/
├── offline/
├── distributed/
├── recovery/
├── fault_injection/
├── property/
├── migration/
├── compatibility/
└── scale/
```

### 85\. Benchmark directory

```text
payments/benches/
├── payment_lookup.rs
├── payment_intake.rs
├── duplicate_detection.rs
├── pos_transaction_intake.rs
├── pos_batch_processing.rs
├── concurrent_terminal_intake.rs
├── provider_event_normalisation.rs
├── evidence_validation.rs
├── composite_payment.rs
├── payment_matching.rs
├── settlement_batch_processing.rs
├── refund_validation.rs
├── reconciliation.rs
├── historical_reporting.rs
├── bulk_import.rs
└── projection_rebuild.rs
```

### 86\. Mandatory acceptance criteria

| Scenario                      | Required outcome                                |
| ----------------------------- | ----------------------------------------------- |
| Duplicate payment submission  | No duplicate financial effect                   |
| Conflicting duplicate payload | Explicit conflict                               |
| Unknown payment method        | Validated extension or explicit rejection       |
| Invalid amount                | Rejected                                        |
| Missing provider amount       | No silent zero substitution                     |
| Invalid device status         | Rejected                                        |
| Unauthorised terminal         | Prevented from submitting authoritative records |
| Duplicate POS batch           | Idempotent replay                               |
| Split payment                 | Component amounts reconcile                     |
| Partial card capture          | Correct independent status                      |
| Failed payment                | Not represented as settled                      |
| Returned cheque               | Appropriate reversal evidence                   |
| Duplicate refund              | No duplicate recognition                        |
| Concurrent refund requests    | No unexplained excess                           |
| External excess refund        | Preserve facts and report discrepancy           |
| Provider fee deduction        | Gross and net amounts preserved                 |
| Missing settlement            | Explicit unresolved status                      |
| Chargeback                    | Correct dispute and accounting relationship     |
| Out-of-order provider events  | Consistent lifecycle                            |
| Forged webhook                | Rejected or quarantined                         |
| Missing ledger receipt        | No false accounting confirmation                |
| Inventory mismatch            | Actual discrepancy reported                     |
| Large transaction register    | No silent truncation                            |
| Cross-Book access             | Prevented unless authorised                     |
| Network partition             | Shared authority protected                      |
| Power interruption            | Recoverable                                     |
| Provider outage               | Other providers remain operational              |
| Invalid historical data       | Explicit error or quarantine                    |
| Rust safety                   | No unsafe code                                  |
| Ledger integration            | No competing financial ledger                   |
| Money custody                 | No custodial functionality                      |

### PART XLVIII — FUNDAMENTAL GUARANTEES

### 87\. Required financial characteristics

| Guarantee        | Payments interpretation                                       |
| ---------------- | ------------------------------------------------------------- |
| Atomicity        | Related financial state changes commit consistently           |
| Consistency      | Payment facts, allocations and settlement evidence reconcile  |
| Isolation        | Concurrent and cross-organisation operations remain protected |
| Durability       | Committed payment records survive failures                    |
| Immutability     | Historical evidence remains preserved                         |
| Determinism      | Equivalent inputs produce equivalent domain outcomes          |
| Idempotency      | Repeated events do not duplicate financial effects            |
| Traceability     | Every payment traces to its source                            |
| Recoverability   | Interrupted operations safely reconcile                       |
| Confidentiality  | Sensitive payment information remains protected               |
| Accountability   | Decisions and corrections remain verifiable                   |
| Interoperability | New payment providers integrate through defined contracts     |
| Reproducibility  | Historical payment positions can be reconstructed             |

These guarantees must be verified end to end with Accounting, Ledger Core, Storage, Security and Runtime.

### PART XLIX — DOCUMENTATION REQUIREMENTS

### 88\. Documentation structure

```text
payments/docs/
├── architecture/
│   ├── overview.md
│   ├── domain-boundaries.md
│   ├── payment-model.md
│   ├── payment-lifecycle.md
│   ├── payment-methods.md
│   ├── pos-architecture.md
│   ├── provider-interoperability.md
│   ├── evidence-model.md
│   ├── settlement-model.md
│   ├── refund-model.md
│   ├── dispute-model.md
│   ├── reconciliation-model.md
│   ├── accounting-integration.md
│   ├── monetary-invariants.md
│   ├── security-model.md
│   ├── privacy-model.md
│   ├── concurrency-model.md
│   ├── offline-model.md
│   └── distributed-model.md
├── subsystems/
├── files/
├── contracts/
├── policies/
├── standards/
├── migration/
├── operations/
└── verification/
```

### 89\. Independent per-file design contracts

Every implementation file shall have a corresponding design contract containing:

```text
PURPOSE
STATUS
SCOPE
RESPONSIBILITIES
NON_RESPONSIBILITIES
DEPENDENCIES
PUBLIC_CONTRACT
INPUTS
OUTPUTS
STATE_MODEL
DOMAIN_INVARIANTS
MONETARY_INVARIANTS
SECURITY_REQUIREMENTS
PRIVACY_REQUIREMENTS
CONCURRENCY
RESOURCE_REQUIREMENTS
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
IMPLEMENTATION_REQUIREMENTS
VERIFICATION_REQUIREMENTS
FREEZE_CRITERIA
```

The final documentation format must conform to the repository's applicable `AGENTS.md` and engineering governance.

No empty placeholder implementations shall be accepted.

### PART L — CONSOLIDATED TARGET STRUCTURE

### 90\. Complete proposed crate overview

```text
rust/crates/domains/payments/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── PAYMENTS-DESIGN.md
├── CHANGELOG.md
├── contracts/
├── policies/
├── standards/
├── profiles/
├── docs/
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── result.rs
│   │
│   ├── foundation/
│   ├── model/
│   ├── contracts/
│   ├── registry/
│   ├── lifecycle/
│   ├── methods/
│   ├── participants/
│   ├── pos/
│   ├── cash/
│   ├── banking/
│   ├── mobile_money/
│   ├── wallets/
│   ├── cards/
│   ├── cheques/
│   ├── composite/
│   ├── providers/
│   ├── intake/
│   ├── evidence/
│   ├── matching/
│   ├── allocation/
│   ├── settlements/
│   ├── fees/
│   ├── refunds/
│   ├── reversals/
│   ├── disputes/
│   ├── alternative_tender/
│   ├── recurring/
│   ├── currency/
│   ├── cross_border/
│   ├── reconciliation/
│   ├── accounting/
│   ├── figures/
│   ├── documents/
│   ├── extraction/
│   ├── security/
│   ├── privacy/
│   ├── fraud_evidence/
│   ├── offline/
│   ├── distributed/
│   ├── concurrency/
│   ├── recovery/
│   ├── reporting/
│   ├── analytics/
│   ├── signals/
│   ├── compliance/
│   ├── audit/
│   ├── policies/
│   ├── events/
│   ├── queries/
│   ├── import/
│   ├── export/
│   ├── migration/
│   ├── compatibility/
│   └── workloads/
│
├── tests/
├── benches/
└── examples/
```

The proposed architecture contains 54 top-level source subsystems.

These represent logical responsibilities. Closely related files may be consolidated where doing so improves maintainability without weakening their independent contracts.

### PART LI — IMPLEMENTATION ROADMAP

### 91\. Dependency-first implementation

* Repository reconciliation — Inspect all existing consumers, neighbouring crates, governance documents and authoritative interfaces.

* Foundation — Establish typed payment models, identifiers, scope and exact monetary contracts.

* Legacy correctness — Correct arbitrary status acceptance, incomplete queries, invalid amount fallbacks and fictitious reconciliation results.

* Payment registry — Implement universal payment identities, lifecycle and evidence relationships.

* POS expansion — Strengthen existing device, transaction, batch and session management.

* Payment methods — Implement extensible method classification and evidence contracts.

* Provider interoperability — Separate external mappings from transport and authentication infrastructure.

* Evidence verification — Implement provenance, authenticity bindings and conflict detection.

* Accounting integration — Establish authoritative financial recognition and committed ledger receipts.

* Settlement and allocation — Implement settlement evidence, fees, payment availability and domain bindings.

* Corrections — Implement refunds, reversals, chargebacks and disputes.

* Reconciliation — Implement actual provider, terminal, payment and ledger comparisons.

* Continuous reporting — Implement complete, historical and incremental payment views.

* Security and distributed operations — Verify authority, privacy, concurrency, offline recording and federation.

* Recovery and migration — Preserve historical records and safely recover interrupted operations.

* Production assurance — Complete conformance tests, benchmarks, independent file contracts and D4 readiness assessment.

### PART LII — ULTIMATE CHARACTERISTICS

### 92\. Target capabilities

Universal payment recording

Offline-first

Self-hostable

Federated

Distributed

Concurrent

Resilient

Recoverable

Idempotent

Deterministic

Exact monetary arithmetic

Multi-currency

Multi-jurisdiction

Multi-organisation

Multi-Book

POS integration

Bank integration

Mobile money integration

Card payment evidence

Digital wallet evidence

Cheque management

Split payments

Provider interoperability

Payment verification

Settlement reconciliation

Payment fee recording

Refund management

Chargeback management

Dispute management

Continuous reporting

OCR integration

Multimodal integration

Privacy-first

Zero-trust integration

Auditable

Extensible

Resource-aware

Database-neutral

Backward-compatible

Safe Rust

Non-custodial

No direct money transfers

These are target characteristics, not verified capabilities of the current crate.

### PART LIII — STRATEGIC ARCHITECTURAL POSITION

### 93\. Vimbai Payments versus a payment processor

| Capability                                     | Vimbai Payments | External payment processor             |
| ---------------------------------------------- | --------------- | -------------------------------------- |
| Record payments                                | Yes             | Yes                                    |
| Record payment evidence                        | Yes             | Yes                                    |
| Reconcile multiple providers                   | Yes             | Varies                                 |
| Work offline for local records                 | Yes             | Varies                                 |
| Integrate financial accounting                 | Yes             | Varies                                 |
| Hold customer money                            | No              | May                                    |
| Execute money transfers                        | No              | Yes                                    |
| Issue payment cards                            | No              | May                                    |
| Operate payment networks                       | No              | May                                    |
| Provide universal Book-level financial history | Yes             | Generally limited to provider activity |
| Remain independent of individual providers     | Yes             | Generally not                          |

This distinction is particularly important for Vimbai's long-term independence.

A user could receive money through a bank, mobile money provider, card terminal or cash and have all those transactions represented consistently inside Vimbai.

Vimbai would become the unified financial record of those payments without needing to become the institution that moves the money.

### 94\. Final authoritative boundaries

| Question                                     | Responsible component                                 |
| -------------------------------------------- | ----------------------------------------------------- |
| What payment occurred?                       | Payments                                              |
| What evidence supports it?                   | Payments                                              |
| Which external provider processed it?        | Payments                                              |
| What obligation was discharged?              | Payables or Receivables                               |
| What goods or services were sold?            | Sales and Inventory                                   |
| What invoice was issued?                     | Invoicing                                             |
| What cash is available?                      | Treasury                                              |
| How should the payment be recognised?        | Accounting                                            |
| What is the authoritative financial balance? | Ledger Core                                           |
| How is payment information persisted?        | Database adapters                                     |
| How are distributed records synchronised?    | Synchronisation                                       |
| How is access authorised?                    | Security, RBAC and ABAC                               |
| Who actually moves the money?                | External financial institutions and payment providers |

Payments owns payment facts and evidence. Payables and Receivables own obligations. Treasury owns liquidity. Accounting owns financial recognition. Ledger Core owns financial transaction integrity.

### PART LIV — FINAL REPOSITORY ASSESSMENT

### 95\. Verification status

| Requirement                           | Status                  |
| ------------------------------------- | ----------------------- |
| Existing Payments directory           | Verified                |
| Package manifest                      | Verified                |
| lib.rs                                | Retrieved and inspected |
| pos.rs                                | Retrieved in sections   |
| Existing public function inventory    | Inspected               |
| Existing documented limitations       | Identified              |
| Expanded target architecture          | Specified               |
| Non-custodial architectural boundary  | Preserved               |
| Cross-crate dependency reconciliation | Outstanding             |
| Independent per-file design contracts | Outstanding             |
| Implementation                        | Not performed           |
| Compilation and testing               | Not performed           |
| D4 readiness freeze                   | Outstanding             |



## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 092 implementation handoff reconciliation.** Trade credit recording never initiates funds movement, automated collections or customer contact. See [operation contracts](../../../../review/BATCH-092-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-092-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 090 implementation handoff reconciliation.** Prohibit payout initiation and duplicate cash effects; external observation alone cannot settle refund payable. See [operation contracts](../../../../review/BATCH-090-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-090-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 089 implementation handoff reconciliation.** Preserve observational POS reconciliation behavior without interpreting it as a qualified inventory comparison. See [operation contracts](../../../../review/BATCH-089-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-089-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 082 implementation handoff reconciliation.** Shared-cost applications are inert durable register entries and never initiate transfers. See [operation contracts](../../../../review/BATCH-082-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-082-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 081 implementation handoff reconciliation.** Confirm independently posted inbound application without issuing a transfer or duplicating cash. See [operation contracts](../../../../review/BATCH-081-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-081-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 080 implementation handoff reconciliation.** Accrual, reversal and payable issuance do not initiate or establish payment. See [operation contracts](../../../../review/BATCH-080-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-080-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 079 implementation handoff reconciliation.** Reimbursement is non-custodial and cannot invoke outbound payment execution. See [operation contracts](../../../../review/BATCH-079-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-079-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 074 implementation handoff reconciliation.** Scheduled commitments and matching remain observational. Do not dispatch a payment, reminder or collection from this capability. See [operation contracts](../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 073 implementation handoff reconciliation.** Write-off and recovery are recordkeeping, not collection or a payment instruction; provider callback is not independent cash evidence. See [operation contracts](../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** Observe independently executed actions only; a request or approved internal refund hold cannot schedule or send money. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** Intercompany settlement is observational and non-custodial; provider acknowledgment is not either Bank side or owner application. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 059 implementation handoff reconciliation.** Observation remains non-custodial and no payout, collection or refund is generated by marking an asset retired. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Keep payroll observation non-custodial; accepted provider message, independent bank debit and allocated payout are distinct. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Preserve non-custodial observation, provider gross/net, fees and independently confirmed cash events as separate evidence. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** A dispute notice, provider decision, principal account movement and refund request are separate. Post-settlement review never initiates contest, payment, transfer, reserve or refund. See [operation contracts](../../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Add separate split-tender observation profile, with no payment execution, cash custody, or implicit bank settlement. Preserve pinned one-method legacy POS envelope and its pending journal status. See [operation contracts](../../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** External outflow evidence is observational. No provider transfer, custody, reserve or refund initiated by recording a supplier advance, applying a note or reconciling a bill. See [operation contracts](../../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Customer order/cancellation neither moves money nor initiates refund; require separate qualified provider observations. See [operation contracts](../../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** The transfer profile issues no funds movement, vendor settlement or custody reservation of money. Any observed external expenses require separate owning evidence. See [operation contracts](../../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** A stock adjustment never moves funds, creates custody or establishes an external provider event. See [operation contracts](../../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Accept separately attested vendor payment observations, not execution or custody. A match or approved supplier claim does not move money. See [operation contracts](../../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Preserve pinned POS transaction kinds, rounding, conflict and pending journal fields. New refund evidence is an observation and does not move money. See [operation contracts](../../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Importing observations, validating a portable Book and enrolling a new device never initiate funding, custody or provider settlement. See [operation contracts](../../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Month review can record and qualify observations only. It never initiates fund movement, reserves custody or advances provider state. See [operation contracts](../../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Treat recorded tender, drawer count, refund observation and external settlement as distinct. Count or linked return alone never sends funds. No cash custody or movement is authorized by day close. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 113 reconciliation.** Retain non-custodial POS observation and compatibility sync without inferring transfer, stock or ledger effects. See [depth review](../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md).


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns payment observations and allocation scope.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Observed pinned source `rust/crates/domains/payments/src/lib.rs:11` (`pub mod pos;`): Payments root currently declares POS handling as a distinct source module.

Revision 57 source observation at 2187ba166dcc (blob dfd443ee16a8e099bb1393f2ad7d92c378b8732c): Payments includes POS plus separate architecture for refunds, disputes and settlements.

Proposed qualified behavior: Record externally sourced evidence with revision; no funds custody, payment initiation or automatic assumption that a charge, refund or posting happened.

Revision 47 source observation at 2187ba166dcc (blob dfd443ee16a8e099bb1393f2ad7d92c378b8732c): Payments contains POS compatibility, not proof of provider settlement.
Proposed protected behavior: Handle external observation, invoice allocation, clearing and posting independently with distinct stable keys.

Reconciliation rule: Master design must separate current POS observation source behavior and proposed Payments contracts, and retain independently sourced settlement and ledger ownership.

# Integration

```text
authorized commerce evidence and original operation
   ↓
payment observations and allocation scope
   ↓
qualified operations and accounting consumers
```

# Scalability

No semantic limit is imposed on eligible documents, parties or stock movements. Apply explicit bounded work budgets.

# Determinism

Freeze policy, source cut and exact ordering.

# Resource safety

Use bounded Safe Rust; never hold store locks during external I/O.

# Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

# Testing

File-specific proposed acceptance (NotRun): Synthetic taking record P is present in current POS but future settlement contract S remains design-only; implementation view reports source-backed P and S NotRun.

Proposed acceptance IDs IRX08, IRX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OS07, OS09, OS10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

### Revision 81: Non-custodial payment evidence, fee reconciliation and refunds

**Status:** proposed; SP81 acceptance cases NotRun. POS sync is a transport/ingestion status only. No source routes or provider calls change in this handoff.

- Establish immutable observations with independent source/provider identity, canonical Book/participant relation, exact original currency and amount, direction, digest and source cut. Equivalent replay returns original observation; conflicting same-key data remain quarantined and do not qualify another application. Scope-gate evidence preview and exports with minimal disclosures.
- Provider USD 100 gross and USD 3 witnessed fee reconciles to independent USD 97 bank net only if relationship IDs and full coverage also match. Track terminal sync, provider evidence, bank settlement, open item applications, stock and ledger independently. Never treat coincidentally equal totals or transport receipts as evidence of effect.
- Refunds record external observations and tentative internal requests only. Effective capacity accounts for prior confirmed refunds and unresolved claims. An unknown outcome keeps the reservation until original operation resolves; a proven no-effect outcome may release capacity. Provider confirmation does not mutate Receivables, Payables or the ledger by itself. When an application is reversed, refer to its exact original namespace and amount rather than treating the event as a new unlinked payment. Test concurrent application and restart against a transactional capability before qualified writes.

## Rev158: Payments file-level implementation readiness

The pinned map contains 1,062 Rust paths. This overlay adds the remaining 996 colocated contracts and preserves original source and design content. [Acceptance and compatibility](PAYMENTS-ACCEPTANCE-158.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
