**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — COMPREHENSIVE WEBHOOKS DESIGN

Target: `rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md` Package: `vimbai_webhooks` Architectural layer: Platform Target design readiness: D4 Implementation strategy: Expand the existing crate, preserve compatible interfaces and eliminate architectural duplication.

The webhook crate shall become Vimbai's authoritative infrastructure for managing webhook subscriptions, preparing authorised external event notifications, tracking delivery attempts and recovering interrupted deliveries.

It shall support independent Books, organisations, offline devices, self-hosted installations, distributed infrastructure and federated deployments.

Its fundamental responsibility shall be external event delivery—not financial processing, business automation, authentication, security policy evaluation or internal event publication.

### 1\. Repository baseline

The repository has been rechecked against the preceding complete source inspection. The commit and all three file hashes remain unchanged.

Verified commit:

```text
8076d64935d0922443d74b5d23f324967b82d177
```

[Actual Vimbai webhooks crate](https://github.com/Benwellonedge28/Vimbai/tree/8076d64935d0922443d74b5d23f324967b82d177/rust/crates/platform/webhooks)

### 1.1 Existing structure

```text
rust/crates/platform/webhooks/
├── Cargo.toml
└── src/
    ├── lib.rs
    └── webhooks.rs
```

### 1.2 Existing manifest

```toml
[package]
name = "vimbai_webhooks"
version = "0.3.0"
edition = "2021"
description = "Webhook service: the endpoints a Book subscribes, the events dispatched to them and how each delivery went."
license = "Proprietary"

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { package = "vimbai_store", path = "../../adapters/database" }
hmac = "0.12"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sha2 = "0.10"
```

### 1.3 Existing authoritative records

```text
WebhookEndpoint
OWNS_WEBHOOK_ENDPOINT

WebhookDelivery
OWNS_WEBHOOK_DELIVERY
```

These persistent identifiers must remain compatible unless an explicitly approved migration replaces them.

### 1.4 Existing public interfaces

| Interface           | Current responsibility              |
| ------------------- | ----------------------------------- |
| Sender              | Abstract external request transport |
| NoSender            | Report unavailable transport        |
| signature()         | HMAC-SHA256 signature generation    |
| register_endpoint() | Endpoint registration               |
| endpoints_of()      | Endpoint listing                    |
| dispatch_event()    | Synchronous event dispatch          |
| deliveries_of()     | Delivery history                    |
| delivery_totals()   | Delivery status aggregation         |

The existing network-independent `Sender` abstraction shall be retained and strengthened.

### 2\. Important architectural discovery — existing duplication with platform events

The neighbouring `platform/events/` crate was also inspected at the same commit.

[Actual platform events crate](https://github.com/Benwellonedge28/Vimbai/tree/8076d64935d0922443d74b5d23f324967b82d177/rust/crates/platform/events)

Its existing structure is:

```text
platform/events/
├── Cargo.toml
├── PLATFORM-EVENTS-DESIGN.md
└── src/
    ├── broker.rs
    ├── events.rs
    ├── lib.rs
    ├── realtime.rs
    └── sockets.rs
```

The source explicitly imports:

```rust
use vimbai_webhooks::webhooks::{signature, Sender};
```

This establishes an existing dependency from events to webhooks.

However, `events.rs` also maintains:

```text
BusEvent
BusSubscription
BusDelivery
```

It already implements subscriber fan-out, external URL delivery attempts and signed messages.

Consequently, there is an existing overlap between:

```text
platform/events/
    BusSubscription
    BusDelivery

platform/webhooks/
    WebhookEndpoint
    WebhookDelivery
```

### 2.1 Mandatory ownership reconciliation

The expanded architecture must distinguish internal event subscriptions from external webhook subscriptions.

| Capability                                | Authoritative owner |
| ----------------------------------------- | ------------------- |
| Event identity and publication            | Events              |
| Event catalogue                           | Events              |
| Internal subscriptions                    | Events              |
| WebSocket connections                     | Events              |
| Broker distribution                       | Events              |
| External HTTP subscriptions               | Webhooks            |
| External endpoint registration            | Webhooks            |
| External delivery attempts                | Webhooks            |
| Webhook-specific signature envelope       | Webhooks            |
| Cryptographic primitives and key policies | Security            |
| Network execution                         | Transport adapter   |
| Cross-component coordination              | Application         |

Existing external URL subscription functionality in events must be reconciled with webhooks rather than independently expanded.

A circular dependency between the two crates must not be introduced.

The preferred direction is to expose event-consumption contracts through existing approved contract boundaries and coordinate publication and external delivery through application orchestration.

The final dependency direction requires reconciliation with `PLATFORM-EVENTS-DESIGN.md`, the complete events implementation and repository governance.

### 3\. Purpose and strategic objectives

The webhook crate shall enable Vimbai to communicate authorised changes to external applications, institutions, services and independently operated Vimbai installations.

It shall support:

* Reliable external event delivery.

* Durable subscription management.

* Authorised event filtering and payload disclosure.

* Verifiable message authenticity.

* Configurable delivery policies.

* Offline delivery preparation.

* Automatic retry and recovery.

* Delivery history and independent verification.

* Distributed execution and concurrency.

* Tenant and Book isolation.

* Sovereign and federated deployments.

* Resource-aware operation.

* Versioned interoperability.

* Backward compatibility and controlled migration.

* Independent endpoint failure isolation.

Adding a new Book type, business domain, event type or external integration shall not require rewriting the webhook engine.

### 4\. Architectural ownership

| Component               | Authoritative responsibility                              |
| ----------------------- | --------------------------------------------------------- |
| platform/webhooks       | External webhook subscriptions and delivery lifecycle     |
| platform/events         | Authoritative event publication and internal distribution |
| platform/integrations   | External connectors and system integration                |
| platform/notifications  | Human-facing notification delivery                        |
| platform/alerts         | Alert semantics and lifecycle                             |
| platform/identity       | Authentication and authenticated principals               |
| domains/identity        | Legal and economic identities                             |
| platform/access-control | RBAC and ABAC                                             |
| platform/tenancy        | Institutional boundaries and memberships                  |
| platform/books          | Proposed Book infrastructure and encrypted containers     |
| platform/documents      | Document management                                       |
| platform/admin          | Administrative operations                                 |
| platform/cache          | Caching infrastructure                                    |
| platform/offline-sync   | Replication and synchronisation                           |
| domains/security        | Security policies, protection, cryptography and evidence  |
| domains/compliance      | Regulatory obligations                                    |
| domains/audit           | Audit assessment and assurance                            |
| domains/automation      | Business automation                                       |
| domains/workflow        | Business workflow semantics                               |
| domains/accounting      | Accounting semantics                                      |
| kernel/ledger-core      | Authoritative financial recording                         |
| kernel/ledger-services  | Ledger service and read operations                        |
| adapters/database       | Persistence and transactional mechanisms                  |
| adapters/gateway        | External API interfaces                                   |
| adapters/wire           | Applicable wire representation                            |
| application             | Cross-component orchestration                             |
| common                  | Shared foundational primitives                            |

### 4.1 Prohibited duplication

Webhooks shall not implement its own:

* Financial ledger or accounting engine.

* General-purpose event broker.

* Authentication or permission engine.

* Security policy engine or cryptographic library.

* General-purpose scheduler.

* Database engine.

* Synchronisation protocol.

* Business workflow engine.

* External connector framework.

* General-purpose notification engine.

* Book encryption or container format.

* Financial calculation engine.

Webhook-specific delivery semantics remain its responsibility even when execution mechanisms are supplied by other components.

### 5\. Overall architecture

Authoritative Vimbai domains and kernel

Financial and non-financial operations

Platform Events

Committed events · Identity · Provenance · Publication

Application orchestration

Authoritative event and security bindings

### Platform Webhooks

Endpoint and subscription resolution

Authorised filtering and payload projection

Durable delivery preparation

Signing and destination validation

Delivery claims and execution

Acknowledgement, retries and reconciliation

Transport adapter

HTTP · TLS · Controlled network execution

External applications

Independent institutions

Federated Vimbai installations

Financial operations shall not wait for external webhook acknowledgement.

A failed webhook must not reverse, invalidate or duplicate a successfully committed ledger transaction.

The authoritative event must remain recoverable even when external delivery is unavailable.

### 6\. Complete proposed directory structure

```text
rust/crates/platform/webhooks/
│
├── AGENTS.md
├── Cargo.toml
├── README.md
├── WEBHOOKS-DESIGN.md
├── WEBHOOKS-CONTRACT.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── webhooks.rs
│   │
│   ├── foundation/
│   ├── contracts/
│   ├── endpoints/
│   ├── subscriptions/
│   ├── event_binding/
│   ├── filtering/
│   ├── envelopes/
│   ├── payloads/
│   ├── schemas/
│   ├── destinations/
│   ├── verification/
│   ├── authentication/
│   ├── signing/
│   ├── dispatch/
│   ├── delivery/
│   ├── scheduling/
│   ├── retry/
│   ├── acknowledgement/
│   ├── idempotency/
│   ├── ordering/
│   ├── dead_letter/
│   ├── redelivery/
│   ├── transport/
│   ├── batching/
│   ├── backpressure/
│   ├── concurrency/
│   ├── persistence/
│   ├── offline_delivery/
│   ├── federation/
│   ├── tenancy/
│   ├── lifecycle/
│   ├── reconciliation/
│   ├── recovery/
│   ├── retention/
│   ├── observability/
│   ├── configuration/
│   ├── resources/
│   ├── integration/
│   ├── migration/
│   ├── compatibility/
│   ├── diagnostics/
│   └── errors/
│
├── catalog/
│   ├── delivery_profiles/
│   ├── signature_profiles/
│   ├── retry_profiles/
│   ├── acknowledgement_profiles/
│   ├── transport_profiles/
│   └── migrations/
│
├── contracts/
│   ├── schemas/
│   ├── state_machines/
│   ├── requirements/
│   └── compatibility/
│
├── specifications/
├── docs/
├── tests/
├── benches/
├── fixtures/
└── examples/
```

This is the proposed logical structure. A directory or file shall only be created when it has a distinct implementation responsibility. Shared functionality must be consolidated rather than repeated across modules.

### 7\. Existing source expansion

### 7.1 `src/lib.rs`

The crate entry point shall preserve:

```rust
#![forbid(unsafe_code)]
```

It shall define supported public exports, module visibility and stable interfaces.

Unchecked persistence operations, signing secrets and unauthorised dispatch mechanisms must not become unrestricted public interfaces.

### 7.2 `src/webhooks.rs`

The existing file shall become a compatibility facade for existing consumers.

| Existing interface  | Target implementation                |
| ------------------- | ------------------------------------ |
| Sender              | transport/                           |
| NoSender            | transport/legacy_sender.rs           |
| signature()         | signing/legacy_signature.rs          |
| register_endpoint() | endpoints/registration/              |
| endpoints_of()      | endpoints/queries/                   |
| dispatch_event()    | dispatch/                            |
| deliveries_of()     | delivery/queries/                    |
| delivery_totals()   | delivery/queries/delivery_summary.rs |

The legacy dispatch interface must not remain an unrestricted means of fabricating authoritative events.

Compatibility shall be preserved where safe, with explicit migration for unsafe historical behaviour.

### 8\. Foundation

```text
src/foundation/
├── mod.rs
├── endpoint_reference.rs
├── subscription_reference.rs
├── delivery_reference.rs
├── attempt_reference.rs
├── event_reference.rs
├── destination_reference.rs
├── revision.rs
├── validity.rs
├── correlation_reference.rs
├── invariants.rs
└── validation.rs
```

| File                      | Responsibility                              |
| ------------------------- | ------------------------------------------- |
| endpoint_reference.rs     | Typed endpoint identity                     |
| subscription_reference.rs | Stable subscription identity                |
| delivery_reference.rs     | Stable logical delivery identity            |
| attempt_reference.rs      | Individual transmission attempt identity    |
| event_reference.rs        | Reference to authoritative published events |
| destination_reference.rs  | Verified destination reference              |
| revision.rs               | Webhook configuration revision semantics    |
| validity.rs               | Applicable validity intervals               |
| correlation_reference.rs  | Cross-operation traceability                |
| invariants.rs             | Fundamental webhook guarantees              |
| validation.rs             | Shared webhook-specific validation          |

Common identifiers, clocks, digests and serialisation primitives shall be reused rather than recreated.

### 9\. Internal contracts

```text
src/contracts/
├── mod.rs
├── endpoint_contract.rs
├── subscription_contract.rs
├── event_consumption_contract.rs
├── dispatch_contract.rs
├── delivery_contract.rs
├── transport_contract.rs
├── signing_contract.rs
├── acknowledgement_contract.rs
├── persistence_contract.rs
├── recovery_contract.rs
└── compatibility_contract.rs
```

These modules shall define typed interfaces, preconditions, postconditions, outcomes and required guarantees.

Published wire contracts shall remain within their existing authoritative repository locations.

### 10\. Endpoint infrastructure

```text
src/endpoints/
├── mod.rs
├── endpoint.rs
├── endpoint_descriptor.rs
├── endpoint_registry.rs
├── endpoint_status.rs
├── endpoint_revision.rs
├── endpoint_configuration.rs
│
├── registration/
│   ├── mod.rs
│   ├── registration_request.rs
│   ├── registration_validation.rs
│   ├── registration_plan.rs
│   └── registration_result.rs
│
├── operations/
│   ├── mod.rs
│   ├── update.rs
│   ├── activate.rs
│   ├── suspend.rs
│   ├── reactivate.rs
│   ├── revoke.rs
│   └── retire.rs
│
├── validation/
│   ├── mod.rs
│   ├── scope_validation.rs
│   ├── configuration_validation.rs
│   ├── destination_binding.rs
│   └── authority_validation.rs
│
└── queries/
    ├── mod.rs
    ├── endpoint_lookup.rs
    ├── endpoint_listing.rs
    ├── endpoint_projection.rs
    └── endpoint_history.rs
```

### 10.1 Endpoint data model

| Field                  | Meaning                                            |
| ---------------------- | -------------------------------------------------- |
| Endpoint ID            | Stable endpoint identity                           |
| Scope reference        | Authoritative Book or permitted organisation scope |
| Destination reference  | Verified external destination                      |
| Status                 | Current lifecycle state                            |
| Configuration revision | Version of endpoint settings                       |
| Authentication profile | Applicable authentication method                   |
| Credential reference   | Protected external credential reference            |
| Signing profile        | Applicable signature contract                      |
| Verification reference | Destination verification evidence                  |
| Created time           | Authoritative creation time                        |
| Updated time           | Authoritative revision time                        |
| Authority reference    | Authorised configuring principal                   |

Secrets shall not be stored directly in ordinary endpoint record payloads.

### 10.2 Endpoint lifecycle

Endpoint activation requires applicable verification and authorisation. Destination changes may require reverification.

Revoked endpoints shall not silently become active through configuration updates or backup restoration.

### 11\. Subscription infrastructure

```text
src/subscriptions/
├── mod.rs
├── subscription.rs
├── subscription_registry.rs
├── subscription_scope.rs
├── subscription_status.rs
├── subscription_revision.rs
├── event_selector.rs
├── delivery_preferences.rs
│
├── registration/
│   ├── mod.rs
│   ├── subscription_request.rs
│   ├── subscription_validation.rs
│   └── subscription_creation.rs
│
├── matching/
│   ├── mod.rs
│   ├── subscription_resolution.rs
│   ├── subscription_matching.rs
│   └── matching_result.rs
│
├── operations/
│   ├── mod.rs
│   ├── update.rs
│   ├── activate.rs
│   ├── suspend.rs
│   └── revoke.rs
│
└── queries/
    ├── mod.rs
    ├── subscription_lookup.rs
    ├── subscription_listing.rs
    └── subscription_history.rs
```

A subscription shall identify:

```text
Subscription identity
Endpoint reference
Authoritative scope
Event selectors
Resource selectors
Payload projection profile
Schema version preferences
Delivery policy reference
Ordering preference
Batching preference
Lifecycle status
Configuration revision
Authority reference
```

An endpoint may hold multiple subscriptions where authorised.

Subscription creation shall not grant access to the underlying event data automatically.

### 12\. Authoritative event binding

```text
src/event_binding/
├── mod.rs
├── event_descriptor.rs
├── event_type_reference.rs
├── event_catalog_binding.rs
├── event_version_binding.rs
├── committed_event_binding.rs
├── event_provenance.rs
├── event_validation.rs
├── event_checkpoint.rs
├── event_consumption.rs
└── consumption_result.rs
```

Webhooks shall consume authoritative events rather than maintain a competing event catalogue.

### 12.1 Existing verified event catalogue

The inspected `platform/events/src/events.rs` currently defines 36 event types.

Examples of actual existing identifiers include:

```text
accounting.journal_entry.created
accounting.journal_entry.updated
accounting.journal_entry.posted
accounting.journal_entry.reversed
accounting.trial_balance.generated

finance.budget.created
finance.budget.updated
finance.budget.variance_alert

banking.transaction.created
banking.transaction.reconciled
banking.statement.imported

workflow.approval.requested
workflow.approval.completed
workflow.approval.rejected

integration.pos.sync_completed
integration.bank_feed.received
integration.inventory.updated

multimodal.document.processed
multimodal.voice.transcript_complete

book.resource.created
book.resource.updated
book.resource.deleted

system.data_sync.completed
npo.donation.received
audit.event.recorded
```

These are verified existing event names, not invented examples.

Webhooks shall not maintain a second copy of the fixed event-type array.

The future dynamic event registry belongs to platform events.

### 12.2 Event correctness

An event describing a successful ledger posting shall only become eligible for external delivery after the authoritative posting has committed.

A request containing an event name and arbitrary JSON shall not be sufficient proof that the event occurred.

Test events must be explicitly distinguished from production events.

### 13\. Event filtering

```text
src/filtering/
├── mod.rs
├── filter_definition.rs
├── filter_reference.rs
├── filter_validation.rs
├── filter_compilation.rs
│
├── selectors/
│   ├── mod.rs
│   ├── event_selector.rs
│   ├── resource_selector.rs
│   ├── scope_selector.rs
│   └── version_selector.rs
│
└── evaluation/
    ├── mod.rs
    ├── filter_context.rs
    ├── filter_evaluation.rs
    └── filter_result.rs
```

Filtering shall support applicable event types, resource references, scope, schema versions and authorised event attributes.

Generic expression engines and ABAC operators shall be reused where appropriate.

Filtering shall never expand the recipient's disclosure permissions.

### 14\. Webhook envelopes

```text
src/envelopes/
├── mod.rs
├── webhook_envelope.rs
├── envelope_version.rs
├── envelope_metadata.rs
├── envelope_builder.rs
├── envelope_serialisation.rs
├── envelope_validation.rs
│
├── metadata/
│   ├── mod.rs
│   ├── event_binding.rs
│   ├── delivery_binding.rs
│   ├── correlation_binding.rs
│   ├── causation_binding.rs
│   └── sequence_binding.rs
│
└── profiles/
    ├── mod.rs
    ├── versioned_envelope.rs
    └── legacy_envelope.rs
```

An illustrative proposed envelope:

```json
{
  "spec_version": "1.0",
  "event_id": "evt_example",
  "delivery_id": "dlv_example",
  "event_type": "accounting.journal_entry.posted",
  "schema_version": "1.0",
  "occurred_at": "2026-12-07T12:00:00Z",
  "data": {
    "journal_entry_id": "JE-001",
    "status": "posted"
  }
}
```

The envelope shall not unnecessarily disclose tenant identifiers, personal information or internal infrastructure details.

A stable logical delivery identifier must survive automatic retries.

### 15\. Payload infrastructure

```text
src/payloads/
├── mod.rs
├── payload_reference.rs
├── payload_descriptor.rs
├── payload_projection.rs
├── payload_serialisation.rs
├── payload_digest.rs
├── payload_validation.rs
│
├── projection/
│   ├── mod.rs
│   ├── projection_profile.rs
│   ├── field_selection.rs
│   ├── resource_reference_projection.rs
│   └── projection_result.rs
│
├── disclosure/
│   ├── mod.rs
│   ├── disclosure_binding.rs
│   ├── redaction_binding.rs
│   ├── minimisation.rs
│   └── disclosure_validation.rs
│
└── storage/
    ├── mod.rs
    ├── immutable_payload_reference.rs
    ├── payload_retention_binding.rs
    └── payload_retrieval.rs
```

### 15.1 Payload disclosure

A webhook recipient shall receive only information necessary for its authorised purpose.

Payloads may contain references instead of complete financial or personal records.

Sensitive document content, identity evidence, payroll records and financial statements require applicable disclosure authority.

### 15.2 Financial correctness

Where monetary values are included:

* Reuse Vimbai's authoritative money representation.

* Preserve applicable currency and precision.

* Do not use binary floating-point arithmetic for monetary calculations.

* Do not independently round or recalculate amounts.

* Preserve applicable authoritative record references.

Webhooks shall not perform accounting calculations.

### 15.3 Retry consistency

Retries shall preserve the original authorised payload representation where still permitted.

If disclosure authority changes, delivery must be suspended, cancelled or explicitly regenerated under an approved policy rather than silently transmitting prohibited information.

### 16\. Schema compatibility

```text
src/schemas/
├── mod.rs
├── schema_reference.rs
├── schema_version.rs
├── event_schema_binding.rs
├── envelope_schema.rs
├── schema_resolution.rs
├── compatibility_validation.rs
└── unsupported_schema.rs
```

Event payload schemas remain authoritative in their owning components and event contracts.

Webhooks owns only webhook-specific envelope and delivery representations.

Unknown or incompatible schema versions must not be silently interpreted as another version.

### 17\. Destination management

```text
src/destinations/
├── mod.rs
├── destination.rs
├── destination_descriptor.rs
├── destination_revision.rs
├── destination_validation.rs
│
├── addresses/
│   ├── mod.rs
│   ├── url_validation.rs
│   ├── scheme_validation.rs
│   ├── authority_validation.rs
│   └── address_policy_binding.rs
│
├── policies/
│   ├── mod.rs
│   ├── network_scope_binding.rs
│   ├── destination_policy_binding.rs
│   ├── redirect_requirements.rs
│   └── connection_validation.rs
│
└── changes/
    ├── mod.rs
    ├── destination_change.rs
    ├── reverification_requirement.rs
    └── destination_change_validation.rs
```

Destination validation must protect against:

| Threat                           | Required protection                      |
| -------------------------------- | ---------------------------------------- |
| Server-side request forgery      | Authorised destination policy            |
| DNS rebinding                    | Connection-time destination validation   |
| Unsafe redirects                 | Explicit redirect rules and revalidation |
| Internal network exposure        | Network scope restrictions               |
| Credential disclosure            | Protected credential handling            |
| Invalid TLS                      | Applicable certificate validation        |
| Unauthorised destination changes | Revision checks and reverification       |
| Excessive response sizes         | Bounded transport processing             |

Private network destinations may be valid for self-hosted installations, but must be explicitly authorised.

Network security enforcement belongs to the relevant security and transport infrastructure.

### 18\. Endpoint verification

```text
src/verification/
├── mod.rs
├── verification_reference.rs
├── verification_status.rs
├── verification_result.rs
├── verification_validity.rs
│
├── challenge/
│   ├── mod.rs
│   ├── endpoint_challenge.rs
│   ├── challenge_creation.rs
│   ├── challenge_response.rs
│   └── challenge_validation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── verification_activation.rs
    ├── verification_expiration.rs
    ├── verification_revocation.rs
    └── reverification.rs
```

Endpoint verification establishes that the destination can satisfy the configured verification procedure.

It does not independently establish legal ownership of the receiving organisation or authorise disclosure of Vimbai records.

### 19\. External authentication bindings

```text
src/authentication/
├── mod.rs
├── authentication_profile.rs
├── credential_reference.rs
├── authentication_binding.rs
├── authentication_validation.rs
│
├── profiles/
│   ├── mod.rs
│   ├── bearer_credential_binding.rs
│   ├── mutual_tls_binding.rs
│   ├── external_token_binding.rs
│   └── approved_credential_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── credential_rotation_binding.rs
    ├── credential_expiration.rs
    └── credential_revocation.rs
```

Webhooks shall consume approved external credentials.

It shall not implement an independent OAuth server, identity provider, password database or credential vault.

### 20\. Signing and authenticity

```text
src/signing/
├── mod.rs
├── signature_profile.rs
├── signature_input.rs
├── signature_headers.rs
├── signing_key_reference.rs
├── signing_provider_binding.rs
├── signature_validation.rs
│
├── profiles/
│   ├── mod.rs
│   ├── legacy_signature.rs
│   ├── versioned_hmac_binding.rs
│   └── asymmetric_signature_binding.rs
│
├── replay_protection/
│   ├── mod.rs
│   ├── timestamp_binding.rs
│   ├── delivery_identity_binding.rs
│   ├── validity_requirements.rs
│   └── receiver_verification_contract.rs
│
└── lifecycle/
    ├── mod.rs
    ├── key_rotation_binding.rs
    ├── signature_profile_migration.rs
    └── revoked_key_handling.rs
```

### 20.1 Existing signing implementation

The actual crate currently computes:

```text
HMAC-SHA256(secret, exact_body_bytes)
```

The result is sent using:

```text
X-Signature-256
```

This profile shall be retained for controlled compatibility.

### 20.2 Proposed versioned signing contract

A stronger profile should authenticate an unambiguous encoding of:

```text
Signature profile version
Event identity
Logical delivery identity
Attempt identity where applicable
Transmission timestamp
Applicable destination binding
Exact transmitted payload bytes
```

The encoding, algorithm and verification rules must be frozen in a reviewed protocol specification before implementation.

Cryptographic algorithms, key generation, key storage and rotation shall reuse security infrastructure.

### 20.3 Replay resistance

Receiving systems must be able to verify signatures, timestamps and delivery identifiers.

Vimbai cannot guarantee that an arbitrary external receiver implements replay protection correctly.

Unsigned delivery shall not be the default for protected production events.

### 21\. Dispatch infrastructure

```text
src/dispatch/
├── mod.rs
├── dispatch_request.rs
├── dispatch_plan.rs
├── dispatch_result.rs
├── dispatch_checkpoint.rs
│
├── preparation/
│   ├── mod.rs
│   ├── event_validation.rs
│   ├── subscription_resolution.rs
│   ├── authority_binding.rs
│   ├── payload_preparation.rs
│   └── delivery_preparation.rs
│
├── persistence/
│   ├── mod.rs
│   ├── durable_dispatch_intent.rs
│   ├── dispatch_transaction.rs
│   └── checkpoint_commit.rs
│
└── execution/
    ├── mod.rs
    ├── dispatch_activation.rs
    ├── worker_notification_binding.rs
    └── dispatch_completion.rs
```

### 21.1 Mandatory dispatch sequence

1

Authoritative operation commits

2

Recoverable event becomes available

3

Eligible subscriptions are resolved

4

Disclosure and security authority are validated

5

Immutable delivery intent is durably recorded

6

Worker claims the delivery

7

Destination and authority are revalidated

8

Request is signed and transmitted

9

Attempt outcome is durably recorded

10

Delivery is acknowledged, retried or reconciled

The authoritative event-to-delivery handoff must be recoverable.

Where a shared transaction is unavailable, the application must use durable coordination, stable event identity and reconciliation rather than claim cross-component atomicity.

### 22\. Delivery infrastructure

```text
src/delivery/
├── mod.rs
├── delivery.rs
├── delivery_descriptor.rs
├── delivery_registry.rs
├── delivery_status.rs
├── delivery_revision.rs
├── delivery_policy_reference.rs
│
├── attempts/
│   ├── mod.rs
│   ├── delivery_attempt.rs
│   ├── attempt_descriptor.rs
│   ├── attempt_preparation.rs
│   ├── attempt_result.rs
│   ├── attempt_history.rs
│   └── attempt_validation.rs
│
├── execution/
│   ├── mod.rs
│   ├── delivery_execution.rs
│   ├── execution_validation.rs
│   ├── transport_request_binding.rs
│   ├── response_classification.rs
│   └── delivery_completion.rs
│
├── transitions/
│   ├── mod.rs
│   ├── prepare.rs
│   ├── activate.rs
│   ├── begin_attempt.rs
│   ├── acknowledge.rs
│   ├── defer.rs
│   ├── suspend.rs
│   ├── cancel.rs
│   └── terminate.rs
│
└── queries/
    ├── mod.rs
    ├── delivery_lookup.rs
    ├── delivery_listing.rs
    ├── delivery_summary.rs
    └── delivery_history.rs
```

### 22.1 Delivery record

| Field                  | Meaning                                     |
| ---------------------- | ------------------------------------------- |
| Delivery ID            | Stable logical delivery identity            |
| Event reference        | Original authoritative event                |
| Subscription reference | Applicable subscription                     |
| Endpoint reference     | Applicable destination endpoint             |
| Configuration revision | Delivery configuration snapshot             |
| Payload reference      | Protected immutable payload                 |
| Payload digest         | Integrity evidence                          |
| Status                 | Current delivery lifecycle state            |
| Attempt count          | Derived or transactionally maintained count |
| Next eligible time     | Applicable retry eligibility                |
| Authority reference    | Disclosure and execution authority          |
| Creation time          | Authoritative preparation time              |

### 22.2 Attempt record

Each attempt shall maintain its own identity, delivery reference, execution authority, start time, outcome, response classification and relevant evidence.

Completed attempt evidence shall not be overwritten by subsequent attempts.

### 23\. Delivery lifecycle

Illustrative delivery state machine. Detailed transitions, including suspension and reconciliation outcomes, belong to the normative contract.

An uncertain delivery occurs when Vimbai cannot determine whether an external receiver accepted the request.

Such a delivery must not be falsely reported as either definitely delivered or definitely not received.

### 24\. Scheduling

```text
src/scheduling/
├── mod.rs
├── delivery_schedule.rs
├── scheduling_policy.rs
├── due_delivery.rs
├── eligibility_validation.rs
├── priority_binding.rs
├── scheduling_checkpoint.rs
├── fairness_requirements.rs
└── worker_binding.rs
```

Webhooks owns delivery eligibility and scheduling semantics.

Actual worker execution, timers, task management and process lifecycle shall reuse the existing runtime and worker infrastructure.

### 25\. Retry infrastructure

```text
src/retry/
├── mod.rs
├── retry_policy.rs
├── retry_profile.rs
├── retry_classification.rs
├── retry_schedule.rs
├── retry_validation.rs
│
├── timing/
│   ├── mod.rs
│   ├── backoff.rs
│   ├── jitter_binding.rs
│   ├── retry_after.rs
│   └── next_eligible_time.rs
│
└── exhaustion/
    ├── mod.rs
    ├── attempt_budget.rs
    ├── delivery_age_budget.rs
    ├── retry_exhaustion.rs
    └── dead_letter_binding.rs
```

Retry policies shall be configurable.

| Outcome             | Proposed default treatment                    |
| ------------------- | --------------------------------------------- |
| HTTP 2xx            | Transport acknowledgement                     |
| HTTP 3xx            | Apply explicit redirect policy                |
| HTTP 400            | Permanent failure unless policy permits retry |
| HTTP 401/403        | Authentication or authority failure           |
| HTTP 404/410        | Destination review or suspension              |
| HTTP 408            | Retry or reconcile                            |
| HTTP 429            | Respect applicable retry policy               |
| HTTP 5xx            | Retry where appropriate                       |
| Network timeout     | Uncertain outcome or retry                    |
| Invalid TLS         | Protective failure                            |
| Revoked endpoint    | Cancel or suspend                             |
| Resource exhaustion | Defer with backpressure                       |

Backoff shall use checked arithmetic and configurable budgets.

Retries must not continue indefinitely without an applicable policy.

### 26\. Acknowledgement infrastructure

```text
src/acknowledgement/
├── mod.rs
├── acknowledgement.rs
├── acknowledgement_profile.rs
├── acknowledgement_status.rs
├── acknowledgement_evidence.rs
├── response_validation.rs
├── response_projection.rs
└── acknowledgement_reconciliation.rs
```

The system must distinguish:

| State              | Meaning                                                        |
| ------------------ | -------------------------------------------------------------- |
| Transmitted        | Request transmission was attempted                             |
| Acknowledged       | Receiver returned the required response                        |
| Business processed | Independently verified business-level outcome, where supported |
| Uncertain          | Outcome cannot be established                                  |

A successful HTTP response does not prove that an external system correctly processed the underlying financial event.

### 27\. Idempotency

```text
src/idempotency/
├── mod.rs
├── deduplication_key.rs
├── duplicate_detection.rs
├── dispatch_idempotency.rs
├── delivery_uniqueness.rs
├── attempt_identity_binding.rs
├── redelivery_identity.rs
└── idempotency_validation.rs
```

A logical delivery shall be uniquely associated with its authoritative event, subscription and applicable delivery generation.

Automatic retries shall preserve the logical delivery identity while creating distinct attempt identities.

Manual redelivery shall retain the original event reference and record its relationship to the original delivery.

### 27.1 Delivery guarantees

Vimbai shall target durable at-least-once delivery attempts under applicable policies.

Exactly-once external business processing cannot be guaranteed across arbitrary networks and receivers.

External consumers should use stable delivery identifiers and idempotent processing.

### 28\. Ordering

```text
src/ordering/
├── mod.rs
├── ordering_scope.rs
├── ordering_policy.rs
├── sequence_reference.rs
├── sequence_checkpoint.rs
├── sequence_gap.rs
├── blocked_sequence.rs
└── ordering_validation.rs
```

Ordering may be supported per:

* Subscription.

* Authoritative event stream.

* Book.

* Applicable resource stream.

Global ordering across all Vimbai installations shall not be imposed.

Where strict ordering is requested, failure of an earlier delivery must produce an explicit blocked-sequence state or an authorised gap policy.

### 29\. Dead-letter infrastructure

```text
src/dead_letter/
├── mod.rs
├── dead_letter_record.rs
├── dead_letter_registry.rs
├── failure_classification.rs
├── dead_letter_creation.rs
├── dead_letter_lookup.rs
├── dead_letter_listing.rs
├── resolution_binding.rs
└── retention_binding.rs
```

Deliveries that exhaust their applicable retry policies shall remain inspectable subject to retention and disclosure requirements.

Dead-letter handling shall not duplicate a general-purpose message broker.

### 30\. Manual redelivery

```text
src/redelivery/
├── mod.rs
├── redelivery_request.rs
├── redelivery_validation.rs
├── redelivery_authorisation.rs
├── redelivery_plan.rs
├── redelivery_preparation.rs
├── redelivery_execution_binding.rs
└── redelivery_history.rs
```

Manual redelivery shall require current authority, valid destination configuration and applicable payload disclosure permission.

A historical delivery must not bypass a later revocation.

### 31\. Transport abstraction

```text
src/transport/
├── mod.rs
├── sender_contract.rs
├── transport_request.rs
├── transport_response.rs
├── transport_error.rs
├── transport_outcome.rs
│
├── requirements/
│   ├── mod.rs
│   ├── timeout_requirements.rs
│   ├── tls_requirements.rs
│   ├── connection_policy.rs
│   ├── redirect_policy.rs
│   ├── response_budget.rs
│   └── cancellation_binding.rs
│
└── compatibility/
    ├── mod.rs
    ├── legacy_sender.rs
    └── legacy_response_mapping.rs
```

The existing `Sender` interface shall be expanded to represent structured requests, responses, transport failures and uncertain outcomes.

Actual HTTP execution shall remain outside the webhook crate.

The transport adapter must support bounded request execution, certificate validation, destination revalidation and applicable cancellation.

### 32\. Batching

```text
src/batching/
├── mod.rs
├── batch_policy.rs
├── batch_reference.rs
├── batch_preparation.rs
├── batch_envelope.rs
├── batch_validation.rs
├── partial_acknowledgement.rs
└── batch_reconciliation.rs
```

Batching shall only occur where the endpoint supports an approved batch protocol.

Each event shall retain its identity.

A partial acknowledgement must not mark every event in the batch as successfully delivered.

Batch size shall adapt to configured endpoint and deployment resource budgets.

### 33\. Backpressure

```text
src/backpressure/
├── mod.rs
├── delivery_pressure.rs
├── endpoint_pressure.rs
├── tenant_pressure.rs
├── backlog_state.rs
├── admission_binding.rs
├── overload_behaviour.rs
├── fairness_binding.rs
└── pressure_recovery.rs
```

Backpressure shall prevent an unavailable external endpoint from consuming unrestricted storage, memory, bandwidth or worker capacity.

No event may be silently discarded merely to reduce queue depth.

If applicable resource limits are exhausted, the system shall report the condition and preserve recoverable authoritative event references where possible.

### 34\. Concurrency

```text
src/concurrency/
├── mod.rs
├── delivery_claim.rs
├── claim_validation.rs
├── lease_binding.rs
├── fencing_reference.rs
├── expected_revision.rs
├── revision_conflict.rs
├── concurrent_dispatch.rs
├── claim_expiration.rs
└── reconciliation.rs
```

| Concurrent operation            | Required guarantee                              |
| ------------------------------- | ----------------------------------------------- |
| Duplicate event consumption     | No unintended duplicate logical delivery        |
| Multiple worker claims          | Authoritative claim coordination                |
| Endpoint update during delivery | Defined configuration revision semantics        |
| Endpoint revocation             | Prevent subsequent unauthorised execution       |
| Worker termination              | Recoverable delivery state                      |
| Concurrent retries              | Stable delivery identity                        |
| Concurrent redelivery requests  | Idempotent authorised preparation               |
| Expired worker lease            | Stale completion cannot overwrite current state |

Database transaction and locking mechanisms shall remain in the database adapter.

Fencing protects internal state transitions but cannot retract a request already transmitted to an external receiver.

### 35\. Persistence contracts

```text
src/persistence/
├── mod.rs
├── endpoint_repository_contract.rs
├── subscription_repository_contract.rs
├── delivery_repository_contract.rs
├── attempt_repository_contract.rs
├── dead_letter_repository_contract.rs
├── checkpoint_repository_contract.rs
├── uniqueness_requirements.rs
├── transaction_requirements.rs
├── indexing_requirements.rs
├── pagination_requirements.rs
└── consistency_requirements.rs
```

The existing fixed 1,000-record scans shall be replaced with authoritative indexed queries and pagination.

The database adapter shall implement physical persistence.

Webhooks shall define the required uniqueness, atomicity, isolation and durability semantics.

### 36\. Offline delivery

```text
src/offline_delivery/
├── mod.rs
├── offline_delivery_state.rs
├── pending_delivery.rs
├── connectivity_binding.rs
├── local_authority_binding.rs
├── deferred_dispatch.rs
│
├── reconnection/
│   ├── mod.rs
│   ├── reconnect_validation.rs
│   ├── subscription_revalidation.rs
│   ├── destination_revalidation.rs
│   └── authority_revalidation.rs
│
└── reconciliation/
    ├── mod.rs
    ├── offline_delivery_conflict.rs
    ├── delivery_authority_resolution.rs
    └── offline_reconciliation.rs
```

Offline device

Financial operations and events remain locally available

Durable pending deliveries

Protected local records and checkpoints

Connectivity restored

Revalidate destination, subscription and disclosure authority

Authorised delivery resumes

Offline financial operations shall not depend on an external webhook server.

Disconnected devices cannot immediately learn of remote subscription revocation. Protected delivery must account for that limitation through applicable authority-freshness requirements.

### 37\. Federation

```text
src/federation/
├── mod.rs
├── deployment_reference.rs
├── federated_endpoint.rs
├── namespace_binding.rs
├── external_trust_binding.rs
├── federation_validation.rs
│
├── authority/
│   ├── mod.rs
│   ├── delivery_authority.rs
│   ├── authority_assignment_binding.rs
│   └── authority_conflict.rs
│
└── reconciliation/
    ├── mod.rs
    ├── federated_delivery_identity.rs
    ├── duplicate_delivery_resolution.rs
    └── federation_reconciliation.rs
```

Independent Vimbai deployments shall be able to exchange authorised event notifications without depending on central Vimbai infrastructure.

Federated event notifications shall not automatically grant membership, Book access or permission to modify the receiving installation.

Generic federation, identity and trust infrastructure must be reused.

### 38\. Tenancy integration

```text
src/tenancy/
├── mod.rs
├── tenant_context_binding.rs
├── book_scope_binding.rs
├── organisation_scope_binding.rs
├── subscription_scope_validation.rs
├── endpoint_scope_validation.rs
├── delivery_scope_validation.rs
└── isolation_requirements.rs
```

The existing `company_id` field shall be reconciled with authoritative tenancy and Book references.

Vimbai shall support all applicable Book types without introducing company-specific webhook logic.

An organisation-level subscription shall not automatically disclose every Book belonging to that organisation.

### 39\. Lifecycle coordination

```text
src/lifecycle/
├── mod.rs
├── lifecycle_requirements.rs
├── endpoint_lifecycle_binding.rs
├── subscription_lifecycle_binding.rs
├── delivery_lifecycle_binding.rs
├── revocation_propagation.rs
└── lifecycle_consistency.rs
```

This module shall coordinate invariants spanning endpoints, subscriptions and pending deliveries.

Individual state machines remain owned by their respective modules.

### 40\. Reconciliation

```text
src/reconciliation/
├── mod.rs
├── uncertain_delivery.rs
├── incomplete_attempt.rs
├── delivery_state_reconciliation.rs
├── event_checkpoint_reconciliation.rs
├── subscription_revision_reconciliation.rs
├── acknowledgement_reconciliation.rs
└── reconciliation_result.rs
```

Reconciliation shall address cases where:

* An event exists but its delivery intent was not created.

* A delivery was prepared but never scheduled.

* A worker terminated during transmission.

* An external receiver may have accepted a request.

* A response was received but could not be persisted.

* Multiple devices prepared equivalent deliveries.

* A subscription changed during an outstanding attempt.

Reconciliation must never modify the original authoritative financial event.

### 41\. Recovery

```text
src/recovery/
├── mod.rs
├── interrupted_dispatch.rs
├── abandoned_delivery_claim.rs
├── incomplete_delivery_preparation.rs
├── queue_recovery.rs
├── checkpoint_recovery.rs
├── recovery_plan.rs
├── recovery_execution_binding.rs
└── recovery_verification.rs
```

Recovery shall restore consistent webhook state without fabricating delivery success.

Generic disaster recovery, database restoration and security incident recovery shall remain in their authoritative components.

### 42\. Retention

```text
src/retention/
├── mod.rs
├── delivery_history.rs
├── attempt_history.rs
├── payload_retention_binding.rs
├── retention_policy_binding.rs
├── legal_hold_binding.rs
├── disposal_validation.rs
└── retention_evidence.rs
```

Webhook retention shall distinguish event references, delivery metadata, payload content, transport responses and security evidence.

Statutory retention periods and legal holds must reuse compliance and applicable data-governance infrastructure.

Signing secrets and unnecessary confidential response bodies shall not appear in delivery histories.

### 43\. Observability

```text
src/observability/
├── mod.rs
├── delivery_metrics.rs
├── endpoint_health.rs
├── queue_depth.rs
├── delivery_latency.rs
├── retry_metrics.rs
├── failure_metrics.rs
├── backlog_metrics.rs
├── uncertain_delivery_metrics.rs
├── tenant_projection.rs
└── telemetry_binding.rs
```

The crate shall expose webhook-specific operational measurements.

Generic telemetry collection, dashboards and infrastructure monitoring shall remain outside the crate.

Endpoint health shall reflect observed evidence rather than assume that an endpoint is operational.

### 44\. Configuration

```text
src/configuration/
├── mod.rs
├── webhook_configuration.rs
├── configuration_schema.rs
├── configuration_revision.rs
├── configuration_validation.rs
│
├── profiles/
│   ├── mod.rs
│   ├── delivery_profile.rs
│   ├── retry_profile.rs
│   ├── signature_profile_binding.rs
│   ├── acknowledgement_profile_binding.rs
│   └── transport_profile.rs
│
└── resolution/
    ├── mod.rs
    ├── effective_configuration.rs
    ├── configuration_precedence.rs
    └── admin_binding.rs
```

Configuration shall be versioned, validated and resource-aware.

Adding a new delivery profile should not require rewriting unrelated webhook modules.

Administrative configuration authority shall reuse platform admin, access-control and security.

### 45\. Resource management

```text
src/resources/
├── mod.rs
├── resource_context.rs
├── resource_budget_binding.rs
├── payload_budget.rs
├── response_budget.rs
├── concurrency_budget.rs
├── bandwidth_budget.rs
├── storage_budget.rs
├── retry_budget.rs
└── resource_exhaustion.rs
```

The crate shall scale according to deployment resources.

There shall be no arbitrary hardcoded maximum number of endpoints, subscriptions, deliveries or organisations.

Configurable safety budgets remain necessary to protect devices and servers from exhaustion.

### 46\. Integration boundaries

```text
src/integration/
├── mod.rs
│
├── events/
│   ├── mod.rs
│   ├── publication_binding.rs
│   ├── event_catalog_binding.rs
│   └── consumption_checkpoint_binding.rs
│
├── security/
│   ├── mod.rs
│   ├── disclosure_authority_binding.rs
│   ├── signing_provider_binding.rs
│   ├── credential_reference_binding.rs
│   ├── destination_policy_binding.rs
│   └── security_evidence_binding.rs
│
├── access_control/
│   ├── mod.rs
│   ├── permission_context.rs
│   └── operation_authority_binding.rs
│
├── platform_identity/
│   ├── mod.rs
│   └── principal_reference_binding.rs
│
├── tenancy/
├── books/
├── documents/
├── integrations/
├── admin/
├── compliance/
├── audit/
├── database/
├── offline_sync/
├── runtime/
├── worker/
└── application/
```

This tree represents logical integration boundaries, not permission to introduce direct dependencies on every listed crate.

Integration code shall reside in application or adapters where those components own orchestration.

Modules without distinct webhook responsibilities shall not be created.

### 46.1 Security integration limitation

The requested local `domains/security/SECURITY_CONTRACT.md` was checked and is absent from the inspected GitHub commit.

Its locally implemented capabilities shall be reused as directed, but exact Rust interfaces must be reconciled when the contract becomes available.

No competing security implementation shall be introduced to compensate for its current absence from GitHub.

### 47\. Encrypted Book integration

Webhooks shall integrate with the proposed Vimbai Book container formats without implementing those formats itself.

| Format     | Webhook integration                                         |
| ---------- | ----------------------------------------------------------- |
| .vbook     | Preserve authorised subscription configuration              |
| .vbooks    | Preserve independent Book boundaries                        |
| .vbackup   | Preserve applicable delivery state and checkpoints          |
| .vdelta    | Reconcile applicable subscription changes                   |
| .vdoc      | Support authorised document event references                |
| .vtemplate | Preserve generic integration templates without live secrets |

Importing or restoring a Book must not automatically activate historical external endpoints.

Restoration must account for duplicate deliveries, expired credentials, revoked subscriptions and changed deployment authority.

### 48\. Universal business document support

Webhooks shall support authorised events concerning every applicable document family without duplicating document management.

| Document family          | Illustrative webhook use                |
| ------------------------ | --------------------------------------- |
| Sales and commercial     | Invoice issued                          |
| Procurement              | Purchase order approved                 |
| Accounting and financial | Statement generated                     |
| Inventory and warehouse  | Goods received                          |
| HR and payroll           | Payroll completed                       |
| Legal and contracts      | Contract authorised                     |
| Governance               | Resolution approved                     |
| Tax and statutory        | Return prepared                         |
| Banking and treasury     | Reconciliation completed                |
| Assets and property      | Asset disposal recorded                 |
| Budgeting and planning   | Budget revision approved                |
| Manufacturing            | Production order completed              |
| Logistics and trade      | Shipment status changed                 |
| Insurance                | Claim status changed                    |
| Audit and compliance     | Assessment completed                    |
| Projects                 | Milestone completed                     |
| Government               | Authorised public-sector record changed |
| Community and nonprofit  | Donation recorded                       |
| Personal and household   | Authorised Book event                   |
| General administration   | Document revision authorised            |

These are proposed use cases. Actual event identifiers and schemas shall come from authoritative domain and platform event contracts.

### 49\. Migration

```text
src/migration/
├── mod.rs
├── legacy_endpoint.rs
├── legacy_subscription.rs
├── legacy_delivery.rs
├── legacy_company_scope.rs
├── legacy_signing_secret.rs
├── legacy_signature_profile.rs
├── legacy_event_dispatch.rs
├── legacy_response_status.rs
│
├── events_reconciliation/
│   ├── mod.rs
│   ├── bus_subscription_mapping.rs
│   ├── bus_delivery_mapping.rs
│   ├── external_subscription_migration.rs
│   └── duplicate_delivery_prevention.rs
│
└── execution/
    ├── mod.rs
    ├── migration_plan.rs
    ├── migration_checkpoint.rs
    ├── migration_validation.rs
    └── migration_reconciliation.rs
```

### 49.1 Existing implementation reconciliation

| Verified existing behaviour                | Required improvement                              |
| ------------------------------------------ | ------------------------------------------------- |
| WebhookEndpoint records                    | Preserve identity and migrate configuration       |
| WebhookDelivery records                    | Preserve historical evidence                      |
| BusSubscription external URL subscriptions | Reconcile with webhook ownership                  |
| BusDelivery external attempts              | Preserve history and consolidate future ownership |
| Network send before delivery recording     | Persist delivery intent first                     |
| Optional signing secret                    | Explicit approved authentication/signing profile  |
| Secret stored in record payload            | Protected credential reference                    |
| Body-only HMAC signature                   | Versioned signing contract                        |
| Caller-supplied event type                 | Authoritative event reference                     |
| Caller-supplied timestamp                  | Authoritative clock context                       |
| Fixed 1,000-record scan                    | Indexed pagination                                |
| Default listing limit of 50                | Configurable pagination default                   |
| HTTP status below 400 considered delivered | Explicit response classification                  |
| Single attempt                             | Durable retry semantics                           |
| company_id scope                           | Authoritative tenant and Book binding             |
| Full payload copied per delivery           | Protected immutable payload references            |
| Sequential synchronous fan-out             | Asynchronous bounded execution                    |

Migration shall preserve historical facts. Previously recorded outcomes must not be silently rewritten to appear compliant with newer delivery semantics.

### 50\. Compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_webhooks_exports.rs
├── legacy_endpoint_response.rs
├── legacy_delivery_response.rs
├── legacy_signature_headers.rs
├── legacy_sender_contract.rs
├── legacy_record_mapping.rs
├── contract_version.rs
└── deprecation.rs
```

Compatibility shall preserve supported external interfaces where safe.

Security and financial correctness take precedence over preserving unsafe historical behaviour.

### 51\. Diagnostics and errors

```text
src/diagnostics/
├── mod.rs
├── endpoint_diagnostics.rs
├── subscription_diagnostics.rs
├── delivery_diagnostics.rs
├── transport_diagnostics.rs
├── retry_diagnostics.rs
├── recovery_diagnostics.rs
├── isolation_diagnostics.rs
└── redacted_projection.rs

src/errors/
├── mod.rs
├── endpoint_error.rs
├── subscription_error.rs
├── event_binding_error.rs
├── destination_error.rs
├── signing_error.rs
├── dispatch_error.rs
├── delivery_error.rs
├── transport_error.rs
├── acknowledgement_error.rs
├── conflict_error.rs
├── resource_error.rs
└── compatibility_error.rs
```

Errors shall distinguish internal causes without exposing credentials, confidential payloads or unauthorised tenant information.

### 52\. Catalog architecture

```text
catalog/
├── delivery_profiles/
│   ├── schema.json
│   └── registry.json
├── signature_profiles/
│   ├── schema.json
│   └── registry.json
├── retry_profiles/
│   ├── schema.json
│   └── registry.json
├── acknowledgement_profiles/
│   ├── schema.json
│   └── registry.json
├── transport_profiles/
│   ├── schema.json
│   └── registry.json
└── migrations/
    ├── registry.json
    └── compatibility.json
```

Catalogs shall contain declarative webhook-specific definitions.

They must not duplicate the authoritative event catalogue, cryptographic algorithm registry, security policies or Book type registry.

### 53\. Mandatory invariants

| Requirement ID | Normative invariant                                                     |
| -------------- | ----------------------------------------------------------------------- |
| WH-INV-001     | Every production delivery references an authoritative event             |
| WH-INV-002     | Delivery intent is durable before transmission                          |
| WH-INV-003     | Logical delivery identity remains stable across retries                 |
| WH-INV-004     | Each transmission attempt has distinct identity                         |
| WH-INV-005     | Endpoint scope is authoritative                                         |
| WH-INV-006     | Subscription scope cannot exceed applicable authority                   |
| WH-INV-007     | Revoked endpoints cannot initiate new unauthorised deliveries           |
| WH-INV-008     | Payload disclosure requires applicable authority                        |
| WH-INV-009     | Signing secrets remain protected                                        |
| WH-INV-010     | Signatures authenticate the specified transmitted representation        |
| WH-INV-011     | Delivery failure cannot reverse a financial transaction                 |
| WH-INV-012     | External acknowledgement does not establish financial correctness       |
| WH-INV-013     | Historical attempt evidence remains traceable                           |
| WH-INV-014     | Duplicate event consumption cannot create unintended logical deliveries |
| WH-INV-015     | Uncertain outcomes remain explicitly distinguishable                    |
| WH-INV-016     | Recovery cannot fabricate delivery success                              |
| WH-INV-017     | Cross-tenant disclosure is prohibited without authority                 |
| WH-INV-018     | Destination changes require applicable validation                       |
| WH-INV-019     | Connection-time destination restrictions are enforced                   |
| WH-INV-020     | Retry execution respects applicable resource budgets                    |
| WH-INV-021     | Offline operation remains independent of webhook availability           |
| WH-INV-022     | Restored subscriptions do not automatically regain authority            |
| WH-INV-023     | Financial values preserve authoritative representation                  |
| WH-INV-024     | Unknown schema versions are explicitly handled                          |
| WH-INV-025     | Manual redelivery preserves original event provenance                   |
| WH-INV-026     | Concurrent claims preserve delivery state consistency                   |
| WH-INV-027     | Stale workers cannot overwrite current delivery state                   |
| WH-INV-028     | No arbitrary hardcoded scalability limits                               |
| WH-INV-029     | Webhook failures remain appropriately isolated                          |
| WH-INV-030     | Event and webhook ownership is not duplicated                           |
| WH-INV-031     | Protected payloads are not silently regenerated                         |
| WH-INV-032     | Test events remain distinguishable from production events               |
| WH-INV-033     | Independent deployments retain sovereignty                              |
| WH-INV-034     | No unauthorised redirect or credential forwarding                       |
| WH-INV-035     | Webhooks cannot override ledger invariants                              |

### 54\. Fundamental guarantees

| Characteristic   | Required guarantee                              |
| ---------------- | ----------------------------------------------- |
| Atomicity        | Consistent durable delivery preparation         |
| Consistency      | Valid subscription and delivery states          |
| Isolation        | Independent Book and tenant boundaries          |
| Durability       | Recoverable pending delivery state              |
| Immutability     | Protected completed attempt evidence            |
| Determinism      | Reproducible matching and payload preparation   |
| Idempotency      | Safe event consumption and retry preparation    |
| Traceability     | Event-to-delivery-to-attempt relationships      |
| Recoverability   | Interrupted execution reconciliation            |
| Authenticity     | Verifiable signed representations               |
| Confidentiality  | Authorised disclosure and protected credentials |
| Integrity        | Protected payload representation                |
| Resilience       | Failure isolation and controlled retry          |
| Concurrency      | Coordinated execution and revision validation   |
| Scalability      | Indexed resource-aware processing               |
| Interoperability | Versioned contracts                             |
| Extensibility    | Declarative profiles and event bindings         |
| Portability      | Independent deployment and restoration          |
| Sovereignty      | No mandatory central delivery service           |

### 55\. User experience integration

The user interface shall be implemented outside the webhook crate.

Webhooks shall provide authorised endpoint, subscription, delivery and operational projections.

### Webhooks

Illustrative Book integration dashboard

Acknowledged

### 12,485

Pending

### 18

Dead letter

### 3

Accounting integration

Journal entries · Statements

Active

Warehouse integration

Inventory updates

Active

External reporting

Authorised financial reports

Retry waiting

Illustrative data, not actual Vimbai delivery statistics.

Users should be able to register endpoints, verify destinations, select permitted events, configure delivery preferences, inspect delivery history, suspend subscriptions and request authorised redelivery.

These capabilities shall appear within their applicable Book or authorised organisation context.

### 56\. Complete documentation architecture

All documentation categories discussed for the other Vimbai crates shall be incorporated.

```text
rust/crates/platform/webhooks/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── WEBHOOKS-DESIGN.md
├── WEBHOOKS-CONTRACT.md
├── CHANGELOG.md
│
└── docs/
    ├── RESPONSIBILITY_BOUNDARIES.md
    ├── DEPENDENCY_CONTRACT.md
    ├── DATA_MODEL.md
    ├── INVARIANTS.md
    │
    ├── ENDPOINTS.md
    ├── ENDPOINT_LIFECYCLE.md
    ├── SUBSCRIPTIONS.md
    ├── SUBSCRIPTION_LIFECYCLE.md
    ├── EVENT_BINDING.md
    ├── EVENT_FILTERING.md
    ├── WEBHOOK_ENVELOPES.md
    ├── PAYLOAD_PROJECTION.md
    ├── SCHEMA_VERSIONING.md
    ├── DESTINATION_SECURITY.md
    ├── ENDPOINT_VERIFICATION.md
    ├── AUTHENTICATION.md
    ├── SIGNING.md
    ├── REPLAY_PROTECTION.md
    ├── DISPATCH.md
    ├── DELIVERY_MODEL.md
    ├── DELIVERY_LIFECYCLE.md
    ├── DELIVERY_ATTEMPTS.md
    ├── SCHEDULING.md
    ├── RETRY_POLICIES.md
    ├── ACKNOWLEDGEMENTS.md
    ├── IDEMPOTENCY.md
    ├── ORDERING.md
    ├── DEAD_LETTERS.md
    ├── REDELIVERY.md
    ├── TRANSPORT_CONTRACT.md
    ├── BATCHING.md
    ├── BACKPRESSURE.md
    ├── CONCURRENCY.md
    ├── PERSISTENCE.md
    │
    ├── EVENTS_INTEGRATION.md
    ├── EVENTS_OWNERSHIP_RECONCILIATION.md
    ├── SECURITY_INTEGRATION.md
    ├── ACCESS_CONTROL_INTEGRATION.md
    ├── PLATFORM_IDENTITY_INTEGRATION.md
    ├── TENANCY_INTEGRATION.md
    ├── BOOKS_INTEGRATION.md
    ├── DOCUMENTS_INTEGRATION.md
    ├── ADMIN_INTEGRATION.md
    ├── INTEGRATIONS_BOUNDARY.md
    ├── NOTIFICATIONS_BOUNDARY.md
    ├── AUTOMATION_BOUNDARY.md
    ├── WORKFLOW_BOUNDARY.md
    ├── COMPLIANCE_INTEGRATION.md
    ├── AUDIT_INTEGRATION.md
    ├── LEDGER_BOUNDARIES.md
    ├── APPLICATION_INTEGRATION.md
    ├── DATABASE_INTEGRATION.md
    ├── WORKER_INTEGRATION.md
    │
    ├── OFFLINE_INTEGRATION.md
    ├── FEDERATION.md
    ├── RECONCILIATION.md
    ├── RECOVERY.md
    ├── RETENTION.md
    ├── PORTABILITY.md
    ├── RESOURCE_MANAGEMENT.md
    ├── OBSERVABILITY.md
    ├── CONFIGURATION.md
    ├── MIGRATION.md
    ├── COMPATIBILITY.md
    ├── PERFORMANCE.md
    ├── VERIFICATION.md
    ├── IMPLEMENTATION_PLAN.md
    ├── READINESS.md
    │
    ├── architecture/
    ├── subsystems/
    ├── components/
    ├── operations/
    └── evidence/
```

These documents shall be created only where equivalent authoritative documentation does not already exist.

### 57\. Root document requirements

| Document             | Mandatory contents                                                                             |
| -------------------- | ---------------------------------------------------------------------------------------------- |
| AGENTS.md            | Engineering mandates, ownership, dependency rules, verification and completion gates           |
| Cargo.toml           | Existing package identity, justified dependencies, features and targets                        |
| README.md            | Purpose, capabilities, status, usage, limitations and documentation references                 |
| WEBHOOKS-DESIGN.md   | Master architecture, repository baseline, subsystem design and implementation direction        |
| WEBHOOKS-CONTRACT.md | Normative requirements, interfaces, invariants, state transitions, errors and freeze criteria  |
| CHANGELOG.md         | Design revisions, implementation changes, migrations, security fixes and compatibility changes |

### 58\. Specialised document requirements

### 58.1 Foundational documents

| Document                     | Required contents                                                   |
| ---------------------------- | ------------------------------------------------------------------- |
| RESPONSIBILITY_BOUNDARIES.md | Authoritative ownership and prohibited duplication                  |
| DEPENDENCY_CONTRACT.md       | Dependency directions, consumed interfaces and failure requirements |
| DATA_MODEL.md                | Records, fields, identity, uniqueness, validity and revisions       |
| INVARIANTS.md                | Stable requirement IDs and corresponding verification               |

### 58.2 Functional documents

| Document                  | Required contents                                     |
| ------------------------- | ----------------------------------------------------- |
| ENDPOINTS.md              | Endpoint records, configuration and management        |
| ENDPOINT_LIFECYCLE.md     | Registration, verification, activation and revocation |
| SUBSCRIPTIONS.md          | Event selectors, scopes and delivery preferences      |
| SUBSCRIPTION_LIFECYCLE.md | Valid subscription transitions                        |
| EVENT_BINDING.md          | Authoritative event references and consumption        |
| EVENT_FILTERING.md        | Selector semantics and evaluation                     |
| WEBHOOK_ENVELOPES.md      | Versioned message representation                      |
| PAYLOAD_PROJECTION.md     | Field selection, minimisation and disclosure          |
| SCHEMA_VERSIONING.md      | Schema resolution and compatibility                   |
| DESTINATION_SECURITY.md   | Destination validation and network restrictions       |
| ENDPOINT_VERIFICATION.md  | Challenges and reverification                         |
| AUTHENTICATION.md         | External credential bindings                          |
| SIGNING.md                | Signature profiles and provider integration           |
| REPLAY_PROTECTION.md      | Timestamp and delivery identity verification          |
| DISPATCH.md               | Durable event-to-delivery preparation                 |
| DELIVERY_MODEL.md         | Delivery records and authoritative references         |
| DELIVERY_LIFECYCLE.md     | Delivery states and valid transitions                 |
| DELIVERY_ATTEMPTS.md      | Attempt identity, outcomes and history                |
| SCHEDULING.md             | Delivery eligibility and worker bindings              |
| RETRY_POLICIES.md         | Failure classification, backoff and exhaustion        |
| ACKNOWLEDGEMENTS.md       | Response semantics and evidence                       |
| IDEMPOTENCY.md            | Stable identities and duplicate prevention            |
| ORDERING.md               | Stream ordering and gap handling                      |
| DEAD_LETTERS.md           | Exhausted delivery management                         |
| REDELIVERY.md             | Authorised manual redelivery                          |
| TRANSPORT_CONTRACT.md     | Network adapter interfaces and guarantees             |
| BATCHING.md               | Batch semantics and partial acknowledgement           |
| BACKPRESSURE.md           | Overload behaviour and fairness                       |
| CONCURRENCY.md            | Claims, leases, fencing and revision conflicts        |
| PERSISTENCE.md            | Transactional and indexing requirements               |

### 59\. Integration document requirements

| Document                           | Required contents                                                           |
| ---------------------------------- | --------------------------------------------------------------------------- |
| EVENTS_INTEGRATION.md              | Authoritative event consumption and checkpoint contracts                    |
| EVENTS_OWNERSHIP_RECONCILIATION.md | Migration of overlapping external subscriptions and delivery attempts       |
| SECURITY_INTEGRATION.md            | Existing security interfaces, signing, credentials, disclosure and evidence |
| ACCESS_CONTROL_INTEGRATION.md      | RBAC permissions and ABAC context                                           |
| PLATFORM_IDENTITY_INTEGRATION.md   | Authenticated principal references                                          |
| TENANCY_INTEGRATION.md             | Institutional and Book boundaries                                           |
| BOOKS_INTEGRATION.md               | Book lifecycle and encrypted container integration                          |
| DOCUMENTS_INTEGRATION.md           | Authorised document events and references                                   |
| ADMIN_INTEGRATION.md               | Administrative operation boundaries                                         |
| INTEGRATIONS_BOUNDARY.md           | Separation from connector infrastructure                                    |
| NOTIFICATIONS_BOUNDARY.md          | Separation from human-facing notifications                                  |
| AUTOMATION_BOUNDARY.md             | Separation from automated business actions                                  |
| WORKFLOW_BOUNDARY.md               | Separation from workflow coordination                                       |
| COMPLIANCE_INTEGRATION.md          | Regulatory disclosure and retention bindings                                |
| AUDIT_INTEGRATION.md               | Delivery evidence and audit consumption                                     |
| LEDGER_BOUNDARIES.md               | Financial correctness and non-duplication                                   |
| APPLICATION_INTEGRATION.md         | Cross-component orchestration                                               |
| DATABASE_INTEGRATION.md            | Persistence and isolation                                                   |
| WORKER_INTEGRATION.md              | Asynchronous execution and scheduling                                       |

### 60\. Operational document requirements

| Document               | Required contents                            |
| ---------------------- | -------------------------------------------- |
| OFFLINE_INTEGRATION.md | Deferred delivery and reconnect validation   |
| FEDERATION.md          | Independent deployment communication         |
| RECONCILIATION.md      | Uncertain outcomes and inconsistent states   |
| RECOVERY.md            | Interrupted execution recovery               |
| RETENTION.md           | History, payload retention and disposal      |
| PORTABILITY.md         | Export, import and restoration               |
| RESOURCE_MANAGEMENT.md | Configurable resource budgets                |
| OBSERVABILITY.md       | Metrics, diagnostics and protected telemetry |
| CONFIGURATION.md       | Profiles, precedence and validation          |
| MIGRATION.md           | Legacy records and ownership consolidation   |
| COMPATIBILITY.md       | Supported interfaces and deprecation         |
| PERFORMANCE.md         | Complexity, benchmarks and measured capacity |
| VERIFICATION.md        | Test specifications and acceptance evidence  |
| IMPLEMENTATION_PLAN.md | Dependency-first implementation sequence     |
| READINESS.md           | D0–D7 evidence, blockers and freeze status   |

### 61\. Protocol specifications

```text
specifications/
├── WEBHOOK-ENVELOPE-SPEC.md
├── SIGNATURE-PROTOCOL-SPEC.md
├── ENDPOINT-VERIFICATION-SPEC.md
├── DELIVERY-PROTOCOL-SPEC.md
├── ACKNOWLEDGEMENT-SPEC.md
├── RETRY-SEMANTICS-SPEC.md
├── IDEMPOTENCY-SPEC.md
├── ORDERING-SPEC.md
├── BATCH-DELIVERY-SPEC.md
├── OFFLINE-DELIVERY-SPEC.md
└── FEDERATED-DELIVERY-SPEC.md
```

Specifications shall define interoperable behaviour precisely enough for independent external developers to implement compatible receivers.

They shall include encoding rules, required fields, validation, error behaviour, compatibility and verification examples.

### 62\. Machine-readable contracts

```text
contracts/
├── schemas/
│   ├── endpoint.schema.json
│   ├── subscription.schema.json
│   ├── webhook-envelope.schema.json
│   ├── delivery.schema.json
│   ├── delivery-attempt.schema.json
│   ├── acknowledgement.schema.json
│   ├── retry-profile.schema.json
│   └── dead-letter.schema.json
│
├── state_machines/
│   ├── endpoint-lifecycle.json
│   ├── subscription-lifecycle.json
│   ├── delivery-lifecycle.json
│   └── attempt-lifecycle.json
│
├── requirements/
│   ├── invariants.json
│   ├── delivery-guarantees.json
│   ├── security-bindings.json
│   ├── isolation-requirements.json
│   └── acceptance-criteria.json
│
└── compatibility/
    ├── legacy-signature-profile.json
    ├── legacy-record-mappings.json
    ├── event-subscription-mappings.json
    └── supported-versions.json
```

Repository-wide published contracts must remain authoritative. A second independently maintained schema for the same interface is prohibited.

### 63\. Individual component documentation

Every approved source directory, subdirectory, nested directory and source file shall have an applicable design or implementation contract.

```text
docs/components/
├── LIB-CONTRACT.md
├── WEBHOOKS-LEGACY-CONTRACT.md
│
├── endpoints/
│   ├── DESIGN.md
│   ├── ENDPOINT-CONTRACT.md
│   ├── ENDPOINT-REGISTRY-CONTRACT.md
│   │
│   ├── registration/
│   │   ├── DESIGN.md
│   │   ├── REGISTRATION-REQUEST-CONTRACT.md
│   │   ├── REGISTRATION-VALIDATION-CONTRACT.md
│   │   └── REGISTRATION-RESULT-CONTRACT.md
│   │
│   └── operations/
│       ├── DESIGN.md
│       ├── ACTIVATE-CONTRACT.md
│       ├── SUSPEND-CONTRACT.md
│       └── REVOKE-CONTRACT.md
│
├── delivery/
│   ├── DESIGN.md
│   ├── DELIVERY-CONTRACT.md
│   │
│   ├── attempts/
│   │   ├── DESIGN.md
│   │   ├── DELIVERY-ATTEMPT-CONTRACT.md
│   │   ├── ATTEMPT-PREPARATION-CONTRACT.md
│   │   └── ATTEMPT-RESULT-CONTRACT.md
│   │
│   └── execution/
│       ├── DESIGN.md
│       ├── DELIVERY-EXECUTION-CONTRACT.md
│       └── DELIVERY-COMPLETION-CONTRACT.md
│
└── ...
```

The remaining component documentation shall mirror the complete approved source tree. Ellipses indicate the remaining modules, not approved placeholders.

### 63.1 Mandatory per-file contract

```text
FILE_PATH
COMPONENT_ID
PURPOSE
STATUS
AUTHORITATIVE_OWNERSHIP
SCOPE
NON_SCOPE
DEPENDENCIES
CONSUMERS
PUBLIC_INTERFACES
INPUTS
OUTPUTS
PRECONDITIONS
POSTCONDITIONS
INVARIANTS
ALGORITHMS
STATE_TRANSITIONS
PERSISTENCE
TRANSACTIONAL_REQUIREMENTS
CONCURRENCY
IDEMPOTENCY
DETERMINISM
SECURITY
PRIVACY
OFFLINE_BEHAVIOUR
RESOURCE_REQUIREMENTS
SCALABILITY
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
OBSERVABILITY
TEST_REQUIREMENTS
ACCEPTANCE_CRITERIA
FREEZE_CRITERIA
TRACEABILITY
```

Existing repository-mandated file headers and governance requirements shall take precedence where they prescribe additional requirements.

### 64\. Testing architecture

```text
tests/
├── unit/
├── integration/
├── conformance/
├── endpoints/
├── subscriptions/
├── event_binding/
├── event_ownership/
├── filtering/
├── envelopes/
├── payloads/
├── schemas/
├── destination_security/
├── endpoint_verification/
├── authentication/
├── signing/
├── replay_protection/
├── dispatch/
├── delivery/
├── attempts/
├── scheduling/
├── retry/
├── acknowledgement/
├── idempotency/
├── ordering/
├── dead_letter/
├── redelivery/
├── transport/
├── batching/
├── backpressure/
├── concurrency/
├── persistence/
├── atomicity/
├── tenancy/
├── isolation/
├── offline/
├── federation/
├── portability/
├── reconciliation/
├── fault_injection/
├── recovery/
├── retention/
├── migration/
├── compatibility/
├── property/
├── fuzz/
└── scale/
```

Existing embedded tests in `webhooks.rs` shall be preserved and strengthened.

Tests shall verify actual guarantees rather than merely the presence of files or successful compilation.

### 65\. Critical acceptance scenarios

| Scenario                                                    | Required outcome                                       |
| ----------------------------------------------------------- | ------------------------------------------------------ |
| Financial transaction commits while endpoint is unavailable | Financial transaction remains valid                    |
| Same event is consumed twice                                | No unintended duplicate logical delivery               |
| Process terminates before transmission                      | Pending delivery remains recoverable                   |
| Process terminates after external receipt                   | Uncertain outcome reconciled safely                    |
| Receiver returns HTTP 500                                   | Applicable retry policy applied                        |
| Receiver returns HTTP 429                                   | Applicable retry delay respected                       |
| Receiver returns HTTP 302                                   | Redirect policy enforced                               |
| Destination resolves to prohibited network                  | Transmission refused                                   |
| Destination changes after registration                      | Connection-time validation enforced                    |
| Endpoint secret is rotated                                  | Applicable signature profile remains verifiable        |
| Subscription is revoked                                     | New unauthorised attempts refused                      |
| Payload disclosure authority expires                        | Delivery suspended or cancelled                        |
| Two workers claim one delivery                              | Authoritative claim coordination                       |
| Worker lease expires                                        | Stale completion cannot overwrite current state        |
| Book is restored from backup                                | Historical endpoints remain subject to reactivation    |
| Device remains offline                                      | Financial operations continue                          |
| Multiple devices reconnect                                  | Duplicate logical delivery prevented where coordinated |
| One tenant generates excessive events                       | Unrelated tenants appropriately protected              |
| More than 1,000 endpoints exist                             | Correct indexed pagination                             |
| New event type is registered                                | No webhook engine rewrite required                     |
| Unsupported schema arrives                                  | Explicit compatibility outcome                         |
| Partial batch acknowledgement                               | Individual outcomes preserved                          |
| Receiver acknowledges without business processing           | Only acknowledgement is claimed                        |
| Legacy bus subscription is migrated                         | No unintended duplicate external dispatch              |
| Caller fabricates a financial event                         | Authoritative validation fails                         |
| User attempts cross-tenant subscription                     | Unauthorised access refused                            |
| Webhook attempts to modify ledger history                   | Operation prohibited                                   |

### 66\. Benchmarks

```text
benches/
├── endpoint_lookup.rs
├── endpoint_registration.rs
├── subscription_matching.rs
├── event_consumption.rs
├── payload_projection.rs
├── envelope_serialisation.rs
├── signing.rs
├── dispatch_preparation.rs
├── delivery_claim.rs
├── concurrent_dispatch.rs
├── retry_scheduling.rs
├── delivery_history.rs
├── batch_preparation.rs
├── tenant_isolation.rs
├── backpressure.rs
├── offline_reconciliation.rs
├── queue_recovery.rs
└── large_deployment.rs
```

Benchmarks shall measure latency, throughput, memory consumption, storage growth, queue depth, recovery time and endpoint failure isolation.

Production capacity shall not be claimed without measured evidence.

### 67\. Fixtures

```text
fixtures/
├── endpoints/
├── subscriptions/
├── events/
├── envelopes/
├── payloads/
├── signatures/
├── acknowledgements/
├── transport_responses/
├── delivery_records/
├── attempt_records/
├── retry_profiles/
├── dead_letters/
├── legacy_webhooks/
├── legacy_bus_subscriptions/
├── migration/
├── offline/
├── federation/
├── corrupted_records/
└── security/
```

Fixtures shall use synthetic information and non-production cryptographic test material.

### 68\. Examples

```text
examples/
├── register_endpoint.rs
├── verify_endpoint.rs
├── create_subscription.rs
├── consume_authoritative_event.rs
├── prepare_delivery.rs
├── inspect_delivery.rs
├── verify_webhook_signature.rs
├── configure_retry_policy.rs
├── suspend_endpoint.rs
├── request_redelivery.rs
├── reconcile_uncertain_delivery.rs
└── restore_pending_deliveries.rs
```

Examples shall use approved public interfaces and must not demonstrate bypassing security or authoritative event validation.

### 69\. Dependency-first implementation plan

1

Repository reconciliation

Read governance, complete events design, consumers, transport adapters and security contracts.

2

Ownership consolidation

Reconcile BusSubscription and BusDelivery external functionality with webhooks.

3

Foundation and contracts

Establish typed references, invariants and public interfaces.

4

Endpoint security

Implement destination validation, verification and lifecycle.

5

Subscription infrastructure

Implement authoritative scope, selectors and revisions.

6

Event integration

Establish recoverable consumption of authoritative events.

7

Payload and signing

Implement authorised projection and versioned signing bindings.

8

Durable dispatch

Record delivery intent before network execution.

9

Asynchronous execution

Integrate worker infrastructure and structured transport.

10

Delivery guarantees

Implement idempotency, claims, acknowledgement and retries.

11

Failure management

Implement dead letters, redelivery and uncertain outcome reconciliation.

12

Scalability

Implement indexed pagination, batching and backpressure.

13

Offline and federation

Establish deferred delivery and coordinated execution authority.

14

Portability and recovery

Integrate Book restoration, checkpoints and recovery.

15

Migration and compatibility

Preserve historical records and retire unsafe legacy behaviour.

16

Verification and readiness

Complete contracts, tests, benchmarks, evidence and D4 assessment.

Each implementation phase shall identify exact files, prerequisites, acceptance criteria, tests and required verification evidence.

No failing implementation shall be promoted as production-ready.

### 70\. Documentation traceability

Master webhook design

Normative requirement

Subsystem specification

Individual file contract

Rust implementation

Verification test

Execution evidence and repository commit

Readiness assessment

Every mandatory requirement shall be traceable to implementation and verification evidence.

Documentation volume alone does not establish D4 or production readiness.

### 71\. Production freeze criteria

### Production acceptance checklist

0/24 reviewed

Existing event/webhook ownership duplication reconciled

Authoritative event consumption verified

Durable delivery preparation verified

Stable delivery and attempt identities verified

Endpoint destination security verified

Existing security contract integrated

Protected credential storage verified

Signature and replay-protection contracts verified

Tenant and Book isolation verified

Authorised payload disclosure verified

Asynchronous delivery execution verified

Retry and acknowledgement semantics verified

Dead-letter and redelivery behaviour verified

Concurrent delivery claims verified

Uncertain outcome reconciliation verified

Offline delivery and reconnection verified

Federated execution authority verified

Backup restoration and migration verified

Arbitrary fixed record limits removed

Transport adapters and downstream consumers reconciled

Individual implementation contracts completed

Performance and resource requirements measured

Required CI and verification checks passed

No unresolved critical or high-severity release blockers

Manual review checklist. Selecting a requirement does not establish technical verification.

### 72\. Current readiness assessment

| Assessment                                              | Status          |
| ------------------------------------------------------- | --------------- |
| Existing webhook crate identified                       | Verified        |
| Existing manifest inspected                             | Verified        |
| Complete existing webhook source inspected              | Verified        |
| Existing embedded tests inspected                       | Verified        |
| Repository baseline rechecked                           | Verified        |
| Existing events dependency identified                   | Verified        |
| Existing external delivery ownership overlap identified | Verified        |
| Expanded architecture                                   | Proposed        |
| Documentation architecture                              | Specified       |
| Normative invariants                                    | Proposed        |
| Complete neighbouring events design reconciliation      | Pending         |
| Full downstream consumer inspection                     | Pending         |
| Local security contract reconciliation                  | Pending         |
| Individual file contracts                               | Pending         |
| Machine-readable contract implementation                | Pending         |
| Existing tests executed                                 | No              |
| New implementation completed                            | No              |
| Repository modifications                                | None            |
| D4 readiness                                            | Not certified   |
| Production readiness                                    | Not established |

### 73\. Final architectural position

The existing crate shall remain:

```text
rust/crates/platform/webhooks/
```

With its existing package identity:

```text
vimbai_webhooks
```

Its authoritative master documents shall be:

```text
WEBHOOKS-DESIGN.md
WEBHOOKS-CONTRACT.md
```

The relationship between Vimbai's components shall remain clear.

Ledger-core

Records authoritative financial truth.

Accounting

Interprets and processes accounting semantics.

Events

Publishes authoritative changes.

Webhooks

Communicates authorised changes externally.

Integrations

Connects independent systems.

Notifications

Informs people.

Automation

Performs authorised automated actions.

Workflow

Coordinates business processes.

Security

Protects the entire operation.

The most important correction identified through repository inspection is the existing overlap between `platform/events` and `platform/webhooks`. This must be resolved before independently expanding either external delivery implementation.

Vimbai Webhooks shall become a reliable, secure, resource-aware and independently interoperable external event-delivery component without duplicating ledger-core or any other authoritative crate.

Repository verification disclosure: The complete webhook source was read during the preceding assessment, and its commit and file hashes were rechecked for this design. Relevant portions of the neighbouring events implementation were also inspected. The complete events design document, all downstream consumers, current governance requirements and locally implemented security interfaces still require reconciliation before D4 freeze.

The expanded directories, contracts and documentation are proposed specifications, not claims of existing implementation. No repository files have been modified.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 043 compatibility and cutover reconciliation.** Preserve original envelope lineage, committed fact, destination identity, scope, attempt and independent receipt class. An old delivery-only ACK is not new receiver proof. No post-revocation replay or migration to a broader projection under an original key. [Implementation gates](../../../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.


# Ownership

This file owns endpoint lifecycle, delivery and retry controls. The original design below is preserved from the repository.

# Does not own

This file does not own upstream sources, grant issuance, journal durability, or independent settlement.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 46e895a9b571d834480ba1b3e19d2498fad9e024): The master distinguishes durable attempts from business acknowledgment.

Proposed qualified behavior: Require versioned scope and exact digest/destination on revalidation, and preserve independent attempts and receipts without inferring external effect.

Revision 20, source observation at 2187ba166dcc (Git blob 46e895a9b571d834480ba1b3e19d2498fad9e024): The inherited scenarios do not qualify the pinned transport as a protected delivery implementation.

Proposed protected behavior: Preserve existing subscription/attempt history. A separately enabled worker commits intent, validates current endpoint and disclosure, sends outside the transaction, and records an outcome conditionally against the held lease. Endpoint retirement stops unsent delivery. A prior disclosure cannot be claimed recalled.

Preserve existing behavior and public names unless separate migration evidence qualifies a change.


Revision 89 rollout: freeze legacy public status semantics. First add scoped stable identities and versioned evidence grades; introduce protected delivery with explicit selection. Shadow without sending, compare source coverage and classifications by identity, then activate by subscription. Rollback changes route selection only; retain original delivery identities and qualified receipts.
Evidence grades: source committed, durable publication intent, published event, delivery prepared, sent/unknown, transport accepted, consumer received, consumer effect verified. Later grades need independent evidence; missing evidence cannot be derived from counters or HTTP status. Only the responsible domain may attest its business operation.
Proposed contracts: resolve(scope, original_id, digest) -> Absent | Pending | Verified(evidence_ref) | Rejected(reason_ref) | Unknown. Advance a cursor using compare-and-set with scope, expected revision, assignment epoch, candidate contiguous end and references qualifying each position. Advance nothing on gaps or conflicting IDs. No new ID is generated for ambiguous issued work.
Recovery order: validate current authority and cursor → reconcile original issue/effect → fence stale claim → resume from verified prefix. If retention removed indispensable proof, mark gap and require explicit recovery rather than guessing. Exactly-once business effects require the consumer’s atomic or independently idempotent mutation boundary.
LogicalDeliveryKey = scope, immutable event ID, subscription ID and delivery generation. Attempt adds unique attempt ID and current claim epoch. Before transmission persist the sanitized intent and stable receiver key; a lost reply resolves by the original logical key. HTTP 2xx alone does not prove an external receiving system committed anything.
Cutover must elect one active outbound sender for each delivery generation, including integrations historically dispatched from Events. Retain the alternate legacy path for compatibility but never send both. Dead-letter review and redelivery revalidate current authority before any new disclosure.
Cross-crate ownership and handoffs are paired with the [neighbor design](../events/PLATFORM-EVENTS-DESIGN.md).
Observed pinned source `rust/crates/platform/webhooks/src/webhooks.rs:261` (`*totals.entry(field(row, "status").to_string()).or_insert(0) += 1;`): The pinned totals function counts returned rows grouped by their stored status label.

Reconciliation rule: Administrative attempt summary preserves stored status counts independently of final recipient receipt evidence; missing final evidence remains unresolved.

# Integration

```text
scoped owner evidence
   ↓
rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md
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

Protected representation: Persist intended event and projection digest, current endpoint revision, scoped outcome and independent receipt if available. Do not store credentials or customer data in delivery logs.

Keep typed scope, exact values and immutable evidence identifiers.

# Testing

File-specific proposed acceptance (NotRun): Three synthetic observation metadata rows have two attempted labels and one pending. Report attempted 2, pending 1, verified final receipt unknown and no external call.

Proposed acceptance IDs ECX04, ECX05, ECX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IE14, IE15, IE16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Keep compatibility tests passing. Proposed cases are NotRun.

Revision 89 acceptance register: proposed, not executed as part of baseline Rust tests.
EV89-09 (NotRun). Given Receive a network timeout after handing off a webhook to a receiver without safe original-key retry. Expected: Preserve original attempt as uncertain. Record eligible reconciliation rather than a second network send.
EV89-10 (NotRun). Given Receipts are legacy HTTP 302, HTTP 202 without business proof, then a verifiable receipt for a separate delivery. Expected: Legacy classification remains readable. 302 is not qualified acceptance; 202 proves transport acceptance only; verified processing qualifies only its matching delivery.
EV89-11 (NotRun). Given Two planners prepare the same scoped delivery and a retry races a manual generation request. Expected: One logical original, separate physical attempts, and a new linked generation only after authorized redelivery validates.
EV89-12 (NotRun). Given A strict destination lacks acknowledgment for event 33; event 34 arrives. Expected: Keep 34 blocked for that scope; a separate eligible destination proceeds; authorized skip needs durable evidence.
EV89-13 (NotRun). Given Operator asks to redeliver an exhausted original after the destination is revoked. Expected: Do not transmit. Retain original and denial evidence without copying its protected payload to diagnostic output.
EV89-14 (NotRun). Given Process exits after send and before persisting status, then stale worker reports success after takeover. Expected: Original key remains unresolved until valid proof. Stale worker cannot mark delivered; owner proof can reconcile it under current authority.
EV89-16 (NotRun). Given Fresh deployment shadows old socket and webhook paths for the same event. Expected: One live legacy dispatch only. Shadow collects classified evidence but performs no external send and changes no production cursor.


---

[Original pinned companion retained verbatim above.]

## Rev169: Webhooks file-level implementation readiness

The pinned map contains 592 Rust paths. This overlay adds the remaining 503 colocated contracts and preserves original source and design content. [Acceptance and compatibility](WEBHOOKS-ACCEPTANCE-169.md) documents the qualified boundary; new acceptance is NotRun. Legacy source and workflows remain unchanged.
