**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI NOTIFICATIONS

### Comprehensive platform architecture and engineering design specification

| Specification          | Definition                                                                                                          |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------- |
| Target directory       | rust/crates/platform/notifications/                                                                                 |
| Design document        | NOTIFICATIONS-DESIGN.md                                                                                             |
| Package                | vimbai_notifications                                                                                                |
| Architectural layer    | Platform                                                                                                            |
| Target readiness       | D4 — implementation readiness                                                                                       |
| Language               | Safe Rust                                                                                                           |
| Architecture           | Offline-first, distributed, federated, sovereign                                                                    |
| Primary responsibility | Notification management, recipient inboxes, communication preferences, delivery orchestration and delivery evidence |
| Financial authority    | Ledger Core                                                                                                         |
| Deployment scope       | Individual offline devices to global distributed organisations                                                      |

### PART I — ACTUAL REPOSITORY INSPECTION

### 1\. Verified repository structure

I accessed the actual Vimbai repository using the Repository Manager and inspected the Notifications crate's manifest and source code.

Verified commit: `07d2c0c735062593c8c0ead82144bc3692e5f166`

[View the verified Notifications crate on GitHub](https://github.com/Benwellonedge28/Vimbai/tree/07d2c0c735062593c8c0ead82144bc3692e5f166/rust/crates/platform/notifications)

The existing structure is:

```text
rust/crates/platform/notifications/
├── Cargo.toml
└── src/
    ├── lib.rs
    └── notifications.rs
```

| Existing file        | Size         |
| -------------------- | ------------ |
| Cargo.toml           | 395 bytes    |
| src/lib.rs           | 359 bytes    |
| src/notifications.rs | 34,850 bytes |
| Total                | 35,604 bytes |

The existing implementation shall be expanded and strengthened rather than replaced with a separate Notifications V2 crate.

### 2\. Existing package manifest

The actual `Cargo.toml` contains:

```toml
[package]
name = "vimbai_notifications"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Notifications service: each person's own inbox, their preferences and the templates behind it."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing package name shall be preserved.

Both Rust source files enforce:

```rust
#![forbid(unsafe_code)]
```

### 3\. Existing persistent records

The crate currently defines two persistent record kinds:

```rust
pub const NOTICE: RecordKind =
    RecordKind::new(
        "Notification",
        "OWNS_NOTIFICATION"
    );

pub const PREFERENCES: RecordKind =
    RecordKind::new(
        "NotificationPreference",
        "OWNS_NOTIFICATION_PREFERENCE"
    );
```

The existing records and their historical meaning must be preserved through controlled migration.

### 4\. Existing public operations

| Function                 | Responsibility                          |
| ------------------------ | --------------------------------------- |
| create_notification()    | Create a notification for recipients    |
| create_notifications()   | Create multiple notifications           |
| inbox_of()               | Retrieve a recipient's inbox            |
| mark_read()              | Mark a notification as read             |
| mark_all_read()          | Mark inbox notifications as read        |
| delete_notification()    | Delete a recipient's notification       |
| save_preferences()       | Save communication preferences          |
| preferences_of()         | Retrieve communication preferences      |
| notification_templates() | List built-in templates                 |
| template_held()          | Retrieve a template                     |
| send_from_template()     | Generate a notification from a template |
| notify_workflow()        | Generate workflow notifications         |
| notify_approval()        | Generate approval notifications         |
| notification_totals()    | Calculate inbox statistics              |

### 5\. Existing notification types

The source currently defines nine types:

```text
approval_required
approval_completed
approval_rejected
comment_added
mention
workflow_completed
workflow_failed
deadline_reminder
system
```

### 6\. Existing priorities and channels

| Priorities | Channels |
| ---------- | -------- |
| Urgent     | In-app   |
| High       | Email    |
| Normal     | SMS      |
| Low        | Webhook  |
|            | Push     |

Importantly, the presence of email, SMS, webhook and push channel names does not mean that actual external delivery is implemented.

The inspected code creates persistent inbox records. It does not contain external email, SMS, webhook or push delivery clients.

### 7\. Existing templates

| Template           | Purpose              |
| ------------------ | -------------------- |
| approval_request   | Approval requested   |
| approval_completed | Approval completed   |
| comment_added      | New comment          |
| mention            | User mentioned       |
| deadline_reminder  | Approaching deadline |

Templates are currently embedded in a fixed Rust array.

### 8\. Existing architectural strengths

The current implementation provides several useful foundations:

* Separate notification copies for each recipient.

* Recipient-owned inboxes.

* Protection against reading another person's inbox.

* Recipient-specific read and deletion operations.

* Personal notification preferences.

* Template-based messages.

* Workflow and approval notification integration.

* Book-scoped persistence.

* Safe Rust enforcement.

These foundations should be retained.

### 9\. Verified implementation weaknesses

| Existing behaviour                                        | Required improvement                                  |
| --------------------------------------------------------- | ----------------------------------------------------- |
| Every notification is immediately marked sent             | Separate persistence, dispatch and confirmed delivery |
| External channel names are stored without actual delivery | Explicit provider integration and receipts            |
| scheduled_at is stored but not enforced                   | Durable scheduled delivery                            |
| expires_at is stored but not enforced                     | Expiration management                                 |
| Preferences are stored but not applied during sending     | Preference-aware delivery planning                    |
| Quiet hours are stored but not enforced                   | Timezone-aware delivery deferral                      |
| Email batching preference is stored but not implemented   | Digest and batching infrastructure                    |
| Each recipient receives the complete recipient list       | Recipient privacy and disclosure controls             |
| Recipient identifiers come directly from payloads         | Authoritative recipient validation                    |
| Recipient copies are created sequentially                 | Recoverable fan-out                                   |
| Sending returns only the final recipient's copy           | Complete operation receipt                            |
| Duplicate recipients are not explicitly eliminated        | Recipient deduplication                               |
| No explicit operation idempotency                         | Duplicate-safe notification creation                  |
| Batch operations may partially succeed                    | Explicit partial outcomes and recovery                |
| Inbox retrieval reads at most 1,000 records               | Complete indexed pagination                           |
| Mark-all-read processes at most 1,000 records             | Snapshot-based complete bulk operations               |
| Inbox page size capped at 200                             | Configurable resource-aware pagination                |
| Inbox statistics cover at most 1,000 records              | Accurate scoped aggregation                           |
| Notification types and channels are fixed                 | Extensible registries                                 |
| Five templates are embedded in source                     | Versioned template catalogue                          |
| Template substitution is simple string replacement        | Typed and safe template rendering                     |
| Missing template variables are not explicitly rejected    | Required variable validation                          |
| Workflow started and cancelled are classified as failed   | Accurate workflow event mapping                       |
| Unknown approval events become generic system messages    | Explicit event validation                             |
| Caller-supplied timestamps                                | Authoritative temporal evidence                       |
| Preference updates replace entire records                 | Versioned concurrent preference updates               |
| Preference lookup followed by creation                    | Uniqueness and concurrency guarantees                 |
| Arbitrary action URLs are accepted                        | Validated and authorised action references            |
| Arbitrary metadata is retained                            | Data minimisation and classification                  |
| active_connections always returns zero                    | Authoritative Events connection evidence              |
| No delivery-attempt records                               | Durable delivery history                              |
| No explicit retry mechanism                               | Recoverable delivery orchestration                    |

### 10\. Existing test coverage

The inspected source contains eight unit tests covering:

* Per-recipient inbox creation.

* Inbox ownership.

* Read and deletion operations.

* Notification type validation.

* Preference defaults and updates.

* Template substitution.

* Workflow notification mapping.

* Approval notification routing.

Some tests intentionally preserve historical behaviour that must be corrected.

For example, a workflow that has merely started is currently classified as `workflow_failed`. Production Notifications must distinguish those events accurately.

### PART II — ARCHITECTURAL RESPONSIBILITIES

### 11\. What Vimbai Notifications should become

Vimbai Notifications shall become the universal communication and recipient-attention delivery infrastructure of Vimbai.

It shall allow authorised components to communicate relevant information to individuals, households, communities, companies, governments and international organisations without requiring each component to implement its own notification system.

The crate shall support communication that is:

* Real-time, scheduled and recurring.

* Personalised and multilingual.

* Context-aware and preference-aware.

* Secure and privacy-preserving.

* Actionable.

* Offline-capable.

* Distributed and federated.

* Durable and independently traceable.

* Accessible.

* Extensible.

* Resource-adaptive.

* Provider-independent.

Adding a new Book, domain, notification type, communication channel or external provider must not require rewriting the entire Notifications crate.

### 12\. Notifications versus Alerts versus Events

| Events                   | Alerts                       | Notifications              |
| ------------------------ | ---------------------------- | -------------------------- |
| Something happened       | Something requires attention | Someone should be informed |
| Event publication        | Condition evaluation         | Communication planning     |
| Event streaming          | Alert generation             | Notification delivery      |
| Event replay             | Alert recurrence             | Delivery recovery          |
| Event subscriptions      | Alert escalation             | Recipient preferences      |
| Consumer acknowledgement | Alert acknowledgement        | Read and delivery receipts |

Ledger Core

A financial transaction commits

Events

Distributes the committed transaction event

Alerts

Determines that a condition requires attention

### Notifications

Determines how, when and to whom information should be delivered

In-app

Email

SMS

Push

Webhook

Other channels

Not every notification originates from an alert. Workflow completions, invitations, comments and transaction confirmations may directly generate authorised notification requests.

### 13\. Cross-crate ownership

| Component       | Authoritative responsibility                     |
| --------------- | ------------------------------------------------ |
| Notifications   | Recipient communication and delivery lifecycle   |
| Alerts          | Conditions requiring attention                   |
| Events          | Event publication, streaming and distribution    |
| Ledger Core     | Authoritative financial commitments              |
| Ledger Services | Ledger operation interfaces                      |
| Accounting      | Accounting recognition and interpretation        |
| Workflow        | Business process execution                       |
| Intelligence    | Reasoning, predictions and recommendations       |
| Integrations    | External provider connectivity                   |
| Identity        | Authentication and verified identity information |
| RBAC            | Role-based access decisions                      |
| ABAC            | Attribute-based access decisions                 |
| Security        | Security policies and enforcement                |
| Tenancy         | Tenant and organisation boundaries               |
| Books           | Book capabilities and lifecycle                  |
| Monetization    | Commercial entitlements                          |
| Documents       | Document management                              |
| Runtime         | Workers, scheduling and resource management      |
| Database        | Persistence and transaction guarantees           |
| Offline Sync    | Replication and synchronisation                  |
| Audit           | Independent assurance                            |
| Common          | Shared foundational primitives                   |

### 14\. Non-responsibilities

Notifications must never become:

* Another Ledger Core.

* Another Events broker.

* Another Alerts engine.

* Another Workflow engine.

* Another authentication system.

* Another RBAC or ABAC engine.

* Another distributed runtime.

* Another database engine.

* Another synchronisation protocol.

* Another general-purpose document renderer.

* Another financial analytics engine.

* A payment processor or money-transfer service.

Notifications owns communication semantics, not the underlying business decisions being communicated.

### PART III — ROOT DIRECTORY

### 15\. Proposed expanded crate

```text
rust/crates/platform/notifications/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── NOTIFICATIONS-DESIGN.md
├── CHANGELOG.md
│
├── contracts/
├── schemas/
├── registry/
├── policies/
├── profiles/
├── templates/
├── locales/
├── fixtures/
├── docs/
│
├── src/
├── tests/
├── benches/
└── examples/
```

All structures below are proposed expansions of the verified existing crate, not claims that the files already exist.

### PART IV — FOUNDATION

### 16\. Shared notification foundations

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── notification_identity.rs
│   ├── message_identity.rs
│   ├── recipient_identity.rs
│   ├── delivery_identity.rs
│   ├── attempt_identity.rs
│   ├── template_identity.rs
│   ├── conversation_reference.rs
│   ├── scope.rs
│   ├── provenance.rs
│   ├── version.rs
│   ├── time.rs
│   └── invariants.rs
│
├── model/
│   ├── mod.rs
│   ├── notification.rs
│   ├── notification_request.rs
│   ├── notification_type.rs
│   ├── notification_priority.rs
│   ├── notification_context.rs
│   ├── notification_content.rs
│   ├── notification_recipient.rs
│   ├── notification_channel.rs
│   ├── notification_preference.rs
│   ├── notification_template.rs
│   ├── notification_schedule.rs
│   ├── notification_delivery.rs
│   ├── notification_receipt.rs
│   └── notification_evidence.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── notification_repository.rs
    ├── inbox_repository.rs
    ├── preference_repository.rs
    ├── template_repository.rs
    ├── delivery_repository.rs
    ├── recipient_provider.rs
    ├── channel_provider.rs
    ├── clock_provider.rs
    ├── event_provider.rs
    ├── runtime_provider.rs
    ├── authorisation_provider.rs
    └── operation_outcome.rs
```

Shared types shall be reused from Common wherever applicable.

### PART V — NOTIFICATION REGISTRY

### 17\. Dynamic notification registration

```text
src/registry/
├── mod.rs
├── notification_registry.rs
├── notification_descriptor.rs
├── namespace.rs
├── registry_version.rs
│
├── registration/
│   ├── mod.rs
│   ├── type_registration.rs
│   ├── category_registration.rs
│   ├── channel_registration.rs
│   ├── provider_registration.rs
│   ├── template_registration.rs
│   ├── priority_registration.rs
│   └── registration_validation.rs
│
├── discovery/
│   ├── mod.rs
│   ├── type_discovery.rs
│   ├── channel_discovery.rs
│   ├── provider_discovery.rs
│   ├── capability_discovery.rs
│   └── authorised_catalogue.rs
│
└── lifecycle/
    ├── mod.rs
    ├── activation.rs
    ├── deprecation.rs
    ├── retirement.rs
    └── compatibility.rs
```

The existing nine notification types, four priorities and five channels shall become initial compatibility registrations rather than permanent architectural limits.

### PART VI — NOTIFICATION CLASSIFICATION

### 18\. Universal notification categories

```text
src/classification/
├── mod.rs
├── notification_category.rs
├── category_registry.rs
├── category_hierarchy.rs
├── classification_context.rs
├── classification_policy.rs
├── classification_resolution.rs
└── classification_verification.rs
```

| Category        | Example                                   |
| --------------- | ----------------------------------------- |
| Financial       | Transaction recorded                      |
| Accounting      | Statement available                       |
| Budgeting       | Budget warning                            |
| Receivables     | Customer payment recorded                 |
| Payables        | Supplier invoice approaching its due date |
| Treasury        | Liquidity update                          |
| Inventory       | Stock replenishment required              |
| Assets          | Maintenance reminder                      |
| Payroll         | Payslip available                         |
| Taxation        | Tax filing reminder                       |
| Compliance      | Regulatory update                         |
| Security        | New authenticated device                  |
| Identity        | Verification required                     |
| Workflow        | Process completed                         |
| Approval        | Approval requested                        |
| Collaboration   | Comment or mention                        |
| Community       | Member contribution reminder              |
| Subscription    | Subscription renewal                      |
| Operational     | Service maintenance                       |
| Synchronisation | Device synchronisation completed          |
| System          | Platform announcement                     |
| Custom          | Organisation-defined communication        |

The authoritative domains determine the facts. Notifications determines their communication representation.

### PART VII — NOTIFICATION PRIORITY

### 19\. Configurable communication priority

```text
src/priority/
├── mod.rs
├── priority_definition.rs
├── priority_registry.rs
├── priority_policy.rs
├── priority_resolution.rs
├── urgency_binding.rs
├── severity_binding.rs
├── delivery_priority.rs
├── priority_override.rs
├── fairness_binding.rs
└── starvation_prevention.rs
```

UrgentTime-sensitive communication requiring immediate delivery where authorised

HighImportant communication requiring prompt attention

NormalRoutine communication subject to preferences

LowNon-urgent communication suitable for batching

Alert severity and notification priority are related but distinct.

A critical alert does not automatically authorise sending confidential information through an insecure channel.

### PART VIII — NOTIFICATION REQUESTS

### 20\. Authoritative communication requests

```text
src/requests/
├── mod.rs
├── notification_request.rs
├── request_context.rs
├── request_identity.rs
├── request_source.rs
├── request_validation.rs
├── request_authorisation.rs
├── request_idempotency.rs
├── request_expiration.rs
├── request_acceptance.rs
├── request_rejection.rs
└── request_receipt.rs
```

Every notification request should identify its authorised producer, purpose, applicable scope, intended recipients, content reference, priority, expiration and idempotency identity.

A caller must not be able to impersonate Ledger Core, Security, an organisation administrator or another user by supplying an arbitrary source name.

### PART IX — NOTIFICATION GENERATION

### 21\. Durable notification creation

```text
src/generation/
├── mod.rs
├── generation_request.rs
├── generation_context.rs
├── generation_policy.rs
│
├── sources/
│   ├── mod.rs
│   ├── event_generated.rs
│   ├── alert_generated.rs
│   ├── workflow_generated.rs
│   ├── domain_generated.rs
│   ├── system_generated.rs
│   ├── user_generated.rs
│   └── scheduled_generated.rs
│
├── processing/
│   ├── mod.rs
│   ├── content_resolution.rs
│   ├── recipient_resolution.rs
│   ├── preference_resolution.rs
│   ├── delivery_plan_generation.rs
│   └── generation_validation.rs
│
└── commitment/
    ├── mod.rs
    ├── notification_commitment.rs
    ├── recipient_copy_commitment.rs
    ├── delivery_intent_commitment.rs
    ├── generation_receipt.rs
    └── generation_reconciliation.rs
```

A notification should have one logical communication identity, with independently identifiable recipient copies and channel-specific delivery operations.

### PART X — RECIPIENT MANAGEMENT

### 22\. Authoritative recipient resolution

```text
src/recipients/
├── mod.rs
├── recipient.rs
├── recipient_reference.rs
├── recipient_context.rs
├── recipient_set.rs
│
├── resolution/
│   ├── mod.rs
│   ├── individual_recipient.rs
│   ├── group_recipient.rs
│   ├── role_recipient.rs
│   ├── department_recipient.rs
│   ├── organisation_recipient.rs
│   ├── book_recipient.rs
│   ├── external_recipient.rs
│   └── recipient_resolution.rs
│
├── validation/
│   ├── mod.rs
│   ├── recipient_existence.rs
│   ├── membership_binding.rs
│   ├── access_binding.rs
│   ├── contact_verification_binding.rs
│   ├── recipient_eligibility.rs
│   └── recipient_validation.rs
│
└── protection/
    ├── mod.rs
    ├── recipient_deduplication.rs
    ├── recipient_privacy.rs
    ├── recipient_disclosure.rs
    ├── recipient_scope_guard.rs
    └── recipient_impersonation_guard.rs
```

Identity, Tenancy, Books and Access Control remain authoritative for user identities, membership and permissions.

Notifications must not maintain an independent employee or user directory.

### 23\. Recipient privacy

A recipient should ordinarily see only their own notification copy and information necessary for that communication.

The current behaviour of copying the complete recipient list into every notification must be replaced by explicit disclosure policies.

### PART XI — FAN-OUT

### 24\. Large-scale recipient distribution

```text
src/fanout/
├── mod.rs
├── fanout_request.rs
├── fanout_plan.rs
├── fanout_identity.rs
├── recipient_snapshot.rs
├── recipient_partition.rs
├── incremental_expansion.rs
├── fanout_checkpoint.rs
├── fanout_commitment.rs
├── fanout_progress.rs
├── partial_fanout.rs
├── fanout_cancellation.rs
├── fanout_recovery.rs
└── fanout_receipt.rs
```

A communication intended for millions of users must not require loading every recipient into memory simultaneously.

Fan-out shall support streaming recipient resolution, durable checkpoints, bounded processing, duplicate prevention and explicit partial outcomes.

The intended recipient population and applicable membership-time semantics must be defined before distribution.

### PART XII — INBOX MANAGEMENT

### 25\. Expansion of existing recipient inboxes

```text
src/inbox/
├── mod.rs
├── inbox.rs
├── inbox_identity.rs
├── inbox_context.rs
├── inbox_policy.rs
│
├── entries/
│   ├── mod.rs
│   ├── inbox_entry.rs
│   ├── entry_creation.rs
│   ├── entry_projection.rs
│   ├── entry_visibility.rs
│   ├── entry_expiration.rs
│   └── entry_history.rs
│
├── organisation/
│   ├── mod.rs
│   ├── categories.rs
│   ├── folders.rs
│   ├── labels.rs
│   ├── pinned_notifications.rs
│   ├── starred_notifications.rs
│   ├── archived_notifications.rs
│   └── notification_grouping.rs
│
├── operations/
│   ├── mod.rs
│   ├── mark_read.rs
│   ├── mark_unread.rs
│   ├── mark_all_read.rs
│   ├── archive.rs
│   ├── restore.rs
│   ├── dismiss.rs
│   ├── delete.rs
│   └── bulk_operations.rs
│
└── queries/
    ├── mod.rs
    ├── inbox_lookup.rs
    ├── unread_query.rs
    ├── category_query.rs
    ├── priority_query.rs
    ├── historical_query.rs
    ├── search_binding.rs
    ├── pagination.rs
    └── inbox_statistics.rs
```

The existing 1,000-record retrieval restriction must not determine inbox correctness.

Users should be able to access authorised historical notifications across their complete retained inbox.

### 26\. Unified and Book-specific inboxes

Notifications should support both Book-specific inboxes and an authorised unified personal inbox.

A unified inbox is a projection over permitted Book scopes. It must not bypass Book isolation.

### Notifications

5 unread

Illustrative Vimbai interface

All

Personal

Household

Company

New device signed in

Personal · SecurityJust now

Invoice approval required

Company · Workflow5 min ago

Electricity bill due tomorrow

Household · Reminder20 min ago

Transaction successfully recorded

Personal · Financial1 hour ago

Community contribution received

Community · Financial2 hours ago

The actual user interface remains the responsibility of Vimbai's presentation layers.

### PART XIII — NOTIFICATION LIFECYCLE

### 27\. Independent state dimensions

```text
src/lifecycle/
├── mod.rs
├── notification_state.rs
├── lifecycle_policy.rs
├── state_transition.rs
├── transition_guard.rs
├── transition_history.rs
├── acceptance.rs
├── scheduling.rs
├── queuing.rs
├── dispatch.rs
├── delivery.rs
├── expiration.rs
├── cancellation.rs
├── archival.rs
└── lifecycle_verification.rs
```

A single status field must not represent every notification property.

| Dimension           | Possible states                                    |
| ------------------- | -------------------------------------------------- |
| Request             | Accepted, rejected, cancelled                      |
| Generation          | Pending, committed, failed                         |
| Scheduling          | Immediate, scheduled, deferred, expired            |
| Dispatch            | Queued, processing, attempted                      |
| Delivery            | Accepted by provider, delivered, failed, uncertain |
| Recipient attention | Unread, read                                       |
| Inbox visibility    | Visible, archived, dismissed, deleted              |
| Action              | Not required, pending, completed externally        |
| Synchronisation     | Local, pending, synchronised, conflicted           |

### 28\. Delivery lifecycle

Authorised notification request

Durably committed

Scheduled or queued

Delivery attempted

Confirmed

Uncertain

Failed

Delivery confirmation is channel-specific. Reading and acting on a notification are separate operations.

A database record being created does not prove that an email or SMS was delivered.

### PART XIV — CONTENT MANAGEMENT

### 29\. Structured notification content

```text
src/content/
├── mod.rs
├── notification_content.rs
├── content_descriptor.rs
├── content_context.rs
├── content_version.rs
│
├── formats/
│   ├── mod.rs
│   ├── plain_text.rs
│   ├── rich_text.rs
│   ├── structured_content.rs
│   ├── html_binding.rs
│   ├── compact_content.rs
│   └── accessibility_content.rs
│
├── processing/
│   ├── mod.rs
│   ├── content_validation.rs
│   ├── content_normalisation.rs
│   ├── content_sanitisation.rs
│   ├── content_classification.rs
│   ├── content_minimisation.rs
│   └── channel_adaptation.rs
│
└── references/
    ├── mod.rs
    ├── document_reference.rs
    ├── financial_reference.rs
    ├── workflow_reference.rs
    ├── alert_reference.rs
    ├── resource_reference.rs
    └── attachment_reference.rs
```

Documents remain responsible for attachment storage and document rendering.

Notifications should communicate authorised references rather than unnecessarily duplicate complete financial documents.

### PART XV — TEMPLATE ENGINE

### 30\. Expansion of existing templates

```text
src/templates/
├── mod.rs
├── template.rs
├── template_identity.rs
├── template_registry.rs
├── template_revision.rs
├── template_context.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── create.rs
│   ├── validate.rs
│   ├── approve.rs
│   ├── activate.rs
│   ├── revise.rs
│   ├── retire.rs
│   └── archive.rs
│
├── variables/
│   ├── mod.rs
│   ├── variable_definition.rs
│   ├── variable_type.rs
│   ├── required_variable.rs
│   ├── optional_variable.rs
│   ├── variable_resolution.rs
│   └── variable_validation.rs
│
├── rendering/
│   ├── mod.rs
│   ├── subject_rendering.rs
│   ├── body_rendering.rs
│   ├── channel_rendering.rs
│   ├── locale_rendering.rs
│   ├── conditional_rendering.rs
│   ├── safe_escaping.rs
│   └── rendering_receipt.rs
│
└── governance/
    ├── mod.rs
    ├── template_ownership.rs
    ├── template_approval.rs
    ├── template_inheritance.rs
    ├── template_override.rs
    └── template_history.rs
```

Where Vimbai already provides a shared safe rendering engine, Notifications must reuse it.

Templates shall not execute arbitrary code, retrieve unauthorised records or silently substitute invalid financial values.

### 31\. External template catalogue

```text
notifications/templates/
├── approval/
│   ├── requested.json
│   ├── approved.json
│   ├── rejected.json
│   └── expired.json
├── workflow/
│   ├── started.json
│   ├── completed.json
│   ├── failed.json
│   ├── paused.json
│   └── cancelled.json
├── financial/
├── accounting/
├── security/
├── identity/
├── compliance/
├── collaboration/
├── community/
├── reminders/
├── subscriptions/
├── operational/
└── custom/
```

The existing five templates shall be migrated into the versioned catalogue.

### PART XVI — LOCALISATION

### 32\. Global multilingual communication

```text
src/localisation/
├── mod.rs
├── locale_binding.rs
├── locale_resolution.rs
├── language_preference.rs
├── translated_template.rs
├── translation_revision.rs
├── translation_fallback.rs
├── pluralisation_binding.rs
├── monetary_display_binding.rs
├── numeric_display_binding.rs
├── date_display_binding.rs
├── timezone_display_binding.rs
├── text_direction_binding.rs
└── localisation_verification.rs
```

Notifications must support configurable languages, currencies, date formats, writing directions and regional communication conventions.

No country or language should be permanently embedded as the universal default.

### PART XVII — ACCESSIBILITY

### 33\. Accessible notifications

```text
src/accessibility/
├── mod.rs
├── accessibility_preference.rs
├── accessible_content.rs
├── screen_reader_content.rs
├── plain_language_content.rs
├── visual_indicator_binding.rs
├── audio_notification_binding.rs
├── haptic_notification_binding.rs
├── accessibility_channel_binding.rs
└── accessibility_verification.rs
```

Accessibility settings shall influence notification representation without changing the underlying authoritative information.

Actual sound, vibration and device presentation remain owned by platform adapters and user interfaces.

### PART XVIII — COMMUNICATION CHANNELS

### 34\. Extensible channel architecture

```text
src/channels/
├── mod.rs
├── channel.rs
├── channel_descriptor.rs
├── channel_registry.rs
├── channel_capability.rs
├── channel_context.rs
├── channel_selection.rs
├── channel_policy.rs
│
├── in_app/
│   ├── mod.rs
│   ├── inbox_delivery.rs
│   ├── realtime_signal_binding.rs
│   ├── local_notification_binding.rs
│   └── in_app_receipt.rs
│
├── email/
│   ├── mod.rs
│   ├── email_request.rs
│   ├── email_content.rs
│   ├── email_address_binding.rs
│   ├── email_delivery_binding.rs
│   ├── email_digest_binding.rs
│   ├── email_bounce_binding.rs
│   └── email_receipt.rs
│
├── sms/
│   ├── mod.rs
│   ├── sms_request.rs
│   ├── sms_content.rs
│   ├── phone_number_binding.rs
│   ├── sms_segmentation.rs
│   ├── sms_delivery_binding.rs
│   └── sms_receipt.rs
│
├── push/
│   ├── mod.rs
│   ├── push_request.rs
│   ├── push_content.rs
│   ├── device_endpoint_binding.rs
│   ├── push_delivery_binding.rs
│   ├── push_expiration.rs
│   └── push_receipt.rs
│
├── webhook/
│   ├── mod.rs
│   ├── webhook_request.rs
│   ├── webhook_payload.rs
│   ├── webhook_endpoint_binding.rs
│   ├── webhook_signature_binding.rs
│   ├── webhook_delivery_binding.rs
│   └── webhook_receipt.rs
│
├── messaging/
│   ├── mod.rs
│   ├── messaging_request.rs
│   ├── messaging_content.rs
│   ├── messaging_endpoint_binding.rs
│   ├── messaging_delivery_binding.rs
│   └── messaging_receipt.rs
│
├── voice/
│   ├── mod.rs
│   ├── voice_request.rs
│   ├── voice_content.rs
│   ├── voice_delivery_binding.rs
│   └── voice_receipt.rs
│
└── custom/
    ├── mod.rs
    ├── custom_channel_contract.rs
    ├── custom_channel_registration.rs
    └── custom_channel_validation.rs
```

### 35\. Supported communication targets

| Channel   | Intended capability                           |
| --------- | --------------------------------------------- |
| In-app    | Persistent personal inbox                     |
| Desktop   | Local desktop notifications                   |
| Mobile    | Local and remote push notifications           |
| Email     | Transactional and informational messages      |
| SMS       | Short text communication                      |
| Webhook   | Machine-to-machine communication              |
| Messaging | Authorised external messaging services        |
| Voice     | Accessible or urgent communication            |
| Custom    | Organisation-defined communication mechanisms |

These are proposed channel capabilities. External delivery remains dependent on available providers, credentials, permissions, connectivity and applicable regulations.

### PART XIX — PROVIDER INTEGRATION

### 36\. Provider-independent communication

```text
src/providers/
├── mod.rs
├── provider_descriptor.rs
├── provider_registry.rs
├── provider_capability.rs
├── provider_context.rs
│
├── selection/
│   ├── mod.rs
│   ├── provider_selection.rs
│   ├── regional_selection.rs
│   ├── capability_selection.rs
│   ├── privacy_selection.rs
│   ├── availability_selection.rs
│   └── cost_policy_binding.rs
│
├── contracts/
│   ├── mod.rs
│   ├── delivery_provider.rs
│   ├── delivery_request.rs
│   ├── provider_response.rs
│   ├── provider_receipt.rs
│   └── provider_error.rs
│
├── outcomes/
│   ├── mod.rs
│   ├── accepted_response.rs
│   ├── delivered_response.rs
│   ├── rejected_response.rs
│   ├── temporary_failure.rs
│   ├── permanent_failure.rs
│   └── uncertain_response.rs
│
└── compatibility/
    ├── mod.rs
    ├── provider_mapping.rs
    ├── capability_mapping.rs
    ├── receipt_mapping.rs
    └── provider_verification.rs
```

Potential external provider integrations include SMTP servers, Firebase Cloud Messaging, Apple Push Notification Service, Web Push, SMS gateways, WhatsApp Business Platform and other authorised messaging services.

Their network clients, credentials and transport implementations should remain in Integrations or appropriate adapters.

Notifications owns provider selection semantics and delivery evidence, not duplicated external protocol stacks.

### PART XX — CONTACT ENDPOINTS

### 37\. Communication endpoint references

```text
src/endpoints/
├── mod.rs
├── endpoint_reference.rs
├── endpoint_context.rs
├── endpoint_capability.rs
├── email_endpoint_binding.rs
├── phone_endpoint_binding.rs
├── device_endpoint_binding.rs
├── messaging_endpoint_binding.rs
├── webhook_endpoint_binding.rs
├── endpoint_verification_binding.rs
├── endpoint_revocation_binding.rs
├── endpoint_availability.rs
└── endpoint_privacy.rs
```

Identity remains authoritative for verified email addresses, telephone numbers and identity-related contact information.

Notifications shall not create another identity verification system.

### PART XXI — DELIVERY PLANNING

### 38\. Intelligent communication routing

```text
src/planning/
├── mod.rs
├── delivery_plan.rs
├── planning_context.rs
├── planning_policy.rs
├── recipient_plan.rs
├── channel_plan.rs
├── provider_plan.rs
├── schedule_plan.rs
├── preference_plan.rs
├── fallback_plan.rs
├── privacy_plan.rs
├── delivery_cost_binding.rs
├── plan_validation.rs
└── plan_receipt.rs
```

A delivery plan should determine:

* Which recipients are authorised.

* Which channels are permitted.

* Which channels the recipient prefers.

* Whether the notification should be delivered immediately.

* Whether it should be deferred or included in a digest.

* Which provider can deliver it.

* What information may be disclosed.

* Whether fallback delivery is permitted.

### PART XXII — DELIVERY ORCHESTRATION

### 39\. Durable communication delivery

```text
src/delivery/
├── mod.rs
├── delivery.rs
├── delivery_identity.rs
├── delivery_context.rs
├── delivery_policy.rs
│
├── dispatch/
│   ├── mod.rs
│   ├── dispatch_request.rs
│   ├── dispatch_validation.rs
│   ├── dispatch_claim.rs
│   ├── dispatch_execution.rs
│   ├── dispatch_cancellation.rs
│   └── dispatch_receipt.rs
│
├── attempts/
│   ├── mod.rs
│   ├── delivery_attempt.rs
│   ├── attempt_identity.rs
│   ├── attempt_history.rs
│   ├── attempt_outcome.rs
│   └── attempt_reconciliation.rs
│
├── confirmation/
│   ├── mod.rs
│   ├── provider_acceptance.rs
│   ├── delivery_confirmation.rs
│   ├── device_confirmation.rs
│   ├── recipient_confirmation.rs
│   └── confirmation_validation.rs
│
└── outcomes/
    ├── mod.rs
    ├── pending_delivery.rs
    ├── successful_delivery.rs
    ├── failed_delivery.rs
    ├── uncertain_delivery.rs
    ├── expired_delivery.rs
    ├── cancelled_delivery.rs
    └── delivery_receipt.rs
```

External delivery cannot always provide exactly-once guarantees.

Vimbai shall provide duplicate-safe logical operations and use provider idempotency where supported. Uncertain external outcomes must be reconciled rather than blindly retried.

### PART XXIII — RETRIES AND FALLBACKS

### 40\. Reliable delivery recovery

```text
src/retry/
├── mod.rs
├── retry_policy.rs
├── retry_eligibility.rs
├── retry_schedule.rs
├── backoff_binding.rs
├── jitter_binding.rs
├── retry_budget.rs
├── temporary_failure.rs
├── permanent_failure.rs
├── uncertain_outcome.rs
├── retry_exhaustion.rs
└── retry_history.rs

src/fallback/
├── mod.rs
├── fallback_policy.rs
├── fallback_channel.rs
├── fallback_provider.rs
├── fallback_eligibility.rs
├── fallback_authorisation.rs
├── fallback_privacy_guard.rs
├── fallback_execution.rs
├── fallback_loop_guard.rs
└── fallback_receipt.rs
```

A failed push notification may fall back to email only when the recipient's preferences, confidentiality policy and applicable communication rules permit it.

Fallback must not disclose confidential information through a less secure channel.

### PART XXIV — SCHEDULING

### 41\. Scheduled and recurring notifications

```text
src/scheduling/
├── mod.rs
├── notification_schedule.rs
├── schedule_identity.rs
├── schedule_context.rs
├── schedule_policy.rs
│
├── immediate/
│   ├── mod.rs
│   └── immediate_delivery.rs
│
├── deferred/
│   ├── mod.rs
│   ├── deferred_delivery.rs
│   ├── quiet_hours_deferral.rs
│   └── connectivity_deferral.rs
│
├── recurring/
│   ├── mod.rs
│   ├── recurrence_definition.rs
│   ├── recurrence_binding.rs
│   ├── recurrence_occurrence.rs
│   └── recurrence_cancellation.rs
│
└── execution/
    ├── mod.rs
    ├── scheduled_delivery_binding.rs
    ├── schedule_checkpoint.rs
    ├── missed_schedule.rs
    ├── schedule_recovery.rs
    └── schedule_receipt.rs
```

Runtime shall own the general-purpose scheduler.

Notifications shall own when a communication becomes eligible for delivery.

### PART XXV — REMINDERS

### 42\. Communication reminders

```text
src/reminders/
├── mod.rs
├── reminder_definition.rs
├── reminder_context.rs
├── reminder_policy.rs
├── reminder_reference.rs
├── reminder_schedule.rs
├── reminder_occurrence.rs
├── reminder_suppression.rs
├── reminder_cancellation.rs
├── reminder_completion_binding.rs
└── reminder_receipt.rs
```

Notifications may deliver reminders for known obligations and previously requested communications.

Alerts remains responsible for determining whether a monitored condition requires attention. The relevant business domain remains authoritative for whether an obligation has been satisfied.

### PART XXVI — EXPIRATION AND CANCELLATION

### 43\. Prevent obsolete communication

```text
src/expiration/
├── mod.rs
├── expiration_policy.rs
├── expiration_time.rs
├── expiration_validation.rs
├── expired_notification.rs
├── expired_delivery.rs
├── expiration_reconciliation.rs
└── expiration_evidence.rs

src/cancellation/
├── mod.rs
├── cancellation_request.rs
├── cancellation_policy.rs
├── cancellation_authorisation.rs
├── scheduled_cancellation.rs
├── pending_delivery_cancellation.rs
├── provider_cancellation_binding.rs
├── cancellation_outcome.rs
└── cancellation_receipt.rs
```

A notification requesting approval should not be newly delivered after the underlying approval request has expired or been withdrawn, unless explicitly represented as a historical update.

Already delivered external communications cannot always be recalled.

### PART XXVII — COMMUNICATION PREFERENCES

### 44\. Expansion of existing preferences

```text
src/preferences/
├── mod.rs
├── preference.rs
├── preference_identity.rs
├── preference_context.rs
├── preference_version.rs
│
├── scopes/
│   ├── mod.rs
│   ├── installation_preferences.rs
│   ├── organisation_preferences.rs
│   ├── book_preferences.rs
│   ├── personal_preferences.rs
│   └── device_preferences.rs
│
├── channels/
│   ├── mod.rs
│   ├── channel_preference.rs
│   ├── channel_enablement.rs
│   ├── channel_priority.rs
│   ├── fallback_preference.rs
│   └── channel_availability.rs
│
├── categories/
│   ├── mod.rs
│   ├── category_preference.rs
│   ├── type_preference.rs
│   ├── source_preference.rs
│   ├── priority_preference.rs
│   └── subject_preference.rs
│
├── delivery/
│   ├── mod.rs
│   ├── immediate_preference.rs
│   ├── digest_preference.rs
│   ├── batching_preference.rs
│   ├── quiet_hours_preference.rs
│   └── frequency_preference.rs
│
└── resolution/
    ├── mod.rs
    ├── preference_inheritance.rs
    ├── preference_override.rs
    ├── preference_conflict.rs
    ├── effective_preferences.rs
    └── preference_receipt.rs
```

### 45\. Illustrative preference interface

### Notification preferences

Interactive design example — not connected to your actual Vimbai settingsPersonal Book

Communication channels

In-app notifications

Email

SMS

Push notifications

Webhooks

Enable quiet hours

Illustrative quiet hours: 22:00–07:00, recipient's local timezone

Routine email delivery

Immediately

Hourly digest

Daily digest

Weekly digest

Effective communication configuration

3 enabled channels · Quiet hours enabled · hourly email delivery

Preferences must be versioned, validated and resolved consistently across devices and Books.

### PART XXVIII — CONSENT AND SUBSCRIPTIONS

### 46\. Communication consent

```text
src/consent/
├── mod.rs
├── communication_consent.rs
├── consent_reference.rs
├── consent_purpose.rs
├── consent_scope.rs
├── consent_verification_binding.rs
├── consent_withdrawal_binding.rs
├── communication_eligibility.rs
├── mandatory_communication_policy.rs
└── consent_evidence.rs

src/subscriptions/
├── mod.rs
├── notification_subscription.rs
├── subscription_context.rs
├── category_subscription.rs
├── subject_subscription.rs
├── topic_subscription.rs
├── subscription_activation.rs
├── subscription_cancellation.rs
├── unsubscribe.rs
└── subscription_history.rs
```

Notification subscriptions are not paid Vimbai subscriptions.

Monetization remains authoritative for commercial subscriptions and entitlements.

Optional communication, marketing communication and essential service communication must remain distinguishable. Mandatory communication policies must not be abused to bypass consent.

### PART XXIX — QUIET HOURS

### 47\. Timezone-aware attention management

```text
src/quiet_hours/
├── mod.rs
├── quiet_hours_policy.rs
├── quiet_hours_window.rs
├── timezone_binding.rs
├── recurring_window.rs
├── overnight_window.rs
├── daylight_saving_binding.rs
├── quiet_hours_evaluation.rs
├── permitted_override.rs
├── deferred_delivery.rs
└── quiet_hours_evidence.rs
```

The current implementation stores quiet hours without enforcing them.

Production Notifications must respect quiet hours using the recipient's applicable timezone and communication policy.

### PART XXX — DIGESTS AND BATCHING

### 48\. Consolidated communication

```text
src/digests/
├── mod.rs
├── digest.rs
├── digest_identity.rs
├── digest_policy.rs
├── digest_window.rs
├── digest_recipient.rs
├── digest_selection.rs
├── digest_grouping.rs
├── digest_content.rs
├── digest_rendering.rs
├── digest_commitment.rs
├── digest_delivery.rs
└── digest_receipt.rs

src/batching/
├── mod.rs
├── batch_request.rs
├── batch_identity.rs
├── batch_policy.rs
├── batch_partition.rs
├── batch_processing.rs
├── batch_checkpoint.rs
├── batch_progress.rs
├── partial_batch_outcome.rs
├── batch_recovery.rs
└── batch_receipt.rs
```

The existing 60-minute email batching default shall become an explicit configurable policy.

A digest must not claim that every included financial event has been independently verified by Notifications.

### PART XXXI — NOTIFICATION GROUPING

### 49\. Prevent notification overload

```text
src/grouping/
├── mod.rs
├── notification_group.rs
├── group_identity.rs
├── grouping_policy.rs
├── subject_grouping.rs
├── conversation_grouping.rs
├── event_grouping.rs
├── temporal_grouping.rs
├── source_grouping.rs
├── group_summary.rs
├── group_lifecycle.rs
└── group_statistics.rs
```

For example, twenty comments on the same invoice could be represented by a grouped notification while preserving the individual communication history.

Notifications grouping must not duplicate Alerts correlation or alter underlying financial records.

### PART XXXII — DEDUPLICATION

### 50\. Duplicate-safe communication

```text
src/deduplication/
├── mod.rs
├── deduplication_key.rs
├── deduplication_policy.rs
├── request_fingerprint.rs
├── recipient_fingerprint.rs
├── delivery_fingerprint.rs
├── duplicate_request.rs
├── duplicate_recipient.rs
├── duplicate_delivery.rs
├── conflicting_duplicate.rs
├── durable_deduplication.rs
└── deduplication_verification.rs
```

Repeated delivery of the same event must not generate unlimited identical notifications.

Different legitimate communications must not be merged merely because their message content is identical.

### PART XXXIII — SUPPRESSION AND FREQUENCY

### 51\. Communication fatigue prevention

```text
src/suppression/
├── mod.rs
├── suppression_policy.rs
├── suppression_context.rs
├── suppression_reason.rs
├── muted_category.rs
├── muted_subject.rs
├── muted_source.rs
├── suppression_window.rs
├── suppression_expiration.rs
├── mandatory_exception.rs
└── suppression_history.rs

src/frequency/
├── mod.rs
├── frequency_policy.rs
├── frequency_budget.rs
├── recipient_frequency.rs
├── channel_frequency.rs
├── source_frequency.rs
├── organisation_frequency.rs
├── frequency_evaluation.rs
├── frequency_deferral.rs
└── frequency_evidence.rs
```

Suppressing a notification does not resolve its associated alert, cancel an obligation or change a financial transaction.

### PART XXXIV — ACTIONABLE NOTIFICATIONS

### 52\. Authorised actions

```text
src/actions/
├── mod.rs
├── notification_action.rs
├── action_descriptor.rs
├── action_registry.rs
├── action_reference.rs
├── action_context.rs
│
├── navigation/
│   ├── mod.rs
│   ├── resource_navigation.rs
│   ├── book_navigation.rs
│   ├── workflow_navigation.rs
│   ├── alert_navigation.rs
│   └── safe_link_resolution.rs
│
├── execution/
│   ├── mod.rs
│   ├── action_request.rs
│   ├── action_authorisation.rs
│   ├── action_expiration.rs
│   ├── action_idempotency.rs
│   ├── action_dispatch_binding.rs
│   └── action_outcome_binding.rs
│
└── protection/
    ├── mod.rs
    ├── action_scope_guard.rs
    ├── stale_action_guard.rs
    ├── replay_guard.rs
    ├── link_validation.rs
    └── action_verification.rs
```

Approval required

Company Book · Illustrative notification

Supplier invoice INV-2026-0042 requires your review.

Invoice amount

USD 1,250.00

Open authorised approval request

The approval itself must be performed by Workflow or its authoritative approval service.

Opening or clicking a notification shall never independently approve a financial transaction.

### PART XXXV — READ AND ATTENTION RECEIPTS

### 53\. Recipient attention management

```text
src/attention/
├── mod.rs
├── attention_state.rs
├── read_state.rs
├── unread_state.rs
├── seen_state.rs
├── opened_state.rs
├── read_receipt.rs
├── read_history.rs
├── bulk_read_operation.rs
├── read_snapshot.rs
├── attention_reconciliation.rs
└── attention_verification.rs
```

The following must remain separate:

| Receipt               | Meaning                                           |
| --------------------- | ------------------------------------------------- |
| Request receipt       | Notification request accepted                     |
| Persistence receipt   | Notification durably stored                       |
| Dispatch receipt      | Delivery attempted                                |
| Provider receipt      | External provider accepted or reported an outcome |
| Delivery receipt      | Applicable delivery confirmation received         |
| Read receipt          | Recipient marked notification as read             |
| Action receipt        | Authoritative external operation completed        |
| Alert acknowledgement | Recipient acknowledged an underlying alert        |

An email open-tracking signal is not reliable proof that a person read or understood a message. Such tracking should not be enabled by default.

### PART XXXVI — EVENTS INTEGRATION

### 54\. Event-driven communication

```text
src/event_binding/
├── mod.rs
├── event_subscription_binding.rs
├── event_notification_mapping.rs
├── event_schema_binding.rs
├── event_provenance_binding.rs
├── event_checkpoint_binding.rs
├── event_replay_binding.rs
├── event_deduplication_binding.rs
├── realtime_delivery_binding.rs
├── publication_binding.rs
└── event_reconciliation.rs
```

Events shall own WebSockets, subscriptions, event distribution and replay infrastructure.

Notifications shall not implement another event broker.

### 55\. Notification-owned event catalogue

```text
src/events/
├── mod.rs
├── notification_requested.rs
├── notification_committed.rs
├── notification_scheduled.rs
├── notification_queued.rs
├── notification_dispatched.rs
├── notification_delivered.rs
├── notification_failed.rs
├── notification_expired.rs
├── notification_cancelled.rs
├── notification_read.rs
├── notification_archived.rs
├── preference_changed.rs
├── template_revised.rs
└── publication_binding.rs
```

Example event names:

```text
notifications.request.accepted
notifications.notification.committed
notifications.delivery.attempted
notifications.delivery.confirmed
notifications.delivery.failed
notifications.inbox.read
notifications.preferences.changed
```

Events owns the distribution mechanism. Notifications owns the meaning of these events.

### PART XXXVII — ALERTS INTEGRATION

### 56\. Attention-driven communication

```text
src/alert_binding/
├── mod.rs
├── alert_notification_request.rs
├── alert_reference.rs
├── alert_severity_binding.rs
├── alert_assignment_binding.rs
├── alert_escalation_binding.rs
├── alert_reminder_binding.rs
├── alert_resolution_binding.rs
├── alert_reopening_binding.rs
└── alert_delivery_receipt.rs
```

Alerts shall determine when a condition requires attention, who is responsible and whether escalation is necessary.

Notifications shall determine the permitted communication channels and delivery arrangements.

### PART XXXVIII — WORKFLOW INTEGRATION

### 57\. Expansion of existing workflow notifications

```text
src/workflow_binding/
├── mod.rs
├── workflow_reference.rs
├── workflow_notification.rs
├── workflow_started.rs
├── workflow_paused.rs
├── workflow_resumed.rs
├── workflow_completed.rs
├── workflow_failed.rs
├── workflow_cancelled.rs
├── workflow_assignment.rs
├── workflow_deadline.rs
├── workflow_participant_binding.rs
└── workflow_evidence.rs
```

The existing mapping that classifies all non-completed workflow events as failures must be corrected.

### PART XXXIX — APPROVAL INTEGRATION

### 58\. Expansion of existing approval communication

```text
src/approval_binding/
├── mod.rs
├── approval_reference.rs
├── approval_requested.rs
├── approval_assigned.rs
├── approval_reminder.rs
├── approval_escalated.rs
├── approval_approved.rs
├── approval_rejected.rs
├── approval_withdrawn.rs
├── approval_expired.rs
├── approval_commented.rs
├── approver_resolution_binding.rs
├── requester_resolution_binding.rs
└── approval_evidence.rs
```

The authoritative approval service must supply the actual requester, approvers, decision and approval state.

Notifications must not accept arbitrary client assertions as proof of approval.

### PART XL — COLLABORATION

### 59\. Collaboration communication

```text
src/collaboration_binding/
├── mod.rs
├── comment_notification.rs
├── mention_notification.rs
├── invitation_notification.rs
├── membership_notification.rs
├── assignment_notification.rs
├── shared_resource_notification.rs
├── conversation_reference.rs
├── participant_binding.rs
└── collaboration_evidence.rs
```

Notifications must not become an independent messaging, discussion or collaboration database.

It communicates changes from the authoritative collaboration component.

### PART XLI — FINANCIAL COMMUNICATION

### 60\. Financial notification bindings

```text
src/financial/
├── mod.rs
├── financial_notification_context.rs
├── financial_content_reference.rs
│
├── ledger/
│   ├── mod.rs
│   ├── transaction_recorded.rs
│   ├── transaction_reversed.rs
│   ├── commitment_reference.rs
│   └── ledger_evidence_binding.rs
│
├── accounting/
│   ├── mod.rs
│   ├── statement_available.rs
│   ├── report_available.rs
│   ├── reconciliation_update.rs
│   └── accounting_evidence_binding.rs
│
├── obligations/
│   ├── mod.rs
│   ├── receivable_notification.rs
│   ├── payable_notification.rs
│   ├── obligation_reminder.rs
│   └── settlement_notification.rs
│
└── monetary/
    ├── mod.rs
    ├── money_binding.rs
    ├── currency_binding.rs
    ├── amount_display.rs
    ├── precision_binding.rs
    └── monetary_content_validation.rs
```

### 61\. Financial correctness requirements

Notifications must reuse `vimbai_common::Money` and Vimbai's established six-decimal monetary wire policy.

It must preserve the distinction between:

* Transaction recorded.

* Transaction committed.

* Payment reported.

* Payment externally confirmed.

* Settlement completed.

* Transaction reversed.

* Transaction pending.

* Transaction rejected.

A notification saying money was received must not be generated as a confirmed fact merely because someone submitted a screenshot or created a payment record.

Notifications must never directly post, reverse or modify ledger entries.

### PART XLII — SECURITY COMMUNICATION

### 62\. Security and identity notifications

```text
src/security_binding/
├── mod.rs
├── security_notification.rs
├── authenticated_device_signal.rs
├── suspicious_access_signal.rs
├── credential_change_signal.rs
├── credential_expiration_signal.rs
├── recovery_signal.rs
├── security_incident_reference.rs
├── mandatory_security_communication.rs
└── security_evidence.rs

src/identity_binding/
├── mod.rs
├── identity_reference.rs
├── contact_verification_reference.rs
├── account_lifecycle_signal.rs
├── identity_verification_signal.rs
├── authentication_challenge_binding.rs
└── identity_evidence.rs
```

Identity remains responsible for creating authentication challenges, verification codes and recovery credentials.

Notifications may deliver authorised challenge content but must not generate or validate authentication credentials independently.

Sensitive authentication content must not be unnecessarily retained in ordinary inbox history or logs.

### PART XLIII — INTELLIGENCE INTEGRATION

### 63\. Context-aware communication

```text
src/intelligence_binding/
├── mod.rs
├── relevance_signal.rs
├── communication_timing_signal.rs
├── attention_preference_signal.rs
├── summarisation_binding.rs
├── translation_binding.rs
├── recommendation_reference.rs
├── confidence_binding.rs
├── intelligence_feedback.rs
└── intelligence_evidence.rs
```

Intelligence may recommend communication timing, grouping, summaries and relevance.

Notifications shall enforce deterministic communication policies.

An intelligent recommendation must not silently override mandatory notifications, recipient consent or confidentiality requirements.

### PART XLIV — ZERO-TRUST SECURITY

### 64\. Notification security infrastructure

```text
src/security/
├── mod.rs
├── notification_security_context.rs
├── authenticated_producer_binding.rs
├── trusted_recipient_binding.rs
│
├── authorisation/
│   ├── mod.rs
│   ├── request_authorisation.rs
│   ├── recipient_authorisation.rs
│   ├── content_authorisation.rs
│   ├── delivery_authorisation.rs
│   ├── inbox_authorisation.rs
│   ├── template_authorisation.rs
│   ├── preference_authorisation.rs
│   └── broadcast_authorisation.rs
│
├── controls/
│   ├── mod.rs
│   ├── rbac_binding.rs
│   ├── abac_binding.rs
│   ├── cross_scope_guard.rs
│   ├── producer_impersonation_guard.rs
│   ├── recipient_impersonation_guard.rs
│   ├── spam_guard.rs
│   ├── phishing_guard.rs
│   ├── malicious_link_guard.rs
│   ├── template_injection_guard.rs
│   └── replay_guard.rs
│
└── protection/
    ├── mod.rs
    ├── encryption_binding.rs
    ├── integrity_binding.rs
    ├── signature_binding.rs
    ├── secret_reference_binding.rs
    ├── callback_verification_binding.rs
    └── security_evidence.rs
```

Notifications shall enforce communication-specific invariants while consuming authoritative security decisions from Security and Access Control.

Webhook endpoints must be validated by appropriate integration security controls to prevent unauthorised internal network access and data exfiltration.

### PART XLV — PRIVACY

### 65\. Confidential communication

```text
src/privacy/
├── mod.rs
├── notification_data_classification.rs
├── content_minimisation.rs
├── metadata_minimisation.rs
├── recipient_privacy.rs
├── channel_disclosure_policy.rs
├── lock_screen_privacy.rs
├── sensitive_content_projection.rs
├── redaction_binding.rs
├── pseudonymisation_binding.rs
├── tracking_preference.rs
├── data_residency_binding.rs
├── retention_binding.rs
├── legal_hold_binding.rs
└── privacy_evidence.rs
```

A confidential payroll notification may say that a payslip is available without exposing the employee's salary on a device lock screen.

Similarly, a security notification should not unnecessarily expose recovery credentials or private account details.

Vimbai should support privacy-preserving push messages containing only an opaque notification reference, allowing the authenticated application to retrieve the authorised content.

### PART XLVI — TENANT AND BOOK ISOLATION

### 66\. Multi-organisation communication boundaries

```text
src/isolation/
├── mod.rs
├── isolation_context.rs
├── tenant_scope_binding.rs
├── organisation_scope_binding.rs
├── department_scope_binding.rs
├── book_scope_binding.rs
├── personal_scope_binding.rs
├── platform_scope_binding.rs
├── scoped_notification_repository.rs
├── scoped_inbox_repository.rs
├── scoped_delivery_repository.rs
├── scoped_statistics.rs
├── resource_isolation_binding.rs
└── isolation_verification.rs
```

One organisation must not access another organisation's notification history, recipients, preferences or delivery evidence without explicit authority.

A compromised or overloaded organisation must not bring down communication services for every other organisation.

### PART XLVII — CONCURRENCY

### 67\. Concurrent notification operations

```text
src/concurrency/
├── mod.rs
├── expected_version.rs
├── notification_commit_guard.rs
├── recipient_copy_guard.rs
├── preference_revision_guard.rs
├── template_revision_guard.rs
├── delivery_claim.rs
├── delivery_attempt_guard.rs
├── read_transition_guard.rs
├── cancellation_guard.rs
├── expiration_guard.rs
├── fanout_guard.rs
├── fencing_binding.rs
├── conflict_resolution.rs
└── concurrency_verification.rs
```

| Concurrent scenario                          | Required result                  |
| -------------------------------------------- | -------------------------------- |
| Two workers process the same request         | One logical notification         |
| Two workers dispatch the same delivery       | Duplicate-safe dispatch          |
| Recipient reads from two devices             | Consistent attention state       |
| Concurrent preference updates                | No silent lost updates           |
| Notification cancelled during dispatch       | Explicit cancellation outcome    |
| Template revised during generation           | Defined template revision        |
| Recipient loses access before delivery       | Revalidation according to policy |
| Mark-all-read while new notifications arrive | Defined snapshot boundary        |
| Duplicate provider callback                  | No duplicate delivery transition |

### PART XLVIII — IDEMPOTENCY

### 68\. Duplicate-safe logical effects

```text
src/idempotency/
├── mod.rs
├── idempotency_key.rs
├── request_idempotency.rs
├── notification_idempotency.rs
├── recipient_copy_idempotency.rs
├── delivery_idempotency.rs
├── callback_idempotency.rs
├── read_operation_idempotency.rs
├── batch_idempotency.rs
├── action_idempotency.rs
├── conflicting_request.rs
└── idempotency_verification.rs
```

The same idempotency identity and equivalent request must recover the existing logical outcome.

The same identity with conflicting content must produce an explicit conflict.

### PART XLIX — OFFLINE-FIRST NOTIFICATIONS

### 69\. Local communication continuity

```text
src/offline/
├── mod.rs
├── offline_notification_context.rs
├── local_notification_generation.rs
├── local_inbox.rs
├── local_delivery_binding.rs
├── local_read_state.rs
├── local_preference_state.rs
├── local_reminder_binding.rs
├── deferred_external_delivery.rs
├── deferred_recipient_resolution.rs
├── offline_authority_binding.rs
├── offline_expiration.rs
├── synchronisation_binding.rs
└── reconnect_reconciliation.rs
```

Offline operation

Local notifications remain available without internet.

Local transaction confirmation

Available

Locally scheduled reminder

Available

Personal inbox history

Available

Remote email delivery

Deferred

Remote SMS delivery

Deferred

Remote organisation updates

Awaiting synchronisation

An offline user must be able to receive locally generated notifications, access retained inbox records and manage applicable preferences.

Remote communication must remain pending until actual delivery becomes possible.

Offline Sync remains responsible for replication.

### PART L — DISTRIBUTED NOTIFICATIONS

### 70\. Multi-node communication processing

```text
src/distributed/
├── mod.rs
├── distributed_notification_context.rs
├── delivery_partition.rs
├── recipient_partition.rs
├── delivery_authority.rs
│
├── coordination/
│   ├── mod.rs
│   ├── worker_assignment_binding.rs
│   ├── partition_ownership_binding.rs
│   ├── lease_binding.rs
│   ├── fencing_binding.rs
│   └── authority_transfer.rs
│
├── processing/
│   ├── mod.rs
│   ├── distributed_fanout.rs
│   ├── distributed_delivery.rs
│   ├── distributed_digest.rs
│   ├── distributed_checkpoint.rs
│   └── distributed_reconciliation.rs
│
└── verification/
    ├── mod.rs
    ├── authority_verification.rs
    ├── duplicate_dispatch_guard.rs
    ├── partition_verification.rs
    └── distributed_verification.rs
```

Runtime owns worker placement, scheduling, coordination and resource allocation.

Notifications owns the correctness of communication operations executed across those workers.

### PART LI — FEDERATION

### 71\. Communication across sovereign installations

```text
src/federation/
├── mod.rs
├── federation_context.rs
├── federated_notification_reference.rs
├── federated_recipient_reference.rs
├── exchange_agreement_binding.rs
├── inbound_notification.rs
├── outbound_notification.rs
├── origin_verification.rs
├── recipient_authority_validation.rs
├── disclosure_validation.rs
├── namespace_collision_guard.rs
├── forwarding_loop_guard.rs
├── federation_receipt.rs
└── federation_reconciliation.rs
```

Independent Vimbai installations should be able to exchange authorised communication without requiring all users to belong to one central Vimbai database.

Federated communication must respect local sovereignty, data residency, trust agreements and recipient consent.

### PART LII — RESILIENCE AND RECOVERY

### 72\. Failure isolation

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── degraded_delivery.rs
├── provider_unavailable.rs
├── connectivity_unavailable.rs
├── local_continuity.rs
├── dependency_health_binding.rs
├── circuit_breaker_binding.rs
├── bulkhead_binding.rs
├── failover_binding.rs
└── resilience_verification.rs

src/recovery/
├── mod.rs
├── recovery_context.rs
├── recovery_plan.rs
├── incomplete_notification.rs
├── incomplete_fanout.rs
├── interrupted_delivery.rs
├── uncertain_provider_outcome.rs
├── expired_delivery_claim.rs
├── missed_schedule_recovery.rs
├── pending_digest_recovery.rs
├── callback_reconciliation.rs
├── checkpoint_recovery.rs
└── recovery_verification.rs
```

| Failure                     | Required behaviour                                           |
| --------------------------- | ------------------------------------------------------------ |
| Email provider unavailable  | Preserve pending delivery                                    |
| Push provider unavailable   | Apply authorised fallback or defer                           |
| Database unavailable        | Do not fabricate successful persistence                      |
| Runtime restart             | Recover durable communication workloads                      |
| Power loss                  | Recover committed inbox records                              |
| Network partition           | Preserve local communication and pending external operations |
| Provider response lost      | Record uncertain outcome and reconcile                       |
| Duplicate provider callback | Apply idempotent transition                                  |
| Partial recipient fan-out   | Resume incomplete recipients                                 |
| Organisation overload       | Isolate affected workloads                                   |
| Recipient revoked           | Prevent unauthorised subsequent disclosure                   |

### PART LIII — BACKPRESSURE AND RESOURCE MANAGEMENT

### 73\. Global-scale notification processing

```text
src/backpressure/
├── mod.rs
├── notification_pressure.rs
├── delivery_pressure.rs
├── provider_pressure.rs
├── notification_storm_detection.rs
├── queue_budget_binding.rs
├── admission_control_binding.rs
├── scoped_throttling.rs
├── adaptive_batching.rs
├── delivery_coalescing.rs
├── overflow_policy.rs
└── pressure_recovery.rs

src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── generation_workload.rs
├── fanout_workload.rs
├── delivery_workload.rs
├── digest_workload.rs
├── scheduled_workload.rs
├── recovery_workload.rs
├── retention_workload.rs
├── resource_requirements.rs
├── checkpoint_contract.rs
├── cancellation_contract.rs
└── runtime_binding.rs
```

The crate must support resource-aware operation through bounded queues, streaming fan-out, adaptive batching, indexed queries and tenant-specific budgets.

No arbitrary hardcoded record limit shall determine correctness.

However, configurable resource and security limits are necessary to prevent denial-of-service attacks, uncontrolled memory usage and notification storms.

### PART LIV — STORAGE

### 74\. Notification-specific persistence contracts

```text
src/storage/
├── mod.rs
├── notification_record.rs
├── recipient_copy_record.rs
├── inbox_entry_record.rs
├── preference_record.rs
├── template_record.rs
├── template_revision_record.rs
├── delivery_record.rs
├── delivery_attempt_record.rs
├── delivery_receipt_record.rs
├── schedule_record.rs
├── digest_record.rs
├── subscription_record.rs
├── checkpoint_record.rs
├── repository_contract.rs
├── transaction_binding.rs
├── index_requirements.rs
└── storage_verification.rs
```

SQLite, PostgreSQL and other storage engines remain owned by Database.

Notifications shall define its persistence requirements without implementing another database engine.

Required storage capabilities include scoped uniqueness, transactional commitment, durable operation identities, conditional updates, stable pagination, retention support and recoverable delivery state.

### PART LV — QUERIES AND SEARCH

### 75\. Authorised notification retrieval

```text
src/queries/
├── mod.rs
├── notification_lookup.rs
├── inbox_query.rs
├── unread_query.rs
├── recipient_query.rs
├── category_query.rs
├── priority_query.rs
├── delivery_query.rs
├── scheduled_query.rs
├── failed_delivery_query.rs
├── historical_query.rs
├── template_query.rs
├── preference_query.rs
├── evidence_query.rs
├── search_binding.rs
├── pagination_binding.rs
└── authorised_projection.rs
```

Search must respect recipient ownership, Book boundaries, retention policies and applicable access decisions.

A unified query must not expose another person's inbox.

### PART LVI — STATISTICS AND COMMUNICATION QUALITY

### 76\. Notification-owned analytics

```text
src/statistics/
├── mod.rs
├── notification_counts.rs
├── unread_counts.rs
├── category_distribution.rs
├── priority_distribution.rs
├── channel_distribution.rs
├── delivery_statistics.rs
├── failure_statistics.rs
├── retry_statistics.rs
├── digest_statistics.rs
├── latency_statistics.rs
├── recipient_statistics.rs
└── statistics_freshness.rs

src/quality/
├── mod.rs
├── delivery_quality.rs
├── communication_relevance.rs
├── duplicate_rate.rs
├── notification_fatigue.rs
├── bounce_statistics.rs
├── provider_reliability.rs
├── preference_effectiveness.rs
├── template_quality.rs
└── quality_report.rs
```

Notifications owns communication statistics, not general financial analytics.

### 77\. Illustrative enterprise communication dashboard

### Notification operations

Illustrative data — not measured Vimbai performance

Delivery operations

### 100,000

Confirmed delivery

### 98.4%

Pending

### 1,100

Failed

### 500

Confirmed delivery by channel

In-app

60,000

Push

24,000

Email

10,000

SMS

3,400

Webhook

1,000

Delivery outcome

● Confirmed● Pending● Failed

Actual performance targets must be established through benchmarks and deployment-specific service objectives.

### PART LVII — OBSERVABILITY

### 78\. Operational communication health

```text
src/observability/
├── mod.rs
├── request_metrics.rs
├── generation_metrics.rs
├── fanout_metrics.rs
├── delivery_metrics.rs
├── provider_metrics.rs
├── retry_metrics.rs
├── queue_metrics.rs
├── schedule_metrics.rs
├── inbox_metrics.rs
├── latency_metrics.rs
├── tracing_binding.rs
└── diagnostics_binding.rs

src/health/
├── mod.rs
├── notification_service_health.rs
├── delivery_health.rs
├── provider_health.rs
├── storage_health_binding.rs
├── event_health_binding.rs
├── runtime_health_binding.rs
├── degraded_state.rs
├── readiness.rs
└── health_report.rs
```

The current hardcoded `active_connections: 0` must be replaced by authoritative Events information or an explicit unavailable outcome.

Monitoring data must not unnecessarily include confidential notification content.

### PART LVIII — EVIDENCE AND VERIFICATION

### 79\. Independently traceable communication

```text
src/evidence/
├── mod.rs
├── notification_evidence.rs
├── producer_evidence.rs
├── recipient_evidence.rs
├── authorisation_evidence.rs
├── preference_evidence.rs
├── template_revision_evidence.rs
├── generation_evidence.rs
├── dispatch_evidence.rs
├── delivery_evidence.rs
├── read_evidence.rs
├── cancellation_evidence.rs
├── expiration_evidence.rs
└── evidence_manifest.rs

src/verification/
├── mod.rs
├── verification_context.rs
├── producer_verification.rs
├── recipient_verification.rs
├── content_verification.rs
├── generation_verification.rs
├── delivery_verification.rs
├── provider_receipt_verification.rs
├── lifecycle_verification.rs
├── provenance_verification.rs
└── verification_receipt.rs
```

Every material communication should be able to answer:

* Who requested it?

* Why was it generated?

* Who was authorised to receive it?

* Which template revision was used?

* Which communication preferences applied?

* Which delivery attempts occurred?

* What did the provider actually confirm?

* Was it read or merely delivered?

* Was the underlying business action completed?

Audit remains responsible for independent assurance.

### PART LIX — RETENTION AND ARCHIVAL

### 80\. Communication history

```text
src/retention/
├── mod.rs
├── retention_policy.rs
├── retention_class.rs
├── retention_context.rs
├── retention_eligibility.rs
├── recipient_deletion.rs
├── legal_hold_binding.rs
├── evidence_dependency.rs
├── expiration.rs
├── authorised_removal.rs
└── retention_evidence.rs

src/archival/
├── mod.rs
├── notification_archive.rs
├── delivery_archive.rs
├── template_revision_archive.rs
├── archive_manifest.rs
├── archive_storage_binding.rs
├── archive_retrieval.rs
└── archive_verification.rs
```

Deleting a notification from an inbox must not delete the underlying ledger transaction, workflow decision, alert or legally required delivery evidence.

Retention must be configurable and consistent with privacy rights and applicable legal obligations.

### PART LX — COMPLIANCE

### 81\. Communication compliance bindings

```text
src/compliance_binding/
├── mod.rs
├── communication_policy_binding.rs
├── consent_requirement_binding.rs
├── unsubscribe_requirement_binding.rs
├── mandatory_notice_binding.rs
├── communication_restriction_binding.rs
├── jurisdiction_binding.rs
├── data_residency_binding.rs
├── retention_requirement_binding.rs
└── compliance_evidence.rs
```

Compliance remains authoritative for regulatory interpretation.

Notifications shall enforce the communication restrictions and requirements supplied by applicable policies.

### PART LXI — SIMULATION

### 82\. Safe notification testing

```text
src/simulation/
├── mod.rs
├── simulation_context.rs
├── simulated_recipient.rs
├── simulated_provider.rs
├── simulated_delivery.rs
├── simulated_clock_binding.rs
├── template_preview.rs
├── preference_simulation.rs
├── delivery_plan_simulation.rs
├── fanout_estimation.rs
├── side_effect_guard.rs
└── simulation_report.rs
```

Organisations should be able to preview communication templates, estimate recipient volumes and simulate delivery policies before activation.

Simulation must never send real external communications or execute authoritative business actions.

### PART LXII — CONFIGURATION AND POLICIES

### 83\. Versioned policy infrastructure

```text
src/policies/
├── mod.rs
├── notification_policy.rs
├── policy_registry.rs
├── policy_version.rs
├── policy_resolution.rs
├── policy_validation.rs
│
├── communication/
│   ├── mod.rs
│   ├── channel_policy.rs
│   ├── provider_policy.rs
│   ├── recipient_policy.rs
│   ├── priority_policy.rs
│   └── delivery_policy.rs
│
├── attention/
│   ├── mod.rs
│   ├── preference_policy.rs
│   ├── quiet_hours_policy.rs
│   ├── digest_policy.rs
│   ├── suppression_policy.rs
│   └── frequency_policy.rs
│
├── reliability/
│   ├── mod.rs
│   ├── retry_policy.rs
│   ├── fallback_policy.rs
│   ├── expiration_policy.rs
│   └── recovery_policy.rs
│
└── governance/
    ├── mod.rs
    ├── mandatory_communication_policy.rs
    ├── consent_policy_binding.rs
    ├── privacy_policy_binding.rs
    ├── security_policy_binding.rs
    └── retention_policy.rs
```

Canonical policy definitions must exist only once.

Subsystems shall consume those definitions rather than create competing versions of the same policy.

### PART LXIII — BOOK PROFILES

### 84\. Universal Book support

```text
notifications/profiles/
├── profile.schema.json
│
├── personal/
│   ├── default.json
│   └── personal_financial.json
├── household/
│   ├── default.json
│   └── shared_obligations.json
├── community/
│   ├── default.json
│   └── member_communication.json
├── sole_trader/
│   └── default.json
├── partnership/
│   └── default.json
├── company/
│   ├── default.json
│   └── departmental.json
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

| Book          | Possible communication                                |
| ------------- | ----------------------------------------------------- |
| Personal      | Bills, transaction confirmations and security updates |
| Household     | Shared expenses and household obligations             |
| Community     | Contributions, meetings and membership updates        |
| Sole trader   | Customer invoices and stock reminders                 |
| Partnership   | Partner approvals and capital updates                 |
| Company       | Departmental workflows and financial communication    |
| Cooperative   | Member contributions and distributions                |
| Non-profit    | Grants, reporting and donor communication             |
| Government    | Public-sector obligations and authorised notices      |
| International | Multilingual federated communication                  |

Adding a new Book must require only registration of its applicable communication capabilities and policies.

Notifications must not maintain a competing Book registry.

### PART LXIV — MONETIZATION BOUNDARIES

### 85\. Commercial entitlement integration

```text
src/entitlement_binding/
├── mod.rs
├── communication_entitlement.rs
├── channel_entitlement.rs
├── provider_entitlement.rs
├── feature_entitlement.rs
├── managed_delivery_entitlement.rs
├── communication_usage_binding.rs
└── entitlement_verification.rs
```

Consistent with Vimbai's Personal Basic offline-first model, local inboxes and local notifications should not inherently require managed cloud services.

Advanced managed delivery, commercial messaging channels and enterprise communication services may be subject to applicable entitlements.

Notifications must not implement subscription pricing, billing or payment processing.

Essential security and integrity communications should not be improperly withheld because a user has not purchased an optional communication feature.

### PART LXV — DEPLOYMENT PROFILES

### 86\. Hardware-adaptive operation

```text
notifications/profiles/deployment/
├── embedded.json
├── mobile_offline.json
├── desktop_local.json
├── single_server.json
├── enterprise_cluster.json
├── distributed.json
└── federated.json
```

Offline mobileLocal inbox, reminders and deferred remote delivery

DesktopLocal communication and self-hosted connectivity

Self-hosted serverOrganisation-controlled providers and communication policies

Enterprise clusterPartitioned delivery and isolated recipient workloads

Global federationAuthorised communication across independent installations

A small offline device should not need to initialise every external delivery provider or enterprise communication subsystem.

Capabilities must activate according to the deployment profile and available resources.

### PART LXVI — PORTABILITY

### 87\. Import and export

```text
src/import/
├── mod.rs
├── notification_history_import.rs
├── preference_import.rs
├── template_import.rs
├── subscription_import.rs
├── import_manifest.rs
├── provenance_validation.rs
├── identity_conflict.rs
├── import_validation.rs
└── import_receipt.rs

src/export/
├── mod.rs
├── inbox_export.rs
├── notification_history_export.rs
├── preference_export.rs
├── template_export.rs
├── delivery_evidence_export.rs
├── export_manifest.rs
├── disclosure_binding.rs
└── export_receipt.rs
```

Imported historical notifications must not automatically be delivered again.

Imported communication preferences must be validated against current identities, consent requirements and available channels.

### PART LXVII — INTEROPERABILITY

### 88\. Open communication contracts

```text
src/interoperability/
├── mod.rs
├── external_notification_contract.rs
├── external_channel_mapping.rs
├── external_provider_mapping.rs
├── external_priority_mapping.rs
├── external_receipt_mapping.rs
├── event_schema_binding.rs
├── interchange_validation.rs
└── interoperability_receipt.rs
```

Potential standards and protocols include:

| Standard or protocol | Application                                 |
| -------------------- | ------------------------------------------- |
| CloudEvents          | Notification event envelopes through Events |
| JSON Schema          | Machine-readable contracts                  |
| AsyncAPI             | Asynchronous communication interfaces       |
| RFC 3339             | Timestamp representation                    |
| ISO 8601             | Date and duration interchange               |
| BCP 47               | Language identification                     |
| E.164                | Telephone number representation             |
| SMTP                 | Email transport through adapters            |
| MIME                 | Email content representation                |
| Web Push             | Browser push delivery                       |
| OpenTelemetry        | Operational observability                   |

These are proposed interoperability targets, not verified existing implementations or compliance certifications.

### PART LXVIII — LEGACY MIGRATION

### 89\. Existing file migration

| Existing file        | Proposed destination                                                                     |
| -------------------- | ---------------------------------------------------------------------------------------- |
| src/lib.rs           | Stable public exports and crate boundaries                                               |
| src/notifications.rs | Generation, inboxes, preferences, templates, delivery, domain bindings and compatibility |

### 90\. Existing function migration

| Existing function        | Proposed destination                 |
| ------------------------ | ------------------------------------ |
| create_notification()    | generation/                          |
| create_notifications()   | batching/                            |
| inbox_of()               | inbox/queries/                       |
| mark_read()              | inbox/operations/mark_read.rs        |
| mark_all_read()          | inbox/operations/mark_all_read.rs    |
| delete_notification()    | inbox/operations/delete.rs           |
| save_preferences()       | preferences/                         |
| preferences_of()         | preferences/resolution/              |
| notification_templates() | templates/template_registry.rs       |
| template_held()          | templates/                           |
| send_from_template()     | generation/ and templates/rendering/ |
| notify_workflow()        | workflow_binding/                    |
| notify_approval()        | approval_binding/                    |
| notification_totals()    | statistics/                          |
| send()                   | Generation, fan-out and delivery     |
| notice_fields()          | Request and content validation       |
| notice_answer()          | Authorised notification projection   |
| preferences_answer()     | Authorised preference projection     |
| interval_of()            | Configurable batching policy         |
| template_named()         | Versioned template lookup            |
| is_read()                | Recipient attention state            |

### 91\. Persistent record migration

```text
src/migration/
├── mod.rs
├── legacy_notification.rs
├── legacy_preference.rs
├── legacy_notification_type.rs
├── legacy_priority.rs
├── legacy_channel.rs
├── legacy_status.rs
├── legacy_recipient_copy.rs
├── legacy_sender.rs
├── legacy_recipient_list.rs
├── legacy_metadata.rs
├── legacy_action_url.rs
├── legacy_schedule.rs
├── legacy_expiration.rs
├── legacy_template.rs
├── legacy_quiet_hours.rs
├── legacy_email_batching.rs
├── legacy_workflow_mapping.rs
├── legacy_delivery_evidence.rs
├── historical_evidence_preservation.rs
├── migration_validation.rs
└── migration_receipt.rs
```

### Critical migration requirement

Existing records marked `sent` must not automatically become confirmed email, SMS, webhook or push deliveries.

The current implementation proves that recipient inbox copies were created. It does not prove external communication occurred.

Historical delivery states must preserve this distinction.

### 92\. Compatibility layer

```text
src/compatibility/
├── mod.rs
├── legacy_notification_exports.rs
├── legacy_notification_contract.rs
├── legacy_inbox_contract.rs
├── legacy_preference_contract.rs
├── legacy_template_contract.rs
├── legacy_status_mapping.rs
├── legacy_channel_mapping.rs
├── legacy_statistics_response.rs
├── legacy_service_routes.rs
├── contract_version.rs
├── deprecation.rs
└── compatibility_verification.rs
```

Existing consumers must be reconciled before public exports are removed.

Compatibility must not permanently preserve misleading delivery states or insecure recipient handling.

### PART LXIX — MACHINE-READABLE CONTRACTS

### 93\. Contract directory

```text
notifications/contracts/
├── notification.schema.json
├── notification-request.schema.json
├── notification-type.schema.json
├── notification-category.schema.json
├── notification-priority.schema.json
├── notification-content.schema.json
├── recipient.schema.json
├── recipient-set.schema.json
├── recipient-copy.schema.json
├── inbox-entry.schema.json
├── notification-channel.schema.json
├── channel-capability.schema.json
├── provider-descriptor.schema.json
├── delivery-plan.schema.json
├── delivery-request.schema.json
├── delivery-attempt.schema.json
├── delivery-outcome.schema.json
├── delivery-receipt.schema.json
├── provider-receipt.schema.json
├── notification-schedule.schema.json
├── notification-expiration.schema.json
├── notification-preference.schema.json
├── quiet-hours-policy.schema.json
├── digest-policy.schema.json
├── notification-digest.schema.json
├── notification-template.schema.json
├── template-revision.schema.json
├── template-variable.schema.json
├── communication-consent.schema.json
├── notification-subscription.schema.json
├── notification-action.schema.json
├── action-receipt.schema.json
├── read-receipt.schema.json
├── fanout-plan.schema.json
├── fanout-receipt.schema.json
├── batch-receipt.schema.json
├── retry-policy.schema.json
├── fallback-policy.schema.json
├── suppression-policy.schema.json
├── frequency-policy.schema.json
├── retention-policy.schema.json
├── notification-evidence.schema.json
├── notification-statistics.schema.json
├── notification-profile.schema.json
└── operation-outcome.schema.json
```

Every contract must define its ownership, version, validation rules, scope, invariants, compatibility and failure semantics.

### PART LXX — TESTING

### 94\. Comprehensive verification structure

```text
notifications/tests/
├── conformance/
├── integration/
├── foundation/
├── registry/
├── classification/
├── priority/
├── requests/
├── generation/
├── recipients/
├── fanout/
├── inbox/
├── lifecycle/
├── content/
├── templates/
├── localisation/
├── accessibility/
├── channels/
│   ├── in_app/
│   ├── email/
│   ├── sms/
│   ├── push/
│   ├── webhook/
│   ├── messaging/
│   └── custom/
├── providers/
├── endpoints/
├── planning/
├── delivery/
├── retry/
├── fallback/
├── scheduling/
├── reminders/
├── expiration/
├── cancellation/
├── preferences/
├── consent/
├── subscriptions/
├── quiet_hours/
├── digests/
├── batching/
├── grouping/
├── deduplication/
├── suppression/
├── frequency/
├── actions/
├── attention/
├── event_binding/
├── alert_binding/
├── workflow_binding/
├── approval_binding/
├── collaboration_binding/
├── financial/
├── security_binding/
├── identity_binding/
├── intelligence_binding/
├── security/
├── privacy/
├── isolation/
├── concurrency/
├── idempotency/
├── offline/
├── distributed/
├── federation/
├── resilience/
├── recovery/
├── backpressure/
├── workloads/
├── storage/
├── queries/
├── statistics/
├── quality/
├── observability/
├── health/
├── evidence/
├── verification/
├── retention/
├── archival/
├── compliance_binding/
├── simulation/
├── policies/
├── entitlement_binding/
├── interoperability/
├── migration/
├── compatibility/
├── property_based/
├── model_based/
├── fault_injection/
└── scale/
```

### 95\. Benchmarks

```text
notifications/benches/
├── request_validation.rs
├── recipient_resolution.rs
├── notification_generation.rs
├── recipient_fanout.rs
├── template_rendering.rs
├── preference_resolution.rs
├── delivery_planning.rs
├── delivery_dispatch.rs
├── concurrent_delivery.rs
├── duplicate_detection.rs
├── inbox_query.rs
├── unread_count.rs
├── bulk_read.rs
├── digest_generation.rs
├── notification_grouping.rs
├── scheduled_delivery.rs
├── delivery_recovery.rs
├── provider_failover.rs
├── notification_storm_handling.rs
├── tenant_isolation.rs
├── distributed_fanout.rs
└── offline_notification.rs
```

### 96\. Mandatory acceptance criteria

| Scenario                        | Required outcome                             |
| ------------------------------- | -------------------------------------------- |
| Duplicate notification request  | No duplicate logical notification            |
| Duplicate recipient             | One intended recipient copy                  |
| Invalid recipient               | Explicit rejection or partial outcome        |
| Unauthorised recipient          | No information disclosed                     |
| Recipient loses access          | Applicable delivery revalidation             |
| Missing template variable       | Explicit validation failure                  |
| Malicious template content      | Safely rejected or escaped                   |
| Workflow started                | Not classified as failed                     |
| Unknown approval event          | Explicit validation failure                  |
| Future scheduled notification   | Not dispatched prematurely                   |
| Expired notification            | No unauthorised new delivery                 |
| Quiet hours active              | Delivery deferred according to policy        |
| Email disabled                  | No optional email delivery                   |
| Email batching enabled          | Applicable digest generated                  |
| Provider unavailable            | Recoverable delivery state                   |
| Provider response uncertain     | No fabricated delivery confirmation          |
| Duplicate callback              | Idempotent outcome                           |
| Partial fan-out                 | Recover incomplete recipient copies          |
| More than 1,000 inbox records   | Complete scoped retrieval                    |
| Mark-all-read on large inbox    | Correct snapshot-based operation             |
| Concurrent preference updates   | No silent lost revision                      |
| Offline device                  | Local communication remains functional       |
| Notification deleted            | Underlying financial record preserved        |
| Notification action selected    | Authoritative service revalidates permission |
| Recipient list confidential     | No unauthorised disclosure                   |
| Organisation notification storm | Isolated and bounded workloads               |
| External channel unconfigured   | Explicit unavailable outcome                 |
| Unsafe Rust                     | Prohibited                                   |

### PART LXXI — FUNDAMENTAL GUARANTEES

### 97\. Required engineering characteristics

| Guarantee             | Notifications interpretation                                              |
| --------------------- | ------------------------------------------------------------------------- |
| Atomicity             | Required local notification state commits consistently                    |
| Consistency           | Recipient copies, delivery states and preferences remain valid            |
| Isolation             | Tenant, organisation, Book and recipient boundaries remain protected      |
| Durability            | Committed communication records survive applicable failures               |
| Immutability          | Material delivery evidence and historical revisions remain traceable      |
| Determinism           | Equivalent policies and evidence produce reproducible communication plans |
| Idempotency           | Repeated requests do not duplicate logical effects                        |
| Traceability          | Every material communication has explainable provenance                   |
| Recoverability        | Interrupted generation and delivery can recover                           |
| Extensibility         | New communication channels require no engine rewrite                      |
| Confidentiality       | Content is disclosed only as authorised                                   |
| Sovereignty           | Independent installations control their communication infrastructure      |
| Resilience            | Provider and organisation failures remain isolated                        |
| Temporal correctness  | Scheduling, delivery and expiration remain distinguishable                |
| Financial integrity   | Notifications cannot fabricate financial truth                            |
| Accessibility         | Communication supports diverse recipient needs                            |
| Resource adaptability | Workloads adapt to available hardware                                     |
| Delivery honesty      | Persistence is never misrepresented as external delivery                  |
| Portability           | Authorised communication data can be exported and migrated                |

### PART LXXII — DOCUMENTATION

### 98\. Documentation directory

```text
notifications/docs/
├── architecture/
│   ├── overview.md
│   ├── platform-boundaries.md
│   ├── notification-model.md
│   ├── recipient-model.md
│   ├── request-model.md
│   ├── generation-model.md
│   ├── fanout-model.md
│   ├── inbox-model.md
│   ├── lifecycle-model.md
│   ├── content-model.md
│   ├── template-engine.md
│   ├── localisation.md
│   ├── accessibility.md
│   ├── channel-architecture.md
│   ├── provider-architecture.md
│   ├── delivery-planning.md
│   ├── delivery-orchestration.md
│   ├── delivery-evidence.md
│   ├── retry-and-fallback.md
│   ├── scheduling.md
│   ├── reminders.md
│   ├── preferences.md
│   ├── consent.md
│   ├── quiet-hours.md
│   ├── digests-and-batching.md
│   ├── notification-grouping.md
│   ├── deduplication.md
│   ├── suppression.md
│   ├── actionable-notifications.md
│   ├── events-integration.md
│   ├── alerts-integration.md
│   ├── workflow-integration.md
│   ├── ledger-integration.md
│   ├── intelligence-integration.md
│   ├── security-model.md
│   ├── privacy-model.md
│   ├── tenant-isolation.md
│   ├── concurrency.md
│   ├── idempotency.md
│   ├── offline-notifications.md
│   ├── distributed-notifications.md
│   ├── federation.md
│   ├── resource-management.md
│   ├── recovery-model.md
│   └── communication-quality.md
│
├── subsystems/
├── files/
├── contracts/
├── schemas/
├── policies/
├── profiles/
├── templates/
├── standards/
├── migration/
├── operations/
└── verification/
```

### 99\. Independent per-file engineering contracts

Every implementation file must have an independent design contract containing:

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
NOTIFICATION_INVARIANTS
RECIPIENT_INVARIANTS
DELIVERY_INVARIANTS
MONETARY_INVARIANTS
SECURITY_REQUIREMENTS
PRIVACY_REQUIREMENTS
CONSENT_REQUIREMENTS
CONCURRENCY
IDEMPOTENCY
TEMPORAL_REQUIREMENTS
RESOURCE_REQUIREMENTS
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
IMPLEMENTATION_REQUIREMENTS
VERIFICATION_REQUIREMENTS
FREEZE_CRITERIA
```

No empty implementation, placeholder delivery provider or fabricated delivery receipt shall satisfy production acceptance.

### PART LXXIII — CONSOLIDATED TARGET STRUCTURE

### 100\. Complete proposed Notifications crate

```text
rust/crates/platform/notifications/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── NOTIFICATIONS-DESIGN.md
├── CHANGELOG.md
│
├── contracts/
├── schemas/
├── registry/
├── policies/
├── profiles/
├── templates/
├── locales/
├── fixtures/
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
│   ├── classification/
│   ├── priority/
│   ├── requests/
│   ├── generation/
│   ├── recipients/
│   ├── fanout/
│   ├── inbox/
│   ├── lifecycle/
│   ├── content/
│   ├── templates/
│   ├── localisation/
│   ├── accessibility/
│   ├── channels/
│   ├── providers/
│   ├── endpoints/
│   ├── planning/
│   ├── delivery/
│   ├── retry/
│   ├── fallback/
│   ├── scheduling/
│   ├── reminders/
│   ├── expiration/
│   ├── cancellation/
│   ├── preferences/
│   ├── consent/
│   ├── subscriptions/
│   ├── quiet_hours/
│   ├── digests/
│   ├── batching/
│   ├── grouping/
│   ├── deduplication/
│   ├── suppression/
│   ├── frequency/
│   ├── actions/
│   ├── attention/
│   ├── event_binding/
│   ├── events/
│   ├── alert_binding/
│   ├── workflow_binding/
│   ├── approval_binding/
│   ├── collaboration_binding/
│   ├── financial/
│   ├── security_binding/
│   ├── identity_binding/
│   ├── intelligence_binding/
│   ├── security/
│   ├── privacy/
│   ├── isolation/
│   ├── concurrency/
│   ├── idempotency/
│   ├── offline/
│   ├── distributed/
│   ├── federation/
│   ├── resilience/
│   ├── recovery/
│   ├── backpressure/
│   ├── workloads/
│   ├── storage/
│   ├── queries/
│   ├── statistics/
│   ├── quality/
│   ├── observability/
│   ├── health/
│   ├── evidence/
│   ├── verification/
│   ├── retention/
│   ├── archival/
│   ├── compliance_binding/
│   ├── simulation/
│   ├── policies/
│   ├── entitlement_binding/
│   ├── import/
│   ├── export/
│   ├── interoperability/
│   ├── migration/
│   └── compatibility/
│
├── tests/
├── benches/
└── examples/
```

These are logical subsystem boundaries. Closely related modules must be consolidated where separate implementations would duplicate canonical types or algorithms.

The number of files is not itself a production-readiness metric.

### PART LXXIV — IMPLEMENTATION ROADMAP

### 101\. Dependency-first implementation sequence

* Repository reconciliation — Inspect existing consumers, database contracts, governance requirements and neighbouring crate designs.

* Canonical foundations — Establish typed notifications, recipients, delivery operations and outcomes.

* Security corrections — Validate producers, recipients, scope, content and action references.

* Persistent state corrections — Separate inbox creation from external delivery confirmation.

* Dynamic registries — Replace fixed notification types, channels and templates.

* Durable generation and fan-out — Implement duplicate-safe creation and recoverable recipient distribution.

* Inbox expansion — Implement complete pagination, accurate statistics and consistent attention states.

* Preferences — Enforce channel choices, quiet hours, consent and frequency policies.

* Templates and localisation — Implement versioned, validated and safe content generation.

* Delivery orchestration — Integrate channel and provider contracts.

* Scheduling and digests — Implement deferred communication, recurring reminders and batching.

* Retries and recovery — Handle partial delivery, uncertain outcomes and provider failures.

* Platform integration — Connect Events, Alerts, Workflow, Identity and Security.

* Financial communication — Connect authoritative domain and ledger evidence.

* Offline and distributed operation — Establish local continuity and recoverable distributed workloads.

* Federation and sovereignty — Enable authorised communication across independent installations.

* Migration and compatibility — Preserve existing inboxes, preferences and historical evidence.

* Production assurance — Complete per-file contracts, conformance tests, benchmarks and readiness assessment.

### PART LXXV — ULTIMATE CAPABILITIES

### 102\. Target communication capabilities

Universal notification engine

Dynamic notification types

Dynamic channel registration

Provider independence

Recipient-owned inboxes

Unified personal inbox

Book-specific inboxes

Authoritative recipient resolution

Large-scale recipient fan-out

Durable notification generation

Delivery lifecycle management

Delivery receipts

Read receipts

Action receipts

Scheduled delivery

Recurring reminders

Email delivery integration

SMS delivery integration

Push delivery integration

Webhook integration

Messaging integration

Local notifications

Communication preferences

Quiet hours

Digest generation

Email batching

Notification grouping

Deduplication

Frequency management

Consent enforcement

Subscription management

Safe template rendering

Versioned templates

Multilingual communication

Accessibility

Actionable notifications

Events integration

Alerts integration

Workflow integration

Approval integration

Financial communication

Ledger evidence binding

Intelligence integration

Security communication

Zero-trust enforcement

Privacy protection

Recipient isolation

Tenant isolation

Book isolation

Offline-first operation

Distributed delivery

Federation

Self-hosting

Provider failover

Recoverable retries

Notification storm protection

Adaptive resource management

Crash recovery

Historical evidence

Independent verification

Communication analytics

Safe Rust

These are target capabilities, not existing implementation claims.

### PART LXXVI — FINAL ARCHITECTURAL POSITION

### 103\. Notifications within Vimbai

Ledger Core

Business domains

Alerts

Workflow

Security

Events

### Vimbai Notifications

Universal communication infrastructure

Resolve · Personalise · Schedule · Deliver · Verify · Recover

In-app inbox

Email

SMS

Push

Webhook

Messaging

Desktop

Voice

Custom

Shared infrastructure

Database

Runtime

Integrations

Identity

Access Control

Tenancy

Offline Sync

Common

Monetization

### 104\. Definitive ownership

| Question                                     | Authoritative owner                                 |
| -------------------------------------------- | --------------------------------------------------- |
| Did a financial transaction commit?          | Ledger Core                                         |
| What does the transaction mean?              | Accounting                                          |
| What happened?                               | Authoritative domain and Events                     |
| Does something require attention?            | Alerts                                              |
| Who is responsible for resolving an alert?   | Alerts                                              |
| Who is authorised to access the information? | Security and Access Control                         |
| Who is the recipient?                        | Identity and Tenancy                                |
| How should the recipient be informed?        | Notifications                                       |
| When should communication occur?             | Notifications using Runtime                         |
| Which communication channel is appropriate?  | Notifications                                       |
| How is the external provider contacted?      | Integrations and adapters                           |
| Was delivery confirmed?                      | Notifications using authoritative provider evidence |
| Was the message read?                        | Notifications                                       |
| Was the underlying approval completed?       | Authoritative approval service                      |
| Which worker executes delivery?              | Runtime                                             |
| How is communication state persisted?        | Database                                            |
| How is communication state replicated?       | Offline Sync                                        |
| Who independently verifies the system?       | Audit                                               |

### PART LXXVII — FINAL REPOSITORY ASSESSMENT

### 105\. Verification status

| Requirement                           | Status                         |
| ------------------------------------- | ------------------------------ |
| Actual Notifications directory        | Verified                       |
| Existing Cargo.toml                   | Inspected                      |
| Existing lib.rs                       | Inspected                      |
| Existing notifications.rs             | Inspected in two sections      |
| Existing persistent record kinds      | 2 confirmed                    |
| Existing public operations            | 14 confirmed                   |
| Existing notification types           | 9 confirmed                    |
| Existing communication channels       | 5 declared                     |
| Existing templates                    | 5 confirmed                    |
| Existing unit tests                   | 8 confirmed                    |
| External delivery implementation      | Not present in inspected crate |
| Comprehensive target architecture     | Specified                      |
| Exhaustive cross-crate reconciliation | Outstanding                    |
| Repository governance reconciliation  | Outstanding                    |
| Independent per-file contracts        | Outstanding                    |
| Implementation                        | Not performed                  |
| Compilation and testing               | Not performed                  |
| D4 readiness freeze                   | Outstanding                    |

### 106\. Final recommendation

Retain and expand the existing `vimbai_notifications` crate.

The most important immediate correction is to distinguish a notification being stored in an inbox from a notification actually being delivered through an external communication channel.

The next priorities are authoritative recipient validation, privacy protection, durable fan-out, delivery idempotency, preference enforcement, scheduling, provider integration and offline continuity.

I inspected the actual Notifications crate at commit `07d2c0c735062593c8c0ead82144bc3692e5f166`, including its manifest, production functions and existing unit tests.

The complete implementations of neighbouring crates, API consumers, database transaction capabilities and repository governance documents have not yet been exhaustively reconciled. The additional channels, directory structure, deployment profiles and interoperability standards are proposed architectural decisions. No repository files have been modified, and this specification is not yet frozen at D4.

Ultimately, Vimbai Notifications should support communication from a single offline personal Book to billions of communication operations across independently operated organisations worldwide, subject to verified infrastructure capacity.

Ledger Core preserves financial truth. Events distributes changes. Alerts determines what requires attention. Intelligence provides insight. Notifications communicates authorised information. Workflow coordinates business processes. Each component remains independently responsible for its own authoritative functions.


## TRUST design upgrade: implementation handoff

Bind notification dispatch, transport acceptance and recipient delivery independently. A retry uses the original occurrence and cannot mint a new financial effect or imply durable application.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.


# Ownership

This file owns audience-bound communication and outcomes.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 75 source evidence: Pinned source rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Pinned master explicitly distinguishes channel delivery and includes invitation notification binding; existing notification records may retain full recipient list.

Required behavior: Define recipient-only copy/opaque preview, qualified provider availability and separate invite status without adding a messaging service or claiming launch.

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): The master distinguishes request, channel, consent, delivery, provider responses and human confirmation.
Proposed qualified behavior: Freeze one initial intent/effect per scoped logical notification, no policy bypass through alternate providers or channel fallback.

Observed pinned source `rust/crates/platform/notifications/src/notifications.rs:478` (`"variables": variables.iter().filter(`): The template answer omits blank placeholder names from the returned variable list.

Reconciliation rule: Read-only template metadata distinguishes a template revision and declared variable names from rendered or delivered notices.

# Integration

```text
authorized scoped connector or event evidence
   ↓
audience-bound communication and outcomes
   ↓
qualified consumer or delivery boundary
```

# Scalability

No semantic limit is imposed on eligible observations or deliveries. Bound storage, processing and retransmission explicitly without silent truncation.

# Determinism

Pin stable identity, effective policy, payload type, version and ordering.

# Resource safety

Use Safe Rust, checked bounds, backpressure and active generation fencing.

# Errors

Distinguish invalid, unauthorized, conflict, incomplete and unknown outcome.

# Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

# Testing

File-specific proposed acceptance (NotRun): Template T edition 1 declares office, edition 2 declares office and date; listing edition 1 returns office only and no delivery record is created.

Proposed acceptance IDs ECX04, ECX05, ECX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IN75-01 (NotRun): An authorized sender invites an existing Vimbai user using the in-app channel. Expected: The intended signed-in recipient receives one private inbox copy. Accepting requires current owner evidence; sending itself doesn't grant access. IN75-03 (NotRun): A preview or device lock screen shows invitation or financial notification. Expected: Use minimal authorized display and opaque reference only; no raw link secret, recipient list, private balance or Book content. IN75-05 (NotRun): Provider accepts a message but delivery or recipient receipt is unavailable. Expected: Report accepted-by-provider only, not delivered, read, acknowledged or accepted invitation. IN75-06 (NotRun): Provider call times out after a possible send and fallback channel has lower confidentiality. Expected: Keep outcome unknown and reconcile the same attempt. Do not fallback until independently authorized and safe to avoid duplicates.


---

[Original pinned companion retained verbatim above.]


### Revision 75: Recipient and condition evidence

Pinned source rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Pinned master explicitly distinguishes channel delivery and includes invitation notification binding; existing notification records may retain full recipient list.

Proposed: Define recipient-only copy/opaque preview, qualified provider availability and separate invite status without adding a messaging service or claiming launch.

Acceptance: IN75-01 (NotRun): An authorized sender invites an existing Vimbai user using the in-app channel. Expected: The intended signed-in recipient receives one private inbox copy. Accepting requires current owner evidence; sending itself doesn't grant access. IN75-03 (NotRun): A preview or device lock screen shows invitation or financial notification. Expected: Use minimal authorized display and opaque reference only; no raw link secret, recipient list, private balance or Book content. IN75-05 (NotRun): Provider accepts a message but delivery or recipient receipt is unavailable. Expected: Report accepted-by-provider only, not delivered, read, acknowledged or accepted invitation. IN75-06 (NotRun): Provider call times out after a possible send and fallback channel has lower confidentiality. Expected: Keep outcome unknown and reconcile the same attempt. Do not fallback until independently authorized and safe to avoid duplicates.

### Revision 75: Invitation handoff and delivery evidence

Freeze intended recipient, source invitation ID and revision, channel, approved audience, purpose and content classification at the authorized send. Establish independent stable identities for the invitation, recipient copy and provider attempt. In-app delivery means durable private inbox entry for the right person only. Transport acceptance, confirmed delivery, read and action receipt stay separate. Legacy per-recipient records can include a complete recipients array; the qualified interface never exposes another recipient by default and only carries minimum safe preview data. Push or external message may signal a generic action with opaque reference, never reusable secret or protected Book contents.

Recheck current role/recipient, preferences/consent, revocation and expiry. For unknown provider outcome, look up original reference and do not fallback to less confidential channel or send multiple copies. An existing inbox entry can remain visible according to retention while its linked invitation is no longer actionable. Notifications transports an intended communication and never issues an invitation, Book key, membership, account or alert resolution.

## Rev155: Notifications file-level implementation readiness

The pinned map contains 1,240 Rust paths. This overlay adds 407 colocated contracts for the selected scope and preserves original source and design content. [Acceptance and compatibility](NOTIFICATIONS-ACCEPTANCE-155.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.

## Rev156: Notifications file-level implementation readiness

The pinned map contains 1,240 Rust paths. This overlay adds the remaining 724 colocated contracts and preserves original source and design content. [Acceptance and compatibility](NOTIFICATIONS-ACCEPTANCE-156.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
