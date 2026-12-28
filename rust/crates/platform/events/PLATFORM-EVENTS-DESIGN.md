**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI EVENTS

### Comprehensive platform architecture and engineering design specification

| Specification           | Definition                                                                     |
| ----------------------- | ------------------------------------------------------------------------------ |
| Target directory        | rust/crates/platform/events/                                                   |
| Existing package        | vimbai_service_events                                                          |
| Proposed document       | EVENTS-DESIGN.md                                                               |
| Architectural layer     | Platform                                                                       |
| Target readiness        | D4 — implementation readiness                                                  |
| Implementation language | Safe Rust                                                                      |
| Primary responsibility  | Event publication, distribution, subscriptions, delivery, streaming and replay |
| Architecture            | Offline-first, distributed, federated, sovereign and resilient                 |
| Financial authority     | Ledger Core                                                                    |
| Intended scale          | Single offline device through global distributed infrastructure                |

### PART I — ACTUAL REPOSITORY INSPECTION

### 1\. Verified repository structure

I accessed the actual Vimbai repository through the Repository Manager.

Verified commit:

`27f387fd1639b4bbfee31e704f3d813f6e918deb`

[View the verified Events crate on GitHub](https://github.com/Benwellonedge28/Vimbai/tree/27f387fd1639b4bbfee31e704f3d813f6e918deb/rust/crates/platform/events)

The existing structure is:

```text
rust/crates/platform/events/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── broker.rs
    ├── events.rs
    ├── realtime.rs
    └── sockets.rs
```

Existing Rust source

### 79,483 bytes

events.rs

31,248 bytes

realtime.rs

22,433 bytes

broker.rs

14,336 bytes

sockets.rs

10,294 bytes

lib.rs

1,172 bytes

### 2\. Existing package manifest

The actual manifest declares:

```toml
[package]
name = "vimbai_service_events"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "The Book event bus: publishing an event, the subscriptions that listen, and every delivery attempt."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
vimbai_webhooks = { path = "../webhooks" }
serde_json = { workspace = true }
tokio = { version = "1", features = ["sync", "rt", "time"] }
lapin = "2"
futures-util = { version = "0.3", default-features = false, features = ["std"] }
```

The existing package name and workspace conventions should be preserved.

### 3\. Existing responsibilities

| Existing file | Actual responsibility                                                                         |
| ------------- | --------------------------------------------------------------------------------------------- |
| events.rs     | Event publication, persistent events, subscriptions, webhook dispatch and delivery records    |
| broker.rs     | RabbitMQ-compatible AMQP broker integration, cross-pod fan-out and reconnection               |
| realtime.rs   | Book event normalisation, duplicate suppression, channel broadcasting and delivery statistics |
| sockets.rs    | Process-local socket registry and broker relay health                                         |
| lib.rs        | Public module exports and architectural boundaries                                            |

The crate already prohibits unsafe Rust:

```rust
#![forbid(unsafe_code)]
```

### 4\. Existing persistent record kinds

The Events crate currently declares:

```rust
RecordKind::new("BusEvent", "OWNS_BUS_EVENT");

RecordKind::new(
    "BusSubscription",
    "OWNS_BUS_SUBSCRIPTION"
);

RecordKind::new(
    "BusDelivery",
    "OWNS_BUS_DELIVERY"
);

RecordKind::new(
    "RealtimeDelivery",
    "OWNS_REALTIME_DELIVERY"
);

RecordKind::new(
    "RealtimeBroadcast",
    "OWNS_REALTIME_BROADCAST"
);
```

These existing records must be preserved and migrated appropriately.

### 5\. Existing architectural strengths

Vimbai already has a meaningful event infrastructure foundation.

| Capability                         | Existing evidence                |
| ---------------------------------- | -------------------------------- |
| Persistent event records           | Implemented                      |
| Store-first publication            | Existing documented behaviour    |
| Book-scoped subscriptions          | Implemented                      |
| Enabled subscription filtering     | Implemented                      |
| Immutable delivery-attempt records | Existing documented behaviour    |
| Webhook signing                    | Delegated to the Webhooks crate  |
| Cross-pod distribution             | AMQP topic exchange              |
| Per-pod queues                     | Implemented                      |
| Real-time Book channels            | Implemented                      |
| Socket registry                    | Implemented                      |
| Duplicate suppression              | Implemented with bounded history |
| Broker reconnection                | Implemented                      |
| Broker health reporting            | Implemented                      |
| Broker-independent local operation | Existing design principle        |
| Safe Rust                          | Enforced at crate level          |

The correct approach is to strengthen this existing event bus rather than introduce a separate Events V2 crate.

### 6\. Verified weaknesses and production requirements

Inspection of the implementation reveals several important limitations.

| Existing behaviour                                                                              | Required production behaviour                                |
| ----------------------------------------------------------------------------------------------- | ------------------------------------------------------------ |
| Fixed catalogue of 36 event types                                                               | Extensible, versioned event schema registry                  |
| Four fixed priority categories                                                                  | Configurable priority and delivery policies                  |
| Subscription dispatch reads at most 500 records                                                 | Complete indexed subscription matching                       |
| Event queries initially read at most 1,000 records                                              | Cursor-based historical queries                              |
| Webhook dispatch occurs synchronously during publication                                        | Durable asynchronous delivery                                |
| Event persistence and delivery are separate operations                                          | Transactional publication intents and recoverable delivery   |
| Broker publication uses detached asynchronous tasks                                             | Supervised, durable dispatch                                 |
| Broker consumer uses no_ack: true                                                               | Explicit acknowledgement for durable consumers               |
| Exclusive, auto-delete broker queues                                                            | Separate durable and ephemeral subscription modes            |
| Broker queue names use process IDs                                                              | Deployment-wide unique consumer identities                   |
| Subscription filter expressions are stored but not evaluated by the inspected dispatch function | Validated and deterministic filtering                        |
| Subscription secrets stored in subscription records                                             | Protected secret references                                  |
| Callback URL validation checks whether it is empty                                              | Authorised destination validation through Webhooks           |
| Caller-supplied event source and timestamps                                                     | Authoritative producer and time evidence                     |
| Existing payload Book IDs can survive broker envelope construction                              | Authoritative scope binding and mismatch rejection           |
| Real-time Book selection prioritises payload fields                                             | Trusted envelope scope                                       |
| Fixed real-time deduplication window of 1,000                                                   | Policy-driven deduplication and durable consumer checkpoints |
| Socket queues use UnboundedSender                                                               | Bounded queues and backpressure                              |
| Socket registry uses a mutex-protected vector                                                   | Indexed channel membership and scalable fan-out              |
| Process-global hub, relay and publisher                                                         | Explicitly managed event service instances                   |
| Malformed broker messages are skipped                                                           | Observable quarantine and rejection                          |
| Webhook responses below HTTP 400 count as delivered                                             | Explicit protocol-specific acknowledgement semantics         |
| Convenience publication defaults to three retries                                               | Configurable delivery policies                               |
| Hardcoded budget variance and fraud score thresholds                                            | Authoritative Budgeting and Risk domain decisions            |

### 7\. Critical distinction: publication versus delivery

The existing code correctly attempts to preserve events when the broker is unavailable. However, storing an event is not equivalent to guaranteeing its eventual delivery.

For example, `publish_one()` stores the event, initiates broker distribution and subsequently dispatches webhooks.

If recording a delivery attempt fails after the event has already been stored, the operation can return an error despite the event existing.

The production architecture must distinguish:

* Event accepted.

* Event durably committed.

* Delivery scheduled.

* Broker accepted.

* Consumer received.

* Consumer processed.

* Consumer acknowledged.

* Delivery failed.

* Delivery outcome indeterminate.

These must never be represented by one ambiguous `published` or `delivered` status.

### 8\. Critical distinction: durable exchange versus durable messages

The existing AMQP exchange is declared durable, but the real-time queues are exclusive and automatically deleted.

A durable exchange alone does not preserve messages for a queue that does not exist.

The existing implementation is therefore useful for live cross-pod broadcasting, but it does not establish guaranteed offline consumer delivery.

Vimbai requires both durable event distribution and low-latency ephemeral broadcasting, with explicit guarantees for each.

### PART II — ARCHITECTURAL RESPONSIBILITIES

### 9\. What Vimbai Events should become

Vimbai Events shall become the universal event communication infrastructure through which Vimbai's components communicate changes, distribute information and coordinate asynchronous operations.

It shall support:

* Persistent event publication and distribution.

* Durable and ephemeral subscriptions.

* Real-time financial information updates.

* Event-driven workflows and automation.

* Continuous streaming.

* Historical event replay.

* Distributed and federated event exchange.

* Offline event processing.

* Independent event verification.

* Event-driven integrations.

* Resource-adaptive delivery.

* Reliable failure recovery.

* Tenant and Book isolation.

* Extensible event schemas.

* Consumer acknowledgements and checkpoints.

Adding a new domain, Book type, service, event type or supported transport must not require rewriting the event engine.

### 10\. Cross-crate ownership and non-duplication

| Component       | Authoritative responsibility                             |
| --------------- | -------------------------------------------------------- |
| Events          | Event publication, routing, subscriptions and delivery   |
| Ledger Core     | Authoritative committed financial records                |
| Ledger Services | Ledger operation interfaces                              |
| Accounting      | Accounting recognition and financial treatment           |
| Database        | Persistence, transactions and storage isolation          |
| Runtime         | Workers, scheduling, supervision and resource management |
| Workflow        | Business process progression                             |
| Automation      | Automated rules and triggers                             |
| Intelligence    | Reasoning and recommendations                            |
| Analytics       | Statistical and analytical processing                    |
| Security        | Security decisions and cryptographic protection          |
| Access Control  | RBAC and ABAC                                            |
| Identity        | Authenticated identity and producer evidence             |
| Tenancy         | Tenant and organisation boundaries                       |
| Books           | Book lifecycle, capabilities and ownership               |
| Offline Sync    | Record replication and synchronisation                   |
| Webhooks        | HTTP callback transport and signing                      |
| Notifications   | User notifications, preferences and inboxes              |
| Integrations    | External application integration                         |
| Audit           | Independent assurance                                    |
| Compliance      | Regulatory obligations                                   |
| Data            | Data management and governance                           |
| Common          | Shared foundational types                                |
| Application     | Cross-domain operation coordination                      |

These are architectural ownership boundaries. Complete reconciliation against every neighbouring crate's latest design document remains necessary.

### 11\. Events versus Ledger Core

This distinction is fundamental.

| Ledger Core                    | Events                                 |
| ------------------------------ | -------------------------------------- |
| Financial source of truth      | Communication of authoritative changes |
| Journal entries                | Journal-related event envelopes        |
| Financial commitment           | Publication of commitment evidence     |
| Ledger sequence                | Event stream sequence                  |
| Financial reversals            | Distribution of reversal events        |
| Monetary invariants            | Event envelope invariants              |
| Financial transaction recovery | Event delivery recovery                |
| Ledger verification            | Event provenance verification          |

Events must never become a second ledger.

A message stating that a journal was posted is not itself proof that the journal was committed. The event must reference authoritative commitment evidence.

### 12\. End-to-end architecture

Ledger Core

Business domains

Platform services

Authoritative operation and publication intent

Database transaction boundary

### Vimbai Events

Validation · Registry · Persistence · Routing · Delivery · Replay

Durable streamsRecoverable delivery

Real-time streamsImmediate updates

Broker transportsDistributed distribution

Webhook bindingsExternal delivery

Workflow

Automation

Accounting views

Intelligence

External systems

User interfaces

### PART III — ROOT DIRECTORY

### 13\. Proposed expanded crate

```text
rust/crates/platform/events/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── EVENTS-DESIGN.md
├── CHANGELOG.md
│
├── contracts/
├── schemas/
├── registry/
├── policies/
├── profiles/
├── protocols/
├── fixtures/
├── locales/
├── docs/
│
├── src/
├── tests/
├── benches/
└── examples/
```

All subsequent structures are proposed expansions of the verified existing crate, not claims that these files already exist.

### PART IV — FOUNDATION

### 14\. Canonical event foundations

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── event_identity.rs
│   ├── stream_identity.rs
│   ├── producer_identity.rs
│   ├── consumer_identity.rs
│   ├── subscription_identity.rs
│   ├── delivery_identity.rs
│   ├── partition_identity.rs
│   ├── correlation.rs
│   ├── causation.rs
│   ├── provenance.rs
│   ├── version.rs
│   ├── scope.rs
│   ├── time.rs
│   └── invariants.rs
│
├── model/
│   ├── mod.rs
│   ├── event.rs
│   ├── envelope.rs
│   ├── payload.rs
│   ├── metadata.rs
│   ├── event_type.rs
│   ├── event_status.rs
│   ├── subscription.rs
│   ├── stream.rs
│   ├── partition.rs
│   ├── offset.rs
│   ├── checkpoint.rs
│   ├── delivery.rs
│   ├── acknowledgement.rs
│   └── receipt.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── event_repository.rs
    ├── publication_provider.rs
    ├── transport_provider.rs
    ├── subscription_provider.rs
    ├── consumer_provider.rs
    ├── schema_provider.rs
    ├── authorisation_provider.rs
    ├── clock_provider.rs
    ├── runtime_provider.rs
    ├── checkpoint_provider.rs
    └── operation_outcome.rs
```

Shared identifiers and time primitives must be reused from Common where applicable.

Events should define only event-specific semantics.

### PART V — EVENT ENVELOPES

### 15\. Universal event representation

```text
src/envelopes/
├── mod.rs
├── event_envelope.rs
├── envelope_builder.rs
├── envelope_validation.rs
├── envelope_version.rs
│
├── identity/
│   ├── mod.rs
│   ├── event_id.rs
│   ├── producer_reference.rs
│   ├── subject_reference.rs
│   └── operation_reference.rs
│
├── scope/
│   ├── mod.rs
│   ├── tenant_scope.rs
│   ├── organisation_scope.rs
│   ├── book_scope.rs
│   ├── platform_scope.rs
│   └── scope_validation.rs
│
├── metadata/
│   ├── mod.rs
│   ├── correlation_metadata.rs
│   ├── causation_metadata.rs
│   ├── temporal_metadata.rs
│   ├── classification_metadata.rs
│   ├── tracing_metadata.rs
│   └── extension_metadata.rs
│
└── integrity/
    ├── mod.rs
    ├── canonical_representation.rs
    ├── content_digest_binding.rs
    ├── signature_binding.rs
    ├── commitment_reference.rs
    └── integrity_verification.rs
```

### 16\. Proposed canonical envelope

```json
{
  "specversion": "1.0",
  "id": "event-identifier",
  "type": "accounting.journal_entry.posted",
  "source": "urn:vimbai:accounting",
  "subject": "journal-entry-identifier",
  "time": "2026-12-07T15:42:00Z",
  "datacontenttype": "application/json",
  "dataschema": "urn:vimbai:schema:journal-posted:1",
  "tenantid": "tenant-identifier",
  "organisationid": "organisation-identifier",
  "bookid": "book-identifier",
  "correlationid": "correlation-identifier",
  "causationid": "causation-identifier",
  "streamid": "stream-identifier",
  "streamsequence": "18429",
  "classification": "restricted",
  "data": {
    "journal_id": "journal-entry-identifier",
    "commitment_reference": "ledger-commitment-reference"
  }
}
```

This is a proposed CloudEvents-compatible representation.

The final wire contract must be reconciled with existing Vimbai serialization conventions.

### 17\. Envelope invariants

An event must have an unambiguous identity, registered schema, authorised producer, authoritative scope and validated payload.

Tenant and Book scope must never be inferred from arbitrary payload content when authoritative scope is available.

Conflicting scope information must cause rejection or quarantine.

An event's original identity and material contents must remain stable throughout delivery and replay.

### PART VI — EVENT REGISTRY

### 18\. Replace the fixed 36-event catalogue

```text
src/registry/
├── mod.rs
├── event_registry.rs
├── event_descriptor.rs
├── registry_version.rs
├── namespace.rs
│
├── registration/
│   ├── mod.rs
│   ├── event_registration.rs
│   ├── namespace_registration.rs
│   ├── producer_registration.rs
│   ├── schema_registration.rs
│   └── registration_validation.rs
│
├── discovery/
│   ├── mod.rs
│   ├── event_discovery.rs
│   ├── namespace_discovery.rs
│   ├── capability_discovery.rs
│   └── authorised_catalogue.rs
│
└── lifecycle/
    ├── mod.rs
    ├── activation.rs
    ├── deprecation.rs
    ├── retirement.rs
    ├── compatibility.rs
    └── registry_history.rs
```

The existing 36 event types shall become initial compatibility registrations rather than the permanent maximum supported catalogue.

New domains should supply their own event descriptors and schemas through validated registration contracts.

### 19\. Proposed event namespaces

| Namespace    | Authoritative producer                     |
| ------------ | ------------------------------------------ |
| ledger.*     | Ledger Core or authorised ledger publisher |
| accounting.* | Accounting                                 |
| assets.*     | Assets                                     |
| inventory.*  | Inventory                                  |
| payroll.*    | Payroll                                    |
| budgeting.*  | Budgeting                                  |
| banking.*    | Banking                                    |
| payments.*   | Payments                                   |
| taxation.*   | Taxation                                   |
| workflow.*   | Workflow                                   |
| automation.* | Automation                                 |
| security.*   | Security                                   |
| identity.*   | Identity                                   |
| audit.*      | Audit                                      |
| book.*       | Books                                      |
| tenancy.*    | Tenancy                                    |
| events.*     | Events                                     |
| runtime.*    | Runtime                                    |
| custom.*     | Authorised custom producers                |

The registry shall support additional namespaces without modifying a central Rust enumeration for every new event.

### PART VII — SCHEMA MANAGEMENT

### 20\. Versioned event contracts

```text
src/schemas/
├── mod.rs
├── event_schema.rs
├── schema_registry.rs
├── schema_identity.rs
├── schema_version.rs
│
├── validation/
│   ├── mod.rs
│   ├── envelope_validation.rs
│   ├── payload_validation.rs
│   ├── field_validation.rs
│   ├── extension_validation.rs
│   └── validation_report.rs
│
├── evolution/
│   ├── mod.rs
│   ├── backward_compatibility.rs
│   ├── forward_compatibility.rs
│   ├── full_compatibility.rs
│   ├── breaking_change.rs
│   └── schema_migration.rs
│
└── resolution/
    ├── mod.rs
    ├── schema_lookup.rs
    ├── schema_cache_binding.rs
    ├── unknown_schema.rs
    └── schema_resolution.rs
```

Historical events must remain readable after schema evolution.

An incompatible schema must not silently reinterpret historical financial information.

Schema transformations should produce explicitly identified derived representations while preserving the original event where retention policy permits.

### PART VIII — EVENT CLASSIFICATION

### 21\. Different classes of events

```text
src/classification/
├── mod.rs
├── event_class.rs
├── durability_class.rs
├── delivery_class.rs
├── visibility_class.rs
├── priority_class.rs
├── retention_class.rs
├── sensitivity_binding.rs
└── classification_policy.rs
```

| Event class                | Example                        |
| -------------------------- | ------------------------------ |
| Domain event               | Asset acquired                 |
| Financial commitment event | Journal committed              |
| Integration event          | Bank statement imported        |
| Workflow event             | Approval requested             |
| Security event             | Access revoked                 |
| Operational event          | Service degraded               |
| Ephemeral event            | User presence changed          |
| Notification event         | Review requested               |
| Derived event              | Reporting projection refreshed |
| Test event                 | Simulated journal publication  |

Test events must remain distinguishable from authoritative production events.

Events is not a generic command execution engine. Commands, requests and replies may be transported through Events, but their execution belongs to the appropriate authoritative component.

### PART IX — PUBLICATION

### 22\. Expansion of existing `events.rs`

```text
src/publication/
├── mod.rs
├── publication_request.rs
├── publication_context.rs
├── publication_identity.rs
├── publication_result.rs
│
├── validation/
│   ├── mod.rs
│   ├── producer_validation.rs
│   ├── schema_validation.rs
│   ├── scope_validation.rs
│   ├── authority_validation.rs
│   └── duplicate_validation.rs
│
├── acceptance/
│   ├── mod.rs
│   ├── event_acceptance.rs
│   ├── publication_guard.rs
│   ├── publication_receipt.rs
│   └── publication_rejection.rs
│
├── modes/
│   ├── mod.rs
│   ├── single_publication.rs
│   ├── batch_publication.rs
│   ├── transactional_publication.rs
│   ├── streaming_publication.rs
│   └── ephemeral_publication.rs
│
└── lifecycle/
    ├── mod.rs
    ├── pending_publication.rs
    ├── committed_publication.rs
    ├── deferred_publication.rs
    ├── rejected_publication.rs
    └── uncertain_publication.rs
```

### 23\. Publication guarantees

A successful durable publication receipt must mean the event or its authoritative publication intent has been committed.

It must not imply that every subscriber has received or processed the event.

A failed delivery must not invalidate an already committed financial operation.

A repeated publication request with the same stable identity and equivalent content must return the existing outcome rather than generate duplicate logical events.

Conflicting content under the same identity must be rejected.

### PART X — TRANSACTIONAL OUTBOX

### 24\. Durable publication coordination

```text
src/outbox/
├── mod.rs
├── outbox_entry.rs
├── outbox_identity.rs
├── publication_intent.rs
├── transaction_binding.rs
│
├── dispatch/
│   ├── mod.rs
│   ├── pending_dispatch.rs
│   ├── dispatch_claim.rs
│   ├── dispatch_fencing.rs
│   ├── dispatch_attempt.rs
│   └── dispatch_receipt.rs
│
├── reconciliation/
│   ├── mod.rs
│   ├── missing_publication.rs
│   ├── uncertain_dispatch.rs
│   ├── duplicate_dispatch.rs
│   └── outbox_reconciliation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── outbox_completion.rs
    ├── outbox_retention.rs
    └── outbox_recovery.rs
```

Authoritative database transaction

Financial or domain operation

Event publication intent

Commit together where the storage transaction boundary permits.

Durable outbox

Supervised dispatcher

Event transport and consumers

Events defines the publication-intent contract. The database owns its atomic persistence implementation.

Where Ledger Core uses a different persistence boundary, Events must consume an authoritative committed-record feed or equivalent recoverable mechanism.

It must not pretend that independent databases share an atomic transaction.

### PART XI — EVENT STORAGE

### 25\. Persistent event records

```text
src/storage/
├── mod.rs
├── event_record.rs
├── event_repository.rs
├── storage_contract.rs
│
├── append/
│   ├── mod.rs
│   ├── append_request.rs
│   ├── append_validation.rs
│   ├── append_receipt.rs
│   └── append_conflict.rs
│
├── indexing/
│   ├── mod.rs
│   ├── event_identity_index.rs
│   ├── stream_index.rs
│   ├── event_type_index.rs
│   ├── correlation_index.rs
│   ├── producer_index.rs
│   └── temporal_index.rs
│
└── retrieval/
    ├── mod.rs
    ├── event_lookup.rs
    ├── stream_lookup.rs
    ├── historical_query.rs
    ├── range_query.rs
    └── cursor_binding.rs
```

Events owns event-specific storage semantics.

SQLite, PostgreSQL and other storage implementations remain in the Database infrastructure.

The Events crate must not implement another general-purpose database.

### PART XII — EVENT STREAMS

### 26\. Continuous streaming infrastructure

```text
src/streams/
├── mod.rs
├── stream_definition.rs
├── stream_registry.rs
├── stream_context.rs
├── stream_position.rs
│
├── types/
│   ├── mod.rs
│   ├── domain_stream.rs
│   ├── book_stream.rs
│   ├── organisation_stream.rs
│   ├── platform_stream.rs
│   ├── integration_stream.rs
│   └── ephemeral_stream.rs
│
├── reading/
│   ├── mod.rs
│   ├── stream_reader.rs
│   ├── continuous_reader.rs
│   ├── historical_reader.rs
│   ├── filtered_reader.rs
│   └── stream_cursor.rs
│
├── writing/
│   ├── mod.rs
│   ├── stream_append.rs
│   ├── stream_batch.rs
│   ├── sequence_assignment.rs
│   └── stream_receipt.rs
│
└── lifecycle/
    ├── mod.rs
    ├── stream_creation.rs
    ├── stream_activation.rs
    ├── stream_sealing.rs
    ├── stream_archival.rs
    └── stream_recovery.rs
```

Streams must support continuous consumption without loading an entire event history into memory.

### PART XIII — TOPICS AND CHANNELS

### 27\. Dynamic event addressing

```text
src/topics/
├── mod.rs
├── topic.rs
├── topic_registry.rs
├── topic_namespace.rs
├── topic_pattern.rs
├── topic_resolution.rs
├── topic_authorisation.rs
└── topic_lifecycle.rs

src/channels/
├── mod.rs
├── channel.rs
├── channel_identity.rs
├── channel_registry.rs
├── book_channel.rs
├── organisation_channel.rs
├── personal_channel.rs
├── service_channel.rs
├── private_channel.rs
├── channel_membership.rs
├── channel_authorisation.rs
└── channel_lifecycle.rs
```

A topic identifies a logical event distribution category.

A channel identifies an authorised communication destination.

Channel names must be scoped and validated rather than trusted merely because they match a string supplied by a caller.

### PART XIV — PARTITIONING AND ORDERING

### 28\. Scalable stream partitioning

```text
src/partitioning/
├── mod.rs
├── partition.rs
├── partition_key.rs
├── partition_policy.rs
├── partition_assignment.rs
├── partition_registry.rs
├── partition_rebalancing_binding.rs
├── partition_authority.rs
└── partition_verification.rs

src/ordering/
├── mod.rs
├── ordering_contract.rs
├── stream_sequence.rs
├── partition_sequence.rs
├── producer_sequence.rs
├── causal_order.rs
├── out_of_order_event.rs
├── sequence_gap.rs
├── watermark.rs
├── ordering_reconciliation.rs
└── ordering_verification.rs
```

Vimbai must not require one global sequence shared by every event in every organisation.

| Ordering model                | Intended use                     |
| ----------------------------- | -------------------------------- |
| Per-stream ordering           | Related domain operations        |
| Per-partition ordering        | Scalable distributed consumption |
| Causal ordering               | Dependent operations             |
| Unordered delivery            | Independent events               |
| Authoritative ledger ordering | Supplied by Ledger Core          |

Wall-clock timestamps alone must not determine financial or causal ordering.

### PART XV — SUBSCRIPTIONS

### 29\. Expansion of existing subscription functionality

```text
src/subscriptions/
├── mod.rs
├── subscription.rs
├── subscription_registry.rs
├── subscription_definition.rs
├── subscription_version.rs
│
├── types/
│   ├── mod.rs
│   ├── durable_subscription.rs
│   ├── ephemeral_subscription.rs
│   ├── webhook_subscription.rs
│   ├── stream_subscription.rs
│   ├── local_subscription.rs
│   ├── federated_subscription.rs
│   └── consumer_group_subscription.rs
│
├── configuration/
│   ├── mod.rs
│   ├── topic_selection.rs
│   ├── event_type_selection.rs
│   ├── filter_configuration.rs
│   ├── delivery_configuration.rs
│   ├── acknowledgement_configuration.rs
│   └── retention_configuration.rs
│
└── lifecycle/
    ├── mod.rs
    ├── create.rs
    ├── validate.rs
    ├── activate.rs
    ├── pause.rs
    ├── resume.rs
    ├── update.rs
    ├── revoke.rs
    ├── retire.rs
    └── archive.rs
```

Subscription creation must not automatically grant permission to access the subscribed information.

### PART XVI — FILTERING

### 30\. Deterministic event selection

```text
src/filtering/
├── mod.rs
├── event_filter.rs
├── filter_definition.rs
├── filter_context.rs
│
├── expressions/
│   ├── mod.rs
│   ├── expression.rs
│   ├── expression_parser.rs
│   ├── expression_validation.rs
│   ├── expression_evaluation.rs
│   └── expression_budget.rs
│
├── matching/
│   ├── mod.rs
│   ├── event_type_match.rs
│   ├── namespace_match.rs
│   ├── topic_match.rs
│   ├── metadata_match.rs
│   ├── payload_match.rs
│   └── scope_match.rs
│
└── verification/
    ├── mod.rs
    ├── filter_explanation.rs
    ├── filter_compatibility.rs
    └── filter_verification.rs
```

The existing `filter_expression` field should become functional through a safe, bounded expression contract.

Filters must not permit arbitrary executable code, uncontrolled resource consumption or unauthorised access to sensitive fields.

### PART XVII — ROUTING

### 31\. Event distribution decisions

```text
src/routing/
├── mod.rs
├── routing_context.rs
├── routing_policy.rs
├── routing_plan.rs
│
├── strategies/
│   ├── mod.rs
│   ├── direct_routing.rs
│   ├── topic_routing.rs
│   ├── content_routing.rs
│   ├── fanout_routing.rs
│   ├── partition_routing.rs
│   └── federated_routing.rs
│
├── resolution/
│   ├── mod.rs
│   ├── subscription_resolution.rs
│   ├── destination_resolution.rs
│   ├── authorisation_resolution.rs
│   └── transport_resolution.rs
│
└── execution/
    ├── mod.rs
    ├── route_application.rs
    ├── routing_receipt.rs
    ├── unroutable_event.rs
    └── routing_reconciliation.rs
```

An event with no current subscribers may still be a valid persistent event.

Whether an unroutable event is accepted, deferred or rejected must depend on its publication and delivery contract.

### PART XVIII — DELIVERY

### 32\. Reliable event delivery

```text
src/delivery/
├── mod.rs
├── delivery_request.rs
├── delivery_identity.rs
├── delivery_context.rs
├── delivery_policy.rs
│
├── scheduling/
│   ├── mod.rs
│   ├── delivery_intent.rs
│   ├── delivery_queue_binding.rs
│   ├── delivery_priority.rs
│   └── runtime_binding.rs
│
├── attempts/
│   ├── mod.rs
│   ├── delivery_attempt.rs
│   ├── attempt_identity.rs
│   ├── attempt_result.rs
│   ├── attempt_history.rs
│   └── attempt_receipt.rs
│
├── modes/
│   ├── mod.rs
│   ├── best_effort.rs
│   ├── at_most_once.rs
│   ├── at_least_once.rs
│   └── effectively_once_binding.rs
│
└── outcomes/
    ├── mod.rs
    ├── pending.rs
    ├── dispatched.rs
    ├── transport_accepted.rs
    ├── received.rs
    ├── processed.rs
    ├── acknowledged.rs
    ├── failed.rs
    └── indeterminate.rs
```

### 33\. Delivery guarantee definitions

| Guarantee        | Meaning                                                                        |
| ---------------- | ------------------------------------------------------------------------------ |
| Best effort      | Delivery may be lost                                                           |
| At most once     | No intentional redelivery; loss remains possible                               |
| At least once    | Recoverable redelivery under applicable retention and availability assumptions |
| Effectively once | Duplicate transport deliveries do not duplicate the consumer's logical effects |

Exactly-once business effects require cooperation from the authoritative consumer and its persistence boundary.

Events cannot guarantee exactly-once execution of an arbitrary external operation.

### PART XIX — ACKNOWLEDGEMENTS

### 34\. Explicit consumer confirmation

```text
src/acknowledgements/
├── mod.rs
├── acknowledgement.rs
├── acknowledgement_identity.rs
├── acknowledgement_context.rs
├── acknowledgement_policy.rs
├── positive_acknowledgement.rs
├── negative_acknowledgement.rs
├── deferred_acknowledgement.rs
├── cumulative_acknowledgement.rs
├── acknowledgement_timeout.rs
├── acknowledgement_validation.rs
├── acknowledgement_reconciliation.rs
└── acknowledgement_receipt.rs
```

A successful socket enqueue does not prove that a client received the message.

A successful HTTP response does not necessarily prove that the receiving system completed its business operation.

Each acknowledgement must state what was actually confirmed.

### PART XX — CONSUMERS

### 35\. Event consumption contracts

```text
src/consumers/
├── mod.rs
├── consumer.rs
├── consumer_registry.rs
├── consumer_context.rs
├── consumer_identity.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── register.rs
│   ├── activate.rs
│   ├── pause.rs
│   ├── resume.rs
│   ├── disconnect.rs
│   └── retire.rs
│
├── processing/
│   ├── mod.rs
│   ├── event_receive.rs
│   ├── processing_request.rs
│   ├── processing_result.rs
│   ├── consumer_handler_binding.rs
│   └── processing_receipt.rs
│
└── coordination/
    ├── mod.rs
    ├── consumer_group.rs
    ├── group_membership.rs
    ├── partition_assignment_binding.rs
    ├── rebalance_binding.rs
    └── consumer_fencing.rs
```

Events transports and tracks consumer processing.

It does not implement accounting, payroll, workflow or other consumer-specific business logic.

### PART XXI — INBOX AND IDEMPOTENCY

### 36\. Duplicate-safe processing

```text
src/inbox/
├── mod.rs
├── inbox_entry.rs
├── inbox_identity.rs
├── inbox_repository.rs
├── receipt_registration.rs
├── processing_claim.rs
├── processing_completion.rs
├── transaction_binding.rs
├── inbox_reconciliation.rs
└── inbox_recovery.rs

src/idempotency/
├── mod.rs
├── idempotency_key.rs
├── publication_idempotency.rs
├── delivery_idempotency.rs
├── consumer_idempotency.rs
├── content_identity.rs
├── duplicate_event.rs
├── conflicting_duplicate.rs
├── deduplication_policy.rs
├── deduplication_window.rs
├── durable_deduplication.rs
└── idempotency_verification.rs
```

The existing 1,000-event real-time deduplication window can remain as a configurable optimisation for ephemeral delivery.

It must not be the sole correctness mechanism for financial or durable consumer processing.

### PART XXII — OFFSETS AND CHECKPOINTS

### 37\. Recoverable stream positions

```text
src/checkpoints/
├── mod.rs
├── consumer_checkpoint.rs
├── checkpoint_identity.rs
├── checkpoint_repository.rs
├── checkpoint_version.rs
├── stream_offset.rs
├── partition_offset.rs
├── checkpoint_commit.rs
├── checkpoint_validation.rs
├── checkpoint_conflict.rs
├── checkpoint_recovery.rs
└── checkpoint_verification.rs
```

Consumers must be able to resume from their last authoritative checkpoint following:

* Application restart.

* Device power loss.

* Network disconnection.

* Broker outage.

* Worker migration.

* Deployment upgrade.

* Temporary consumer suspension.

Checkpoint advancement must not occur before the required processing guarantee has been satisfied.

### PART XXIII — REPLAY

### 38\. Historical event replay

```text
src/replay/
├── mod.rs
├── replay_request.rs
├── replay_context.rs
├── replay_identity.rs
├── replay_policy.rs
│
├── selection/
│   ├── mod.rs
│   ├── stream_selection.rs
│   ├── offset_selection.rs
│   ├── temporal_selection.rs
│   ├── event_type_selection.rs
│   └── correlation_selection.rs
│
├── execution/
│   ├── mod.rs
│   ├── replay_plan.rs
│   ├── replay_reader.rs
│   ├── replay_dispatch.rs
│   ├── replay_checkpoint.rs
│   └── replay_progress.rs
│
└── protection/
    ├── mod.rs
    ├── replay_authorisation.rs
    ├── side_effect_guard.rs
    ├── historical_schema_binding.rs
    ├── retention_gap.rs
    └── replay_verification.rs
```

Replay must distinguish rebuilding a read-only projection from re-executing a business operation.

Replaying a historical payroll event must not automatically pay employees again.

Replaying a journal commitment event must not post another journal.

### PART XXIV — BROKER INFRASTRUCTURE

### 39\. Expansion of existing `broker.rs`

```text
src/broker/
├── mod.rs
├── broker_descriptor.rs
├── broker_registry.rs
├── broker_capabilities.rs
├── broker_configuration.rs
│
├── connections/
│   ├── mod.rs
│   ├── connection_binding.rs
│   ├── connection_pool_binding.rs
│   ├── connection_lifecycle.rs
│   ├── reconnection_policy.rs
│   └── connection_health.rs
│
├── publication/
│   ├── mod.rs
│   ├── broker_publication.rs
│   ├── publisher_confirmation.rs
│   ├── unroutable_publication.rs
│   └── publication_reconciliation.rs
│
├── consumption/
│   ├── mod.rs
│   ├── broker_consumer.rs
│   ├── acknowledgement_binding.rs
│   ├── prefetch_binding.rs
│   ├── consumer_recovery.rs
│   └── consumption_health.rs
│
└── topology/
    ├── mod.rs
    ├── exchange_definition.rs
    ├── queue_definition.rs
    ├── binding_definition.rs
    ├── topology_validation.rs
    └── topology_reconciliation.rs
```

### 40\. Transport abstraction

```text
src/transports/
├── mod.rs
├── transport.rs
├── transport_contract.rs
├── transport_registry.rs
├── transport_capabilities.rs
│
├── local/
│   ├── mod.rs
│   ├── local_dispatch.rs
│   ├── local_consumer.rs
│   └── local_transport.rs
│
├── amqp/
│   ├── mod.rs
│   ├── configuration.rs
│   ├── connection.rs
│   ├── exchange.rs
│   ├── queue.rs
│   ├── publisher.rs
│   ├── consumer.rs
│   ├── confirmations.rs
│   └── adapter.rs
│
├── streaming/
│   ├── mod.rs
│   ├── stream_transport_contract.rs
│   ├── partition_binding.rs
│   └── checkpoint_binding.rs
│
└── external/
    ├── mod.rs
    ├── external_transport_contract.rs
    ├── transport_registration.rs
    └── compatibility_validation.rs
```

The existing Lapin-based AMQP implementation should become the first concrete broker adapter.

Potential future adapters include Kafka-compatible transports, NATS JetStream and MQTT where appropriate.

These are proposed extension opportunities, not existing Vimbai integrations.

RabbitMQ must not become mandatory for running Vimbai on an offline device.

### PART XXV — REAL-TIME EVENTS

### 41\. Expansion of existing `realtime.rs`

```text
src/realtime/
├── mod.rs
├── realtime_event.rs
├── realtime_context.rs
├── realtime_message.rs
│
├── ingestion/
│   ├── mod.rs
│   ├── realtime_ingestion.rs
│   ├── envelope_normalisation.rs
│   ├── scope_verification.rs
│   └── duplicate_suppression.rs
│
├── distribution/
│   ├── mod.rs
│   ├── channel_distribution.rs
│   ├── authorised_fanout.rs
│   ├── selective_distribution.rs
│   ├── message_coalescing.rs
│   └── distribution_receipt.rs
│
├── continuity/
│   ├── mod.rs
│   ├── reconnect_cursor.rs
│   ├── missed_event_detection.rs
│   ├── catchup_request.rs
│   ├── snapshot_required.rs
│   └── realtime_recovery.rs
│
└── statistics/
    ├── mod.rs
    ├── connection_statistics.rs
    ├── enqueue_statistics.rs
    ├── acknowledgement_statistics.rs
    └── channel_statistics.rs
```

Real-time streams shall support immediate updates across Vimbai's applications.

Where a real-time event is missed, clients should be able to resume using a durable cursor or obtain a fresh authoritative snapshot.

### PART XXVI — SOCKET INFRASTRUCTURE

### 42\. Expansion of existing `sockets.rs`

```text
src/sockets/
├── mod.rs
├── socket_hub.rs
├── socket_identity.rs
├── socket_registry.rs
├── socket_context.rs
│
├── connections/
│   ├── mod.rs
│   ├── connection_registration.rs
│   ├── connection_authorisation.rs
│   ├── connection_lifecycle.rs
│   ├── connection_expiry.rs
│   └── connection_cleanup.rs
│
├── membership/
│   ├── mod.rs
│   ├── channel_membership.rs
│   ├── membership_index.rs
│   ├── membership_validation.rs
│   └── membership_revocation.rs
│
├── queues/
│   ├── mod.rs
│   ├── bounded_queue.rs
│   ├── queue_budget.rs
│   ├── slow_consumer.rs
│   ├── queue_overflow.rs
│   └── queue_backpressure.rs
│
└── delivery/
    ├── mod.rs
    ├── socket_enqueue.rs
    ├── socket_write_binding.rs
    ├── client_acknowledgement.rs
    ├── disconnected_client.rs
    └── socket_delivery_receipt.rs
```

The existing process-local hub concept should be preserved.

However, hubs should be explicitly managed by the running application or Runtime rather than relying exclusively on process-global singleton state.

### 43\. Client communication protocols

```text
src/protocols/
├── mod.rs
├── protocol_contract.rs
│
├── websocket/
│   ├── mod.rs
│   ├── message_contract.rs
│   ├── subscription_message.rs
│   ├── acknowledgement_message.rs
│   ├── reconnect_message.rs
│   └── protocol_validation.rs
│
├── server_sent_events/
│   ├── mod.rs
│   ├── event_representation.rs
│   ├── event_id_binding.rs
│   └── resume_contract.rs
│
└── polling/
    ├── mod.rs
    ├── polling_request.rs
    ├── cursor_response.rs
    └── long_poll_binding.rs
```

Events owns event communication semantics.

API servers and network infrastructure own HTTP connections, WebSocket upgrades and actual network lifecycle management.

### PART XXVII — WEBHOOK INTEGRATION

### 44\. Reuse existing Webhooks

```text
src/webhook_binding/
├── mod.rs
├── webhook_subscription_binding.rs
├── webhook_delivery_request.rs
├── webhook_destination_reference.rs
├── webhook_payload_mapping.rs
├── webhook_signature_binding.rs
├── webhook_secret_reference.rs
├── webhook_response_mapping.rs
├── webhook_acknowledgement.rs
├── webhook_retry_binding.rs
└── webhook_delivery_receipt.rs
```

The existing dependency is:

```toml
vimbai_webhooks = { path = "../webhooks" }
```

Events must continue reusing the Webhooks implementation rather than creating another HTTP callback client or HMAC implementation.

Webhook destination security, request signing, credential protection and transport behaviour should be enforced through the appropriate Webhooks and Security contracts.

### PART XXVIII — RETRIES

### 45\. Durable delivery retry policies

```text
src/retries/
├── mod.rs
├── retry_policy.rs
├── retry_context.rs
├── retry_attempt.rs
├── retry_eligibility.rs
├── failure_classification.rs
├── backoff_binding.rs
├── jitter_binding.rs
├── retry_budget.rs
├── retry_schedule_binding.rs
├── retry_exhaustion.rs
├── manual_redelivery.rs
└── retry_receipt.rs
```

| Failure                       | Required behaviour                        |
| ----------------------------- | ----------------------------------------- |
| Temporary transport outage    | Retry according to policy                 |
| Consumer unavailable          | Retain pending durable delivery           |
| Invalid schema                | Quarantine or reject                      |
| Revoked subscription          | Prevent further unauthorised delivery     |
| Authentication failure        | Escalate credential issue                 |
| Duplicate delivery            | Reconcile existing outcome                |
| Unknown consumer outcome      | Reconcile before unsafe repetition        |
| Permanent destination failure | Dead-letter or retire according to policy |
| Resource exhaustion           | Apply backpressure                        |

Runtime owns actual timer and worker execution.

Events owns the meaning and eligibility of an event delivery retry.

### PART XXIX — DEAD-LETTER EVENTS

### 46\. Failed delivery management

```text
src/dead_letter/
├── mod.rs
├── dead_letter_entry.rs
├── dead_letter_registry.rs
├── dead_letter_reason.rs
├── dead_letter_policy.rs
├── exhausted_delivery.rs
├── invalid_destination.rs
├── permanent_failure.rs
├── remediation_request.rs
├── redelivery_authorisation.rs
├── redelivery_binding.rs
├── dead_letter_retention.rs
└── dead_letter_history.rs
```

A failed delivery should remain traceable without rewriting the original event.

Dead-letter records must distinguish the event from the subscription and individual failed delivery attempt.

### PART XXX — QUARANTINE

### 47\. Invalid or suspicious events

```text
src/quarantine/
├── mod.rs
├── quarantine_entry.rs
├── quarantine_reason.rs
├── malformed_event.rs
├── unknown_schema.rs
├── invalid_signature.rs
├── conflicting_scope.rs
├── conflicting_identity.rs
├── unauthorised_producer.rs
├── suspicious_payload.rs
├── quarantine_review.rs
├── quarantine_release.rs
└── quarantine_evidence.rs
```

The existing broker implementation silently skips malformed JSON.

Production infrastructure should instead provide controlled rejection or quarantine with observable evidence, subject to resource and privacy policies.

### PART XXXI — BACKPRESSURE

### 48\. Resource-aware event processing

```text
src/backpressure/
├── mod.rs
├── pressure_context.rs
├── pressure_signal.rs
├── queue_capacity.rs
├── consumer_lag.rs
├── producer_throttling_binding.rs
├── admission_control_binding.rs
├── overflow_policy.rs
├── adaptive_batching.rs
├── flow_control.rs
├── slow_consumer_policy.rs
└── pressure_recovery.rs
```

Vimbai must support bounded resource consumption without arbitrary hardcoded business limits.

A device with limited RAM and electricity must not be overwhelmed by an unbounded event queue.

A slow consumer must not unnecessarily block unrelated consumers or organisations.

### PART XXXII — PRIORITY AND FAIRNESS

### 49\. Configurable delivery policies

```text
src/priority/
├── mod.rs
├── priority_definition.rs
├── priority_registry.rs
├── priority_policy.rs
├── priority_resolution.rs
├── deadline_priority.rs
├── fairness_binding.rs
├── starvation_prevention.rs
├── priority_inversion.rs
└── priority_verification.rs
```

The existing `low`, `normal`, `high` and `critical` values can become default compatibility profiles.

Priority must not bypass security, financial correctness or tenant isolation.

A fraud event's severity must originate from the authoritative Risk or Security component, not a hardcoded fraud score threshold inside Events.

### PART XXXIII — BATCH PROCESSING

### 50\. Large-volume event operations

```text
src/batches/
├── mod.rs
├── event_batch.rs
├── batch_identity.rs
├── batch_manifest.rs
├── batch_validation.rs
├── batch_publication.rs
├── batch_delivery.rs
├── batch_acknowledgement.rs
├── partial_batch_outcome.rs
├── batch_checkpoint.rs
├── batch_recovery.rs
└── batch_receipt.rs
```

Batch processing must support partial outcomes where atomic processing is unavailable.

A partially completed batch must not be reported as completely successful.

### PART XXXIV — TEMPORAL SEMANTICS

### 51\. Event time correctness

```text
src/time/
├── mod.rs
├── occurrence_time.rs
├── recording_time.rs
├── commitment_time.rs
├── publication_time.rs
├── receipt_time.rs
├── processing_time.rs
├── acknowledgement_time.rs
├── clock_binding.rs
├── clock_uncertainty.rs
├── late_event.rs
└── temporal_verification.rs
```

| Timestamp            | Meaning                                     |
| -------------------- | ------------------------------------------- |
| Occurrence time      | When the underlying fact happened           |
| Recording time       | When the fact was recorded                  |
| Commitment time      | When the authoritative operation committed  |
| Publication time     | When the event was accepted                 |
| Receipt time         | When a consumer received it                 |
| Processing time      | When consumer processing occurred           |
| Acknowledgement time | When the required confirmation was recorded |

Offline devices may have inaccurate clocks.

Time uncertainty must not corrupt authoritative sequence or financial ordering.

### PART XXXV — FINANCIAL EVENT INTEGRATION

### 52\. Ledger and accounting bindings

```text
src/financial/
├── mod.rs
├── financial_event_context.rs
│
├── ledger/
│   ├── mod.rs
│   ├── ledger_commit_reference.rs
│   ├── committed_event_binding.rs
│   ├── ledger_sequence_binding.rs
│   ├── ledger_reversal_binding.rs
│   ├── ledger_receipt_verification.rs
│   └── ledger_feed_reconciliation.rs
│
├── accounting/
│   ├── mod.rs
│   ├── accounting_event_binding.rs
│   ├── journal_event_binding.rs
│   ├── balance_change_reference.rs
│   └── accounting_projection_binding.rs
│
└── monetary/
    ├── mod.rs
    ├── monetary_payload_binding.rs
    ├── currency_reference.rs
    ├── precision_validation_binding.rs
    └── monetary_schema_validation.rs
```

All financial amounts must use authoritative shared monetary contracts.

Events must preserve Vimbai's monetary precision without converting authoritative amounts into binary floating-point values.

It must not implement its own Money type.

### 53\. Continuous financial visibility

Transaction enteredAuthoritative business domain

Accounting and ledger commitmentFinancial correctness established

Durable event publishedCommitted financial change referenced

Authorised consumers updatedReporting, projections and other services

Real-time user updateCurrent statements and balances available

Vimbai should allow users to obtain statements and reports at any minute, hour, day or year without waiting for a financial period to close.

Events enables timely distribution of committed changes. Accounting and Reporting remain responsible for the correctness of financial statements.

Where a reporting projection is delayed, its freshness and last processed commitment must be visible.

### PART XXXVI — SECURITY

### 54\. Zero-trust event infrastructure

```text
src/security/
├── mod.rs
├── event_security_context.rs
├── authenticated_producer_binding.rs
├── authenticated_consumer_binding.rs
│
├── authorisation/
│   ├── mod.rs
│   ├── publication_authorisation.rs
│   ├── subscription_authorisation.rs
│   ├── consumption_authorisation.rs
│   ├── channel_authorisation.rs
│   ├── replay_authorisation.rs
│   ├── redelivery_authorisation.rs
│   └── federation_authorisation.rs
│
├── protection/
│   ├── mod.rs
│   ├── encryption_binding.rs
│   ├── signature_binding.rs
│   ├── integrity_binding.rs
│   ├── secret_reference_binding.rs
│   ├── credential_rotation_binding.rs
│   └── transport_security_binding.rs
│
└── controls/
    ├── mod.rs
    ├── rbac_binding.rs
    ├── abac_binding.rs
    ├── producer_impersonation_guard.rs
    ├── replay_attack_guard.rs
    ├── cross_scope_guard.rs
    ├── subscription_revocation_binding.rs
    └── security_evidence.rs
```

Events must consume the Security and Access Control implementations.

It must not duplicate cryptographic primitives, authentication, RBAC, ABAC or the zero-trust policy engine.

### 55\. Mandatory security invariants

No producer may impersonate Ledger Core merely by publishing an event with a `ledger.*` name.

No consumer may receive an event solely because it knows a Book ID.

No subscription may bypass revoked access.

No external destination may receive sensitive information without applicable authorisation.

No caller-controlled metadata may override trusted tenant scope.

### PART XXXVII — PRIVACY

### 56\. Data protection

```text
src/privacy/
├── mod.rs
├── event_data_classification.rs
├── payload_minimisation.rs
├── sensitive_field_binding.rs
├── authorised_projection.rs
├── field_disclosure.rs
├── redaction_binding.rs
├── pseudonymisation_binding.rs
├── retention_binding.rs
├── deletion_request_binding.rs
├── legal_hold_binding.rs
├── residency_binding.rs
└── privacy_evidence.rs
```

Events should generally communicate references and necessary changes rather than distribute entire confidential records.

For example, a payroll event may identify an authorised payroll run without exposing every employee's salary to unrelated consumers.

### PART XXXVIII — TENANT AND BOOK ISOLATION

### 57\. Scope enforcement

```text
src/isolation/
├── mod.rs
├── isolation_context.rs
├── tenant_boundary.rs
├── organisation_boundary.rs
├── book_boundary.rs
├── personal_boundary.rs
├── platform_boundary.rs
├── scoped_event_repository.rs
├── scoped_subscription_index.rs
├── scoped_channel_registry.rs
├── scoped_consumer_checkpoint.rs
├── resource_isolation_binding.rs
└── isolation_verification.rs
```

A failure, excessive workload or malicious subscription in one organisation must not unnecessarily compromise other organisations.

Book identifiers must be resolved within authoritative tenant and organisation context.

### PART XXXIX — CONCURRENCY

### 58\. Concurrent event processing

```text
src/concurrency/
├── mod.rs
├── expected_version.rs
├── publication_identity_guard.rs
├── stream_append_guard.rs
├── sequence_assignment_guard.rs
├── subscription_update_guard.rs
├── delivery_claim_guard.rs
├── acknowledgement_guard.rs
├── checkpoint_commit_guard.rs
├── consumer_group_guard.rs
├── replay_guard.rs
├── retention_guard.rs
├── fencing_binding.rs
├── conflict_classification.rs
└── concurrency_verification.rs
```

| Concurrent operation                 | Required guarantee                             |
| ------------------------------------ | ---------------------------------------------- |
| Same event published twice           | One logical event                              |
| Concurrent stream appends            | Valid stream ordering                          |
| Two workers claim a delivery         | Authoritative claim or safe duplicate handling |
| Concurrent acknowledgements          | Consistent delivery state                      |
| Concurrent checkpoint updates        | No invalid checkpoint regression               |
| Subscription revoked during dispatch | Applicable authorisation enforced              |
| Retention runs during replay         | Explicit retention-gap handling                |
| Broker and HTTP deliver same event   | Duplicate-safe consumption                     |

Concurrency primitives and transaction isolation should be reused from Database and Runtime.

### PART XL — OFFLINE-FIRST EVENTS

### 59\. Offline event infrastructure

```text
src/offline/
├── mod.rs
├── offline_event_context.rs
├── local_event_registry.rs
├── local_publication.rs
├── local_event_stream.rs
├── local_subscription.rs
├── local_delivery.rs
├── local_checkpoint.rs
├── deferred_remote_delivery.rs
├── offline_authority_binding.rs
├── provisional_event.rs
├── synchronisation_binding.rs
├── reconnect_reconciliation.rs
└── offline_verification.rs
```

Offline device

Local event storage and delivery

Independent server

Remote event infrastructure

Authorised exchange when connected

Offline Sync integration

Replication, reconciliation and conflict handling

Events must remain useful without RabbitMQ, internet access or a central Vimbai server.

Offline Sync owns replication of authoritative records. Events owns local publication and event delivery semantics.

An event must not be treated as an authoritative remote state change merely because it arrived from another device.

### PART XLI — DISTRIBUTED EVENTS

### 60\. Multi-node event coordination

```text
src/distributed/
├── mod.rs
├── distributed_event_context.rs
├── node_reference.rs
├── stream_authority.rs
│
├── coordination/
│   ├── mod.rs
│   ├── membership_binding.rs
│   ├── partition_ownership_binding.rs
│   ├── lease_binding.rs
│   ├── fencing_binding.rs
│   ├── consumer_placement_binding.rs
│   └── authority_transfer.rs
│
├── replication/
│   ├── mod.rs
│   ├── event_replication_binding.rs
│   ├── replica_position.rs
│   ├── replication_lag.rs
│   └── replication_reconciliation.rs
│
└── partitions/
    ├── mod.rs
    ├── network_partition_context.rs
    ├── permitted_local_publication.rs
    ├── deferred_distribution.rs
    ├── conflicting_event_identity.rs
    └── partition_recovery.rs
```

Events shall not implement its own general-purpose consensus protocol, cluster manager or distributed scheduler.

It must define the event-specific guarantees required from those infrastructure components.

### PART XLII — FEDERATION

### 61\. Independent Vimbai installations

```text
src/federation/
├── mod.rs
├── federation_context.rs
├── federation_peer.rs
├── federation_namespace.rs
│
├── agreements/
│   ├── mod.rs
│   ├── exchange_agreement.rs
│   ├── subscription_agreement.rs
│   ├── disclosure_agreement.rs
│   ├── retention_agreement.rs
│   └── trust_binding.rs
│
├── exchange/
│   ├── mod.rs
│   ├── federated_event.rs
│   ├── outbound_event.rs
│   ├── inbound_event.rs
│   ├── federated_receipt.rs
│   ├── origin_verification.rs
│   └── exchange_checkpoint.rs
│
└── protection/
    ├── mod.rs
    ├── federation_authorisation.rs
    ├── namespace_collision_guard.rs
    ├── forwarding_loop_guard.rs
    ├── disclosure_validation.rs
    ├── residency_binding.rs
    └── federation_reconciliation.rs
```

Independent organisations should be able to exchange authorised events without surrendering control of their internal data.

A supplier may receive a purchase-order event without gaining access to the customer's entire accounting Book.

### PART XLIII — RETENTION AND ARCHIVAL

### 62\. Event lifecycle governance

```text
src/retention/
├── mod.rs
├── retention_policy.rs
├── retention_class.rs
├── retention_context.rs
├── consumer_dependency.rs
├── retention_eligibility.rs
├── legal_hold_binding.rs
├── archival_binding.rs
├── expiration.rs
├── authorised_removal.rs
├── retention_gap.rs
└── retention_evidence.rs

src/archival/
├── mod.rs
├── archive_manifest.rs
├── archive_segment.rs
├── archive_index.rs
├── archive_storage_binding.rs
├── archive_integrity_binding.rs
├── archive_retrieval.rs
└── archive_verification.rs
```

Not every event must remain online forever.

Financial records retain their own authoritative retention requirements in Ledger Core and applicable domains.

Deleting an expired event delivery record must not delete the underlying financial transaction.

### PART XLIV — RESILIENCE

### 63\. Event infrastructure failure isolation

```text
src/resilience/
├── mod.rs
├── resilience_context.rs
├── failure_classification.rs
├── degraded_delivery.rs
├── local_continuity.rs
├── transport_failover_binding.rs
├── circuit_breaker_binding.rs
├── bulkhead_binding.rs
├── overload_binding.rs
├── consumer_isolation.rs
├── subscription_isolation.rs
├── recovery_coordination.rs
└── resilience_verification.rs
```

| Failure                         | Required response                            |
| ------------------------------- | -------------------------------------------- |
| RabbitMQ unavailable            | Preserve durable events and local operation  |
| Webhook destination unavailable | Isolate and retry applicable deliveries      |
| Slow WebSocket client           | Apply bounded queue policy                   |
| Malformed event                 | Reject or quarantine                         |
| Database unavailable            | Do not fabricate durable publication         |
| Worker crash                    | Recover unfinished delivery                  |
| Network partition               | Preserve local authority boundaries          |
| Schema registry unavailable     | Use validated cached schemas where permitted |
| Consumer failure                | Preserve its recoverable checkpoint          |
| Tenant overload                 | Apply scoped resource controls               |
| Device power loss               | Recover committed event state                |

### PART XLV — RECOVERY

### 64\. End-to-end recovery

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── recovery_plan.rs
│
├── publication/
│   ├── mod.rs
│   ├── interrupted_publication.rs
│   ├── missing_outbox_dispatch.rs
│   └── publication_reconciliation.rs
│
├── delivery/
│   ├── mod.rs
│   ├── interrupted_delivery.rs
│   ├── uncertain_acknowledgement.rs
│   ├── expired_delivery_claim.rs
│   └── delivery_reconciliation.rs
│
├── streams/
│   ├── mod.rs
│   ├── stream_gap_recovery.rs
│   ├── checkpoint_recovery.rs
│   ├── consumer_recovery.rs
│   └── stream_reconciliation.rs
│
└── verification/
    ├── mod.rs
    ├── recovery_validation.rs
    ├── recovery_receipt.rs
    └── recovery_verification.rs
```

A lost acknowledgement must not cause Events to invent a successful consumer outcome.

Where a consumer operation may already have completed, recovery must reconcile its stable identity and authoritative receipt.

### PART XLVI — OBSERVABILITY

### 65\. Operational event infrastructure

```text
src/observability/
├── mod.rs
├── event_metrics.rs
├── publication_metrics.rs
├── delivery_metrics.rs
├── consumer_metrics.rs
├── subscription_metrics.rs
├── queue_metrics.rs
├── stream_lag_metrics.rs
├── checkpoint_metrics.rs
├── retry_metrics.rs
├── dead_letter_metrics.rs
├── realtime_metrics.rs
├── transport_metrics.rs
├── tracing_binding.rs
├── diagnostic_binding.rs
└── observability_provider.rs
```

### 66\. Health and readiness

```text
src/health/
├── mod.rs
├── event_service_health.rs
├── publication_health.rs
├── storage_health_binding.rs
├── broker_health.rs
├── publisher_health.rs
├── consumer_health.rs
├── realtime_health.rs
├── subscription_health.rs
├── degraded_state.rs
├── readiness.rs
└── health_report.rs
```

Publisher and consumer health must remain separate.

A healthy local event service may have degraded remote distribution.

A disabled optional broker is not automatically an infrastructure failure.

### 67\. Illustrative operational dashboard

### Vimbai Events

Operational

Illustrative metrics — not live repository measurements

Events published

### 1,284,092

Active consumers

### 128

Pending deliveries

### 214

Dead-letter deliveries

### 7

Infrastructure status

Local event storage

Available

Durable publication

Available

Broker transport

Connected

Real-time channels

Available

Federated exchange

Not configured

Delivery throughput

Operational dashboards must report actual observed measurements and distinguish process-local metrics from installation-wide metrics.

### PART XLVII — EVENT QUERIES

### 68\. Scalable event retrieval

```text
src/queries/
├── mod.rs
├── event_lookup.rs
├── event_type_query.rs
├── producer_query.rs
├── stream_query.rs
├── partition_query.rs
├── correlation_query.rs
├── causation_query.rs
├── subscription_query.rs
├── delivery_query.rs
├── consumer_query.rs
├── checkpoint_query.rs
├── historical_query.rs
├── pagination_binding.rs
└── authorised_query_projection.rs
```

The existing fixed retrieval limits of 500 and 1,000 must be replaced with complete indexed pagination.

Page sizes may be configurable and bounded, but records must not silently disappear from query results because a collection has grown.

### PART XLVIII — EVENT EVIDENCE

### 69\. Independent verification

```text
src/evidence/
├── mod.rs
├── event_evidence.rs
├── producer_evidence.rs
├── publication_evidence.rs
├── commitment_evidence.rs
├── routing_evidence.rs
├── subscription_evidence.rs
├── delivery_evidence.rs
├── acknowledgement_evidence.rs
├── replay_evidence.rs
├── federation_evidence.rs
└── evidence_manifest.rs

src/verification/
├── mod.rs
├── verification_context.rs
├── envelope_verification.rs
├── producer_verification.rs
├── provenance_verification.rs
├── scope_verification.rs
├── stream_verification.rs
├── delivery_verification.rs
├── checkpoint_verification.rs
├── commitment_reference_verification.rs
└── verification_receipt.rs
```

Events owns evidence of its own publication and distribution operations.

Audit owns independent assurance.

Security owns the cryptographic mechanisms used to protect evidence.

### PART XLIX — EVENT CORRELATION

### 70\. End-to-end traceability

```text
src/correlation/
├── mod.rs
├── correlation_context.rs
├── correlation_identity.rs
├── causation_reference.rs
├── operation_reference.rs
├── parent_event_reference.rs
├── derived_event_reference.rs
├── workflow_reference.rs
├── trace_context_binding.rs
├── correlation_query.rs
└── correlation_verification.rs
```

For example, an authorised procurement process may produce a trace connecting:

```text
Purchase request
    └── Approval completed
        └── Purchase order created
            └── Goods received
                └── Supplier invoice recorded
                    └── Journal committed
                        └── Financial projection refreshed
```

Events preserves the relationships between these facts.

Workflow owns the actual business process.

### PART L — INTELLIGENCE INTEGRATION

### 71\. Event-driven intelligence

```text
src/intelligence_binding/
├── mod.rs
├── intelligence_event_subscription.rs
├── anomaly_signal_binding.rs
├── pattern_event_binding.rs
├── recommendation_event_binding.rs
├── intelligence_feedback_event.rs
├── authorised_feature_projection.rs
└── intelligence_event_evidence.rs
```

Vimbai Intelligence may consume event streams to identify patterns, anomalies, opportunities and operational problems.

Events shall not implement the reasoning algorithms itself.

An intelligence recommendation is not an authoritative financial operation or security decision.

### PART LI — WORKFLOW AND AUTOMATION

### 72\. Business process event bindings

```text
src/workflow_binding/
├── mod.rs
├── workflow_event_binding.rs
├── workflow_signal_binding.rs
├── workflow_correlation_binding.rs
├── workflow_receipt_binding.rs
└── workflow_subscription_binding.rs

src/automation_binding/
├── mod.rs
├── automation_event_binding.rs
├── trigger_subscription_binding.rs
├── automation_result_binding.rs
├── trigger_deduplication_binding.rs
└── automation_receipt_binding.rs
```

The crate must support event-driven workflows without becoming a workflow engine.

An event can notify Automation that a relevant condition occurred, but Automation determines whether an automated rule should run.

Workflow determines the next business process transition.

### PART LII — EVENT SERVICE'S OWN EVENTS

### 73\. Infrastructure event catalogue

```text
src/events/
├── mod.rs
├── event_published.rs
├── event_rejected.rs
├── subscription_created.rs
├── subscription_activated.rs
├── subscription_revoked.rs
├── delivery_scheduled.rs
├── delivery_attempted.rs
├── delivery_acknowledged.rs
├── delivery_failed.rs
├── delivery_quarantined.rs
├── consumer_registered.rs
├── consumer_disconnected.rs
├── checkpoint_committed.rs
├── replay_started.rs
├── replay_completed.rs
├── transport_degraded.rs
├── transport_recovered.rs
├── stream_created.rs
└── publication_binding.rs
```

Events must prevent uncontrolled recursive event generation.

Publishing an `event_published` event must not automatically generate an infinite chain of identical infrastructure events.

Operational telemetry should use the appropriate observability path where durable domain events are unnecessary.

### PART LIII — INTEROPERABILITY

### 74\. Open standards

```text
src/interoperability/
├── mod.rs
├── interchange_context.rs
│
├── cloudevents/
│   ├── mod.rs
│   ├── envelope_mapping.rs
│   ├── extension_mapping.rs
│   ├── structured_format.rs
│   ├── binary_format.rs
│   └── conformance_validation.rs
│
├── asyncapi/
│   ├── mod.rs
│   ├── channel_description.rs
│   ├── message_description.rs
│   └── contract_export.rs
│
└── external/
    ├── mod.rs
    ├── external_event_mapping.rs
    ├── external_schema_binding.rs
    ├── external_identity_mapping.rs
    └── interoperability_validation.rs
```

| Standard           | Intended application                     |
| ------------------ | ---------------------------------------- |
| CloudEvents        | Portable event envelopes                 |
| AsyncAPI           | Asynchronous interface documentation     |
| AMQP               | Broker transport                         |
| WebSocket          | Bidirectional real-time communication    |
| Server-Sent Events | Server-to-client event streaming         |
| JSON Schema        | Event schema validation                  |
| W3C Trace Context  | Distributed trace propagation            |
| OpenTelemetry      | Observability integration                |
| MQTT               | Potential lightweight device integration |
| RFC 3339           | Interoperable timestamp representation   |

These are target standards. Compliance must be demonstrated through conformance testing rather than assumed.

### PART LIV — BOOK PROFILES

### 75\. Event capabilities for every Book

```text
events/profiles/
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
├── cooperative/
│   └── default.json
├── nonprofit/
│   └── default.json
├── government/
│   └── default.json
├── international/
│   └── default.json
└── custom/
```

| Book type     | Example event usage                                |
| ------------- | -------------------------------------------------- |
| Personal      | Expense changes and local financial updates        |
| Household     | Shared expenses and authorised member updates      |
| Community     | Membership, contributions and community activities |
| Sole trader   | Sales, purchases and stock changes                 |
| Company       | Departmental and enterprise event streams          |
| Cooperative   | Member activities and collective decisions         |
| Non-profit    | Donations, grants and expenditure events           |
| Government    | Public financial and administrative events         |
| International | Federated multi-organisation events                |

Book capabilities must be resolved from the Books infrastructure.

Events profiles may configure delivery behaviour but must not create a second Book type registry.

### PART LV — DEPLOYMENT PROFILES

### 76\. Hardware-adaptive infrastructure

```text
events/profiles/deployment/
├── embedded.json
├── mobile_offline.json
├── desktop_local.json
├── single_server.json
├── small_cluster.json
├── enterprise_cluster.json
├── distributed.json
└── federated.json
```

Offline mobileLocal persistence, minimal workers, bounded queues

DesktopLocal streams and optional remote subscriptions

Self-hosted serverDurable consumers and optional broker

Distributed enterprisePartitioned streams and concurrent consumers

Global federationIndependent installations and authorised event exchange

Deployment profiles are configuration inputs, not hardcoded hardware classifications.

Runtime should adapt event workloads to available resources.

### PART LVI — RESOURCE MANAGEMENT

### 77\. Event workloads

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── publication_workload.rs
├── delivery_workload.rs
├── consumer_workload.rs
├── replay_workload.rs
├── archival_workload.rs
├── reconciliation_workload.rs
├── federation_workload.rs
├── streaming_workload.rs
├── resource_requirements.rs
├── checkpoint_contract.rs
├── cancellation_contract.rs
└── runtime_binding.rs
```

The event system must support incremental processing, bounded queues, batching, backpressure, indexed queries, cancellation and workload isolation.

It must not spawn an uncontrolled asynchronous task for every event during high-volume publication.

### PART LVII — SIMULATION

### 78\. Safe testing and event injection

```text
src/simulation/
├── mod.rs
├── simulation_context.rs
├── simulated_event.rs
├── simulated_producer.rs
├── simulated_consumer.rs
├── simulated_transport.rs
├── simulated_clock_binding.rs
├── simulated_delivery.rs
├── failure_scenario.rs
├── replay_simulation.rs
└── simulation_report.rs
```

The existing four trigger endpoints are explicitly described in the source as pipeline testing endpoints.

They should be reconciled with this simulation subsystem.

A simulated `accounting.journal_entry.created` event must not be indistinguishable from an authoritative journal event.

### PART LVIII — CONFIGURATION AND POLICIES

### 79\. Versioned event policies

```text
src/policies/
├── mod.rs
├── event_policy.rs
├── policy_registry.rs
├── policy_version.rs
├── policy_resolution.rs
├── policy_validation.rs
│
├── publication/
│   ├── mod.rs
│   ├── acceptance_policy.rs
│   ├── producer_policy_binding.rs
│   └── durability_policy.rs
│
├── distribution/
│   ├── mod.rs
│   ├── routing_policy.rs
│   ├── delivery_policy.rs
│   ├── retry_policy.rs
│   ├── acknowledgement_policy.rs
│   └── priority_policy.rs
│
└── governance/
    ├── mod.rs
    ├── retention_policy.rs
    ├── replay_policy.rs
    ├── federation_policy.rs
    ├── privacy_policy_binding.rs
    └── security_policy_binding.rs
```

Configuration must support installation, tenant, organisation, Book and subscription scopes where applicable.

Local policies must not weaken mandatory security controls.

Canonical policy types should be defined once; similarly named subsystem modules should consume those types rather than define incompatible alternatives.

### PART LIX — PORTABILITY

### 80\. Import and export

```text
src/import/
├── mod.rs
├── event_import_request.rs
├── event_import_manifest.rs
├── schema_resolution.rs
├── origin_verification.rs
├── identity_conflict.rs
├── import_validation.rs
├── import_checkpoint.rs
└── import_receipt.rs

src/export/
├── mod.rs
├── event_export_request.rs
├── event_export_manifest.rs
├── stream_export.rs
├── subscription_export.rs
├── checkpoint_export.rs
├── evidence_export.rs
├── disclosure_binding.rs
└── export_receipt.rs
```

Event history should be portable between compatible authorised Vimbai installations.

The Events crate must not introduce its own encrypted whole-Book file format.

Book packaging and encryption belong to the appropriate Books and Security infrastructure.

### PART LX — LEGACY MIGRATION

### 81\. Existing file migration

| Existing file | Proposed destination                                                               |
| ------------- | ---------------------------------------------------------------------------------- |
| events.rs     | Publication, registry, subscriptions, routing, delivery, queries and compatibility |
| broker.rs     | Broker infrastructure, AMQP adapter and transport contracts                        |
| realtime.rs   | Real-time ingestion, distribution, continuity and statistics                       |
| sockets.rs    | Socket hubs, connections, membership, bounded queues and relay health              |
| lib.rs        | Stable public exports and crate boundaries                                         |

### 82\. Existing function migration

| Existing function             | Target responsibility                                   |
| ----------------------------- | ------------------------------------------------------- |
| publish()                     | Validated event publication                             |
| publish_by_type()             | Registry-based publication                              |
| bus_subscribe()               | Authorised subscription creation                        |
| bus_subscriptions()           | Paginated subscription query                            |
| get_subscription()            | Authorised subscription lookup                          |
| delete_subscription()         | Subscription retirement or revocation                   |
| bus_events()                  | Indexed event query                                     |
| bus_event()                   | Event lookup                                            |
| event_deliveries()            | Delivery history                                        |
| event_types()                 | Dynamic event catalogue                                 |
| metrics()                     | Observability                                           |
| trigger_journal_entry()       | Explicit simulation or authoritative domain binding     |
| trigger_budget_variance()     | Simulation or Budgeting event binding                   |
| trigger_transaction_flagged() | Simulation or Risk event binding                        |
| trigger_approval_requested()  | Simulation or Workflow event binding                    |
| book_channel()                | Trusted scoped channel resolution                       |
| normalise()                   | Canonical envelope mapping                              |
| ingest()                      | Authorised real-time ingestion                          |
| broadcast()                   | Scoped channel distribution                             |
| channel_stats()               | Real-time statistics                                    |
| start_consuming()             | Supervised broker consumption                           |
| to_broker()                   | Durable dispatch binding or explicit ephemeral delivery |
| broker::publish()             | Transport-specific publication                          |
| Hub::open()                   | Authorised connection registration                      |
| Hub::send()                   | Bounded channel fan-out                                 |
| hub()                         | Compatibility access to managed service instance        |
| relay()                       | Compatibility access to managed relay state             |

### 83\. Persistent record migration

```text
src/migration/
├── mod.rs
├── legacy_bus_event.rs
├── legacy_bus_subscription.rs
├── legacy_bus_delivery.rs
├── legacy_realtime_delivery.rs
├── legacy_realtime_broadcast.rs
├── legacy_event_type_registry.rs
├── legacy_priority.rs
├── legacy_filter_expression.rs
├── legacy_subscription_secret.rs
├── legacy_callback_url.rs
├── legacy_timestamp.rs
├── legacy_book_scope.rs
├── legacy_retry_metadata.rs
├── legacy_delivery_status.rs
├── legacy_test_event.rs
├── legacy_deduplication.rs
├── historical_evidence_preservation.rs
├── migration_validation.rs
└── migration_receipt.rs
```

Historical records marked `delivered` must not automatically be upgraded to confirmed consumer processing.

Existing records containing subscription secrets require a controlled migration into protected credential references.

Historical events with uncertain producer or scope provenance must retain that uncertainty.

### PART LXI — COMPATIBILITY

### 84\. Existing API preservation

```text
src/compatibility/
├── mod.rs
├── legacy_event_exports.rs
├── legacy_broker_exports.rs
├── legacy_realtime_exports.rs
├── legacy_socket_exports.rs
├── legacy_event_envelope.rs
├── legacy_subscription_contract.rs
├── legacy_delivery_response.rs
├── legacy_channel_name.rs
├── legacy_event_type_alias.rs
├── legacy_service_routes.rs
├── contract_version.rs
├── deprecation.rs
└── compatibility_verification.rs
```

Existing API consumers must be reconciled before public functions or routes are removed.

Compatibility must not preserve misleading delivery guarantees or insecure scope handling as authoritative production behaviour.

### PART LXII — MACHINE-READABLE CONTRACTS

### 85\. Contract directory

```text
events/contracts/
├── event-envelope.schema.json
├── event-descriptor.schema.json
├── event-schema.schema.json
├── producer.schema.json
├── consumer.schema.json
├── consumer-group.schema.json
├── publication-request.schema.json
├── publication-receipt.schema.json
├── publication-intent.schema.json
├── outbox-entry.schema.json
├── inbox-entry.schema.json
├── stream.schema.json
├── partition.schema.json
├── stream-offset.schema.json
├── topic.schema.json
├── channel.schema.json
├── subscription.schema.json
├── event-filter.schema.json
├── routing-plan.schema.json
├── delivery-request.schema.json
├── delivery-attempt.schema.json
├── delivery-outcome.schema.json
├── acknowledgement.schema.json
├── consumer-checkpoint.schema.json
├── replay-request.schema.json
├── replay-receipt.schema.json
├── transport-descriptor.schema.json
├── broker-configuration.schema.json
├── realtime-message.schema.json
├── socket-subscription.schema.json
├── retry-policy.schema.json
├── dead-letter-entry.schema.json
├── quarantine-entry.schema.json
├── retention-policy.schema.json
├── federation-agreement.schema.json
├── federated-event.schema.json
├── event-evidence.schema.json
├── event-profile.schema.json
├── event-policy.schema.json
└── operation-outcome.schema.json
```

Each contract must specify ownership, versioning, scope, validation, invariants, compatibility and failure semantics.

### PART LXIII — TESTING

### 86\. Comprehensive testing structure

```text
events/tests/
├── conformance/
├── integration/
├── envelopes/
├── registry/
├── schemas/
├── classification/
├── publication/
├── outbox/
├── storage/
├── streams/
├── topics/
├── channels/
├── partitioning/
├── ordering/
├── subscriptions/
├── filtering/
├── routing/
├── delivery/
├── acknowledgements/
├── consumers/
├── inbox/
├── idempotency/
├── checkpoints/
├── replay/
├── broker/
├── transports/
├── realtime/
├── sockets/
├── protocols/
├── webhooks/
├── retries/
├── dead_letter/
├── quarantine/
├── backpressure/
├── priority/
├── batches/
├── time/
├── financial/
├── security/
├── privacy/
├── isolation/
├── concurrency/
├── offline/
├── distributed/
├── federation/
├── retention/
├── archival/
├── resilience/
├── recovery/
├── observability/
├── health/
├── queries/
├── evidence/
├── verification/
├── correlation/
├── interoperability/
├── workloads/
├── simulation/
├── policies/
├── import/
├── export/
├── migration/
├── compatibility/
├── property_based/
├── model_based/
├── fault_injection/
└── scale/
```

### 87\. Benchmarks

```text
events/benches/
├── envelope_validation.rs
├── schema_resolution.rs
├── event_publication.rs
├── batch_publication.rs
├── outbox_dispatch.rs
├── stream_append.rs
├── stream_read.rs
├── subscription_matching.rs
├── event_filtering.rs
├── event_routing.rs
├── concurrent_delivery.rs
├── consumer_acknowledgement.rs
├── durable_deduplication.rs
├── checkpoint_commit.rs
├── historical_replay.rs
├── broker_throughput.rs
├── realtime_fanout.rs
├── socket_membership.rs
├── backpressure.rs
├── tenant_isolation.rs
├── event_recovery.rs
└── historical_query.rs
```

### 88\. Mandatory acceptance criteria

| Scenario                             | Required result                                  |
| ------------------------------------ | ------------------------------------------------ |
| Unregistered event type              | Rejected or quarantined under applicable policy  |
| Invalid schema                       | No authoritative publication                     |
| Spoofed producer                     | Prevented                                        |
| Conflicting Book scope               | Rejected                                         |
| Duplicate publication                | One logical event                                |
| Same identity with different payload | Conflict                                         |
| Broker unavailable                   | Durable local publication preserved              |
| Crash after domain commitment        | Publication intent recovered                     |
| Crash after broker acceptance        | Safe reconciliation                              |
| Duplicate broker delivery            | Duplicate-safe consumer processing               |
| Lost acknowledgement                 | No fabricated success                            |
| Consumer disconnected                | Recoverable delivery where contracted            |
| Slow socket                          | Bounded resource usage                           |
| Revoked access                       | Further unauthorised delivery prevented          |
| Cross-tenant subscription            | Prevented                                        |
| More than 500 subscriptions          | No silent omission                               |
| More than 1,000 historical events    | Complete paginated retrieval                     |
| Invalid filter expression            | Subscription validation failure                  |
| Malformed broker payload             | Observable rejection or quarantine               |
| Historical event replay              | No duplicate financial effect                    |
| Simulation event                     | Cannot impersonate authoritative production fact |
| Schema upgrade                       | Historical event remains interpretable           |
| Retention gap                        | Explicit gap response                            |
| Network partition                    | Defined authority and delivery behaviour         |
| Ledger commit failure                | No false committed financial event               |
| Unsafe Rust                          | Prohibited                                       |

### PART LXIV — FUNDAMENTAL GUARANTEES

### 89\. Engineering characteristics

| Guarantee             | Events interpretation                                                  |
| --------------------- | ---------------------------------------------------------------------- |
| Atomicity             | Publication intents and related state changes commit consistently      |
| Consistency           | Event and delivery invariants remain valid                             |
| Isolation             | Tenant, Book and consumer boundaries remain protected                  |
| Durability            | Committed durable events survive applicable failures                   |
| Immutability          | Material event contents and delivery history remain traceable          |
| Determinism           | Equivalent routing inputs and policies produce reproducible decisions  |
| Idempotency           | Repeated requests do not duplicate logical events or supported effects |
| Traceability          | Publication and delivery outcomes remain explainable                   |
| Recoverability        | Interrupted delivery resumes or reconciles                             |
| Extensibility         | New schemas and transports do not require engine rewrites              |
| Sovereignty           | Independent installations retain authority                             |
| Confidentiality       | Event information is disclosed only as authorised                      |
| Resilience            | Failures remain isolated where possible                                |
| Temporal correctness  | Event time and sequence retain distinct meanings                       |
| Financial integrity   | Event infrastructure cannot fabricate ledger commitments               |
| Interoperability      | Authorised systems exchange compatible events                          |
| Resource adaptability | Processing respects available hardware and deployment budgets          |

These guarantees must be qualified by the event's declared durability class and transport contract.

### PART LXV — DOCUMENTATION

### 90\. Documentation directory

```text
events/docs/
├── architecture/
│   ├── overview.md
│   ├── platform-boundaries.md
│   ├── event-envelope.md
│   ├── event-registry.md
│   ├── schema-evolution.md
│   ├── publication-model.md
│   ├── transactional-outbox.md
│   ├── consumer-inbox.md
│   ├── stream-model.md
│   ├── partitioning.md
│   ├── ordering.md
│   ├── subscription-model.md
│   ├── routing-model.md
│   ├── delivery-guarantees.md
│   ├── acknowledgement-model.md
│   ├── consumer-checkpoints.md
│   ├── event-replay.md
│   ├── broker-integration.md
│   ├── realtime-distribution.md
│   ├── socket-infrastructure.md
│   ├── webhook-integration.md
│   ├── backpressure.md
│   ├── ledger-integration.md
│   ├── security-model.md
│   ├── privacy-model.md
│   ├── tenant-isolation.md
│   ├── offline-events.md
│   ├── distributed-events.md
│   ├── federation.md
│   ├── retention.md
│   └── recovery-model.md
│
├── subsystems/
├── files/
├── contracts/
├── schemas/
├── policies/
├── profiles/
├── protocols/
├── standards/
├── migration/
├── operations/
└── verification/
```

### 91\. Independent per-file design requirements

Every implementation file must have an independent engineering contract containing:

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
STATE_TRANSITIONS
EVENT_INVARIANTS
DELIVERY_GUARANTEES
ORDERING_GUARANTEES
FINANCIAL_INVARIANTS
SECURITY_REQUIREMENTS
PRIVACY_REQUIREMENTS
CONCURRENCY
IDEMPOTENCY
RESOURCE_REQUIREMENTS
TEMPORAL_REQUIREMENTS
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
IMPLEMENTATION_REQUIREMENTS
VERIFICATION_REQUIREMENTS
FREEZE_CRITERIA
```

No placeholder implementation, fabricated acknowledgement or simulated production delivery shall satisfy acceptance.

### PART LXVI — CONSOLIDATED TARGET STRUCTURE

### 92\. Complete proposed Events crate

```text
rust/crates/platform/events/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── EVENTS-DESIGN.md
├── CHANGELOG.md
│
├── contracts/
├── schemas/
├── registry/
├── policies/
├── profiles/
├── protocols/
├── fixtures/
├── locales/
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
│   ├── envelopes/
│   ├── registry/
│   ├── schemas/
│   ├── classification/
│   ├── publication/
│   ├── outbox/
│   ├── storage/
│   ├── streams/
│   ├── topics/
│   ├── channels/
│   ├── partitioning/
│   ├── ordering/
│   ├── subscriptions/
│   ├── filtering/
│   ├── routing/
│   ├── delivery/
│   ├── acknowledgements/
│   ├── consumers/
│   ├── inbox/
│   ├── idempotency/
│   ├── checkpoints/
│   ├── replay/
│   ├── broker/
│   ├── transports/
│   ├── realtime/
│   ├── sockets/
│   ├── protocols/
│   ├── webhook_binding/
│   ├── retries/
│   ├── dead_letter/
│   ├── quarantine/
│   ├── backpressure/
│   ├── priority/
│   ├── batches/
│   ├── time/
│   ├── financial/
│   ├── security/
│   ├── privacy/
│   ├── isolation/
│   ├── concurrency/
│   ├── offline/
│   ├── distributed/
│   ├── federation/
│   ├── retention/
│   ├── archival/
│   ├── resilience/
│   ├── recovery/
│   ├── observability/
│   ├── health/
│   ├── queries/
│   ├── evidence/
│   ├── verification/
│   ├── correlation/
│   ├── intelligence_binding/
│   ├── workflow_binding/
│   ├── automation_binding/
│   ├── events/
│   ├── interoperability/
│   ├── workloads/
│   ├── simulation/
│   ├── policies/
│   ├── import/
│   ├── export/
│   ├── migration/
│   └── compatibility/
│
├── tests/
├── benches/
└── examples/
```

This structure describes logical responsibilities. Before implementation freeze, overlapping types, validation functions and integration bindings must be consolidated into single authoritative implementations.

### PART LXVII — IMPLEMENTATION ROADMAP

### 93\. Dependency-first implementation

* Repository reconciliation — Inspect all consumers, database contracts, Webhooks, Security, Offline Sync and repository governance.

* Canonical event contracts — Establish typed envelopes, identities, scopes and publication outcomes.

* Security corrections — Eliminate caller-controlled scope authority, unsafe destination handling and producer impersonation.

* Dynamic registry — Replace the fixed event catalogue with versioned registration.

* Durable publication — Establish transactional outbox and authoritative commitment bindings.

* Subscription engine — Implement indexed matching, functional filtering and lifecycle management.

* Delivery guarantees — Implement durable delivery intents, acknowledgements and recovery.

* Consumer correctness — Introduce inbox contracts, idempotency and checkpoints.

* Broker restructuring — Preserve the existing AMQP adapter while adding confirmed publication and durable consumer modes.

* Real-time infrastructure — Introduce scoped channels, bounded queues and reconnect continuity.

* Historical streams and replay — Enable safe recovery and projection rebuilding.

* Financial integration — Verify authoritative ledger commitment publication end to end.

* Offline operation — Support local event infrastructure without external brokers.

* Distributed and federated operation — Establish partition, authority and independent-installation guarantees.

* Retention and observability — Complete event lifecycle and operational visibility.

* Migration and compatibility — Preserve historical records and existing consumers.

* Production assurance — Complete per-file contracts, conformance tests, fault injection, benchmarks and D4 assessment.

### PART LXVIII — ULTIMATE CAPABILITIES

### 94\. Target capabilities

Universal event bus

Dynamic event registry

Versioned schemas

Typed envelopes

Durable publication

Transactional outbox

Consumer inbox

Continuous streaming

Event subscriptions

Dynamic topics

Scoped channels

Deterministic filtering

Event routing

Partitioned streams

Causal ordering

Delivery acknowledgements

Consumer groups

Durable checkpoints

Historical replay

Idempotent processing

Duplicate suppression

AMQP integration

Transport abstraction

WebSocket distribution

Server-Sent Events

Webhook integration

Bounded socket queues

Backpressure

Adaptive batching

Durable retries

Dead-letter management

Event quarantine

Priority policies

Financial event integration

Ledger commitment references

Zero-trust integration

Tenant isolation

Book isolation

Offline-first operation

Distributed operation

Federation

Self-hosting

Sovereignty

Event archival

Retention policies

Failure isolation

Crash recovery

Event correlation

Independent verification

Operational metrics

Schema interoperability

Workflow integration

Automation integration

Intelligence integration

Hardware adaptation

Portable event history

Safe Rust

These are proposed target capabilities, not a declaration that they are already implemented.

### PART LXIX — FINAL ARCHITECTURAL POSITION

### 95\. Events within Vimbai

Ledger Core

Business domains

Platform services

### Events

Vimbai's event communication infrastructure

Publish · Persist · Route · Stream · Deliver · Acknowledge · Replay

Workflow

Automation

Intelligence

Analytics

Notifications

Integrations

Reporting

User interfaces

External consumers

Shared infrastructure dependencies

Database

Runtime

Security

Access Control

Offline Sync

Webhooks

### 96\. Definitive ownership

| Question                                       | Authoritative owner               |
| ---------------------------------------------- | --------------------------------- |
| Did a financial transaction commit?            | Ledger Core                       |
| What does the financial transaction mean?      | Accounting                        |
| What event describes the change?               | Authoritative producing component |
| Was the event durably published?               | Events                            |
| Which subscribers should receive it?           | Events with Security enforcement  |
| Is a subscriber authorised?                    | Security and Access Control       |
| Which worker executes delivery?                | Runtime                           |
| How is an event persisted?                     | Database                          |
| How is an event transported?                   | Events transport binding          |
| How is an HTTP callback transmitted?           | Webhooks                          |
| What happens after a workflow event?           | Workflow                          |
| Should an automated action run?                | Automation                        |
| What can be inferred from the event?           | Intelligence                      |
| How are records replicated?                    | Offline Sync                      |
| Who independently verifies the infrastructure? | Audit                             |

### PART LXX — FINAL REPOSITORY ASSESSMENT

### 97\. Verification status

| Requirement                           | Status                                                         |
| ------------------------------------- | -------------------------------------------------------------- |
| Actual Events directory               | Verified                                                       |
| Existing Cargo.toml                   | Inspected                                                      |
| Existing lib.rs                       | Inspected                                                      |
| Existing broker.rs                    | Production implementation inspected                            |
| Existing events.rs                    | Retrieved in sections; major production operations inspected   |
| Existing realtime.rs                  | Retrieved in sections; selected operations and tests inspected |
| Existing sockets.rs                   | Production implementation inspected                            |
| Existing event types                  | 36 confirmed                                                   |
| Existing persistent record kinds      | 5 confirmed                                                    |
| Existing AMQP transport               | Confirmed                                                      |
| Existing Webhooks dependency          | Confirmed                                                      |
| Existing unbounded socket queues      | Confirmed                                                      |
| Comprehensive target architecture     | Specified                                                      |
| Exhaustive cross-crate reconciliation | Outstanding                                                    |
| Independent per-file contracts        | Outstanding                                                    |
| Implementation                        | Not performed                                                  |
| Compilation and testing               | Not performed                                                  |
| D4 implementation readiness freeze    | Outstanding                                                    |

### 98\. Final recommendation

Retain and strengthen the existing `vimbai_service_events` crate.

The most important architectural improvements are durable publication, authoritative scope enforcement, configurable event registration, recoverable subscriptions, consumer acknowledgements, bounded real-time streaming and genuine end-to-end delivery guarantees.

I inspected the actual repository at commit `27f387fd1639b4bbfee31e704f3d813f6e918deb`. Although all existing source files were retrieved, output limits prevented exhaustive semantic inspection of every source line and test. The latest neighbouring design documents, database transaction contracts, API consumers and repository-wide governance requirements have not been completely reconciled.

The proposed directory structure and additional protocol integrations are architectural recommendations. No repository files have been modified, and this specification is not yet frozen at D4.

Ultimately, Vimbai Events should become the communication backbone of Vimbai, supporting everything from a single transaction on an offline mobile device to billions of financial and operational events across independent distributed organisations.

Ledger Core preserves financial truth. Events distributes that truth. Workflow coordinates the response. Automation determines when work should begin. Runtime provides the infrastructure that keeps everything operating.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 076 implementation handoff reconciliation.** Export ready, privately available, downloaded and read-only opened are different states; none implies external sharing, merge or sync. See [operation contracts](../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 075 implementation handoff reconciliation.** Physical proof and communication delivery are distinct; only authorized owner commits emit immutable event IDs and no redelivery repeats effects. See [operation contracts](../../../../review/BATCH-075-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-075-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 074 implementation handoff reconciliation.** Contract schedules, payments, amendments and posted carrying changes are separate owner events; retries are not new payments. See [operation contracts](../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 073 implementation handoff reconciliation.** Separate estimate, qualified Accounting and Ledger decisions, owner application, and bank recovery observations in versioned events. See [operation contracts](../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 072 implementation handoff reconciliation.** Import, observed bank state and reconciliation have separate event semantics; repeated delivery cannot create another transaction or journal. See [operation contracts](../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 071 implementation handoff reconciliation.** Publish custody, sale, amount qualification and remittance as separate immutable owner events; replay does not move stock or money. See [operation contracts](../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 070 implementation handoff reconciliation.** Publication of a transfer pair, fee classification or posted result uses distinct owner events and cannot initiate an exchange or cash transfer. See [operation contracts](../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 069 implementation handoff reconciliation.** Release, issue, inspection, costing and posting are distinct event families; redelivery does not create another owner effect. See [operation contracts](../../../../review/BATCH-069-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-069-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 068 implementation handoff reconciliation.** Keep delivery ACK, occurrence resolution, draft creation, invoice issuance and externally confirmed effects distinct. See [operation contracts](../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** Advance admission, application, refund observation and Ledger result are distinct durable owner events; redelivery does not trigger cash. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** Book-owner facts and group projection are different event families; no remote posting or duplicate effects on redelivery. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 065 implementation handoff reconciliation.** Pledge, receipt match, eligible use and acknowledgment are distinct owner events. Redelivery does not imply settlement, release or send. See [operation contracts](../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 064 implementation handoff reconciliation.** Price amendments and valuation applications are not stock movements or paid invoices; publish each owner effect once after admission. See [operation contracts](../../../../review/BATCH-064-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-064-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 063 implementation handoff reconciliation.** Distinguish migration backfill and actual forward source activity; do not trigger normal payment or invoice side effects during replay. See [operation contracts](../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Publish close, adjustment and issue as different owner facts with stable event identities; transport receipt does not establish financial commit. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 059 implementation handoff reconciliation.** Publish only after owning commits with distinct operation IDs, so retirement, posting and payment consumers remain independent. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Publish minimal references after eligible owner commits and deduplicate original and corrective operation IDs. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Receipt, valuation, open-item application and posting each have an owner identity and immutable allowed transitions. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 056 implementation handoff reconciliation.** Budget owner outbox publishes only applied revisions. Duplicate delivery must not consume a second hold or claim durable settlement. See [operation contracts](../../../../review/BATCH-056-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-056-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** Maintain provider event ordering versus arrival separately. Historic events cannot downgrade a qualified outcome or authorize cash, stock or journal effects. See [operation contracts](../../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Messages and callbacks are separately retained transport provenance; consumer dedup and qualified owner proof govern actual state changes. See [operation contracts](../../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Keep pickup/dispatch/delivery observations separate from admitted Inventory issues and invoices. Events cannot advance source state without owner qualification. See [operation contracts](../../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Carrier milestones and UI notifications are observations, not Inventory receipts. Resumes and replay do not duplicate admitted movement. See [operation contracts](../../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Stock-related events may carry qualified observation references, never replace movement or Ledger receipt. Restore does not automatically redispatch. See [operation contracts](../../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Retain qualified historic event lineage without replaying external deliveries or applying current authority from archived event notifications. See [operation contracts](../../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Publish close fact only from independently approved authoritative receipt. Observed deliveries and checkpoints do not certify closure, disclosure or Ledger posting. Corrections link without rewriting history. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** A committed producer event and scoped delivery/checkpoint are distinct. Replay cannot re-execute the sale, make a provisional result posted or authorize broader projection. See [operation contracts](../../../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** Event schema and delivery profile can migrate independently; maintain original receipt/sequence and separate authorised projections. Missing row behind bounded legacy reads is not absence. No implicit advancement of owner frontier from transport completion. [Implementation gates](../../../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.

**Batch 042 reconciliation.** Added 31 [path-mapped candidate designs](../../../../review/BATCH-042-EXACT-DESIGN-INDEX.md) and a separate [synthetic acceptance register](../../../../review/BATCH-042-ACCEPTANCE-INDEX.md). Distinguish delivery or list observations from committed business facts. Preserve legacy response shape and coverage limits without overstating completeness. Readiness remains NotRun until existing behavior and target acceptance are checked. Existing master content is retained verbatim.

**Batch 111 reconciliation.** Keep persisted event, attempt, observed transport and acknowledged consumer effect distinct; advisory realtime hints cannot post. See [depth review](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md).


# Ownership

This file owns event ordering, lifecycle and end-to-end evidence. The original design below is preserved from the repository.

# Does not own

This file does not own upstream sources, grant issuance, journal durability, or independent settlement.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): The master distinguishes producer, outbox, delivery/inbox and acknowledgment.

Proposed qualified behavior: Specify effectively-once only with durable consumer guard, and no distributed transaction claim across independent owners.

Revision 40 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Current Events modules have stored event and broker/socket paths.

Proposed protected behavior: Publish from committed owner event identity, retain independent subscriber transport outcomes and replay cursors. No ACK upgrades domain evidence.

Revision 20, source observation at 2187ba166dcc (Git blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Keep existing event types and compatibility paths. The pinned publisher and realtime path cannot by themselves establish downstream application.

Proposed protected behavior: Use durable outbox intent, scoped cursor, consumer admission and independently read outcome. Apply one consumer effect per event identity and consumer scope under a durable uniqueness check. Require a snapshot plus replay protocol at retention gaps. No event changes posting status without proof from the financial owner.

Preserve existing behavior and public names unless separate migration evidence qualifies a change.


Revision 89 rollout: freeze legacy public status semantics. First add scoped stable identities and versioned evidence grades; introduce protected delivery with explicit selection. Shadow without sending, compare source coverage and classifications by identity, then activate by subscription. Rollback changes route selection only; retain original delivery identities and qualified receipts.
Evidence grades: source committed, durable publication intent, published event, delivery prepared, sent/unknown, transport accepted, consumer received, consumer effect verified. Later grades need independent evidence; missing evidence cannot be derived from counters or HTTP status. Only the responsible domain may attest its business operation.
Proposed contracts: resolve(scope, original_id, digest) -> Absent | Pending | Verified(evidence_ref) | Rejected(reason_ref) | Unknown. Advance a cursor using compare-and-set with scope, expected revision, assignment epoch, candidate contiguous end and references qualifying each position. Advance nothing on gaps or conflicting IDs. No new ID is generated for ambiguous issued work.
Recovery order: validate current authority and cursor → reconcile original issue/effect → fence stale claim → resume from verified prefix. If retention removed indispensable proof, mark gap and require explicit recovery rather than guessing. Exactly-once business effects require the consumer’s atomic or independently idempotent mutation boundary.
Bind source commitment to outbox intent in one transaction where supported. For a separate Ledger store consume a verified committed-record feed and deduplicate by source ID plus occurrence. Record policy and immutable digest alongside accepted receipt. Event consumers that cannot implement durable deduplication must not qualify for effect-once behavior.
Primary cuts: atomic or recoverable publication first; idempotent inbox and contiguous checkpoints second; authorized projection replay third. Check subscription eligibility after recovery and do not turn an offline local receipt into authoritative permission or applied proof.
Cross-crate ownership and handoffs are paired with the [neighbor design](../webhooks/WEBHOOKS-DESIGN.md).
Observed pinned source `rust/crates/platform/events/src/events.rs:487` (`"total_events": events.len(),`): The pinned metrics function derives total events from its locally retrieved record list.

Reconciliation rule: A metric total identifies the sampled cutoff and whether the count is partial; it does not assert total historical events without complete coverage.

# Integration

```text
scoped owner evidence
   ↓
rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md
   ↓
authorized consumer
```

# Scalability

No semantic limit is imposed on eligible records or exact quantity precision. Bound working sets by explicit per-scope budgets.

# Determinism

Freeze policy and evidence versions; order scoped effects by stable identity.

# Resource safety

Use Safe Rust and native concurrency in the implementation. Do not keep database locks during external lookups.

# Errors

Refusal, stale revision, conflict and unknown outcome have separate meanings.

# Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

Versioned scoped identifiers and revisions; encode operation identity, attempt identity and proof type separately. Preserve missing and unknown states without materializing protected payloads in logs.

Protected representation: Represent event cut, producer, scope generation, payload digest, broker receipt and consumer receipt as separately verifiable facts.

Keep typed scope, exact values and immutable evidence identifiers.

# Testing

File-specific proposed acceptance (NotRun): Fixture contains 1001 public catalogue event observations but a 1000-row sample: report 1000 sampled and incomplete, not 1000 historical total.

Proposed acceptance IDs ECX02, ECX04, ECX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs RQ11, RQ12, RQ13, RQ14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IE15, IE17, IE18, IE19 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Keep compatibility tests passing. Proposed cases are NotRun.

Revision 89 acceptance register: proposed, not executed as part of baseline Rust tests.
EV89-01 (NotRun). Given Submit one committed source event twice with the same key and digest, then submit changed content with that key. Expected: Return the first publication receipt twice; changed content yields conflict and the logical event count remains one.
EV89-02 (NotRun). Given Lose the process between source commitment and broker response. Expected: If outbox intent committed atomically it remains recoverable. Query by original ID. If using separate stores, use verified source feed rather than claiming a shared commit.
EV89-03 (NotRun). Given Observe sequence 8 before 7 in a strict stream. Expected: Keep watermark 6. After qualified 7 and 8, advance to 8. Other streams continue.
EV89-04 (NotRun). Given Transport accepts a delivery but consumer effect cannot be looked up. Expected: Show transport accepted and processing unknown. Do not issue an applied receipt or auto-retry under a fresh ID.
EV89-05 (NotRun). Given A consumer provides a cumulative acknowledgement through 12 while 11 is unresolved. Expected: Keep durable prefix at 10 unless 11 is independently qualified or has an authorized skip.
EV89-06 (NotRun). Given Crash a consumer after effect commit and before checkpoint; redeliver the same event. Expected: Resolve stable effect key, advance checkpoint once and do not apply the business effect twice. Changed digest is quarantined.
EV89-07 (NotRun). Given Two workers race to advance the same checkpoint revision and one worker is fenced. Expected: At most the current qualified compare-and-set wins. Older worker does not advance or rewrite checkpoint.
EV89-08 (NotRun). Given Replay a historical payroll event into a rebuilt projection and remove one source segment. Expected: No payment, email or ledger write is emitted. Missing coverage remains visible and cutover fails.
EV89-09 (NotRun). Given Receive a network timeout after handing off a webhook to a receiver without safe original-key retry. Expected: Preserve original attempt as uncertain. Record eligible reconciliation rather than a second network send.
EV89-10 (NotRun). Given Receipts are legacy HTTP 302, HTTP 202 without business proof, then a verifiable receipt for a separate delivery. Expected: Legacy classification remains readable. 302 is not qualified acceptance; 202 proves transport acceptance only; verified processing qualifies only its matching delivery.
EV89-11 (NotRun). Given Two planners prepare the same scoped delivery and a retry races a manual generation request. Expected: One logical original, separate physical attempts, and a new linked generation only after authorized redelivery validates.
EV89-12 (NotRun). Given A strict destination lacks acknowledgment for event 33; event 34 arrives. Expected: Keep 34 blocked for that scope; a separate eligible destination proceeds; authorized skip needs durable evidence.
EV89-13 (NotRun). Given Operator asks to redeliver an exhausted original after the destination is revoked. Expected: Do not transmit. Retain original and denial evidence without copying its protected payload to diagnostic output.
EV89-14 (NotRun). Given Process exits after send and before persisting status, then stale worker reports success after takeover. Expected: Original key remains unresolved until valid proof. Stale worker cannot mark delivered; owner proof can reconcile it under current authority.
EV89-15 (NotRun). Given Device reconnects with local transport acknowledgment and no owner commit proof. Expected: Keep offline operation provisional and require owner evidence before handling financial effects.
EV89-16 (NotRun). Given Fresh deployment shadows old socket and webhook paths for the same event. Expected: One live legacy dispatch only. Shadow collects classified evidence but performs no external send and changes no production cursor.


---

[Original pinned companion retained verbatim above.]


---

## Revision 40: durable publication and subscriptions

**Envelope.** Require schema version, scope, immutable event ID, owner effect identity or a tagged notification-only source, stream sequence, versioned restricted classification, occurrence/recorded times, payload digest and replay pointers. Authoritative owner writes effect and outbox reference atomically; publish release resumes using original outbox identity. Do not emit an invented domain event for a queued or declined command. Authorization and disclosure apply independently to each destination. A scope label in the payload must match the verified envelope, never override it.

**Delivery.** Keep independent transport attempted/accepted, consumer applied and user seen records. Consumer persists inbox key (consumer, scoped event identity, digest) atomically with local projection, then ACKs. Exact duplicate is replay; changed digest on same key is quarantined without dispatch. Keep ordering per declared stream, not global; gaps return resumable status or request snapshot if history expired. Broker/socket delivery may accelerate but never establishes exactly-once external effects. On reconnect, revalidate scope/session generation and replay from authorized cursor; return a redacted resync-required response on gaps, and do not show counts revealing other recipients. At outbound boundary enforce current permission and approved destination; maintain independent attempts and don't release payload on invalid scope or capability.

**Alerts and inboxes.** Deduplicate alert by occurrence and rule revision. Overrides must be explicit, authorized, and appended with reason. Recipients resolve at delivery cut under current access and preferences; freeze qualifying identities for retry but recheck permission before every delivery attempt. A committed inbox record is not external delivery or seen evidence. Do not hold store locks while waiting for broker or network. Size and backlog budgets defer with checkpoint; durable retention and safe redelivery policy must outlast scheduled retries with explicit expiry outcome. RQ11–RQ16 are unrun design fixtures.

## Rev156: Events file-level implementation readiness

The pinned map contains 1,081 Rust paths. This overlay adds the remaining 961 colocated contracts and preserves original source and design content. [Acceptance and compatibility](EVENTS-ACCEPTANCE-156.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
