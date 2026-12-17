Worked for 1m 10s

### Vimbai Flutter — Comprehensive System Design Document

Proposed document: `Vimbai/apps/flutter/FLUTTER-DESIGN.md` Architecture: Unified cross-platform financial application Implementation strategy: Expand and strengthen the existing application Design readiness target: D4 Supported environments: Android, iOS, Windows, macOS, Linux and Web Fundamental principle: One shared application architecture, one authoritative financial engine.

### PART I — REPOSITORY INSPECTION

### 1\. Verified repository baseline

I accessed the actual Vimbai repository through the Repository Manager and retrieved all seven pages of the recursive directory inventory for `apps/flutter/`.

| Property                      | Verified information                         |
| ----------------------------- | -------------------------------------------- |
| Repository                    | Benwellonedge28/Vimbai                       |
| Target directory              | apps/flutter/                                |
| Pinned commit                 | 4b66170c190a9d14f9a5e189118b1d179f410e36     |
| Directory inventory           | 665 entries, including files and directories |
| Inventory coverage            | All seven pages retrieved                    |
| Application framework         | Flutter                                      |
| Application language          | Dart                                         |
| Native platform hosts         | Six                                          |
| Existing feature architecture | Present                                      |
| Existing application tests    | Present                                      |

Technically, `apps/flutter/` is a Flutter application package rather than a Rust crate. It must remain the shared application and user-interaction layer of Vimbai, not become another financial engine.

### 2\. Existing root structure

The following structure is verified against the pinned repository commit:

```text
Vimbai/apps/flutter/
├── .gitignore
├── analysis_options.yaml
├── main.dart
├── migration-baseline.txt
├── pubspec.yaml
├── pubspec.lock
├── android/
├── ios/
├── lib/
├── linux/
├── macos/
├── test/
├── web/
└── windows/
```

Importantly, the six platform-specific design documents now exist in the repository:

```text
android/ANDROID-DESIGN.md
ios/IOS-DESIGN.md
linux/LINUX-DESIGN.md
macos/macOS-DESIGN.md
web/WEB-DESIGN.md
windows/WINDOWS-DESIGN.md
```

The master Flutter design shall govern shared application responsibilities and reference these documents rather than duplicate their platform-specific architectures.

### 3\. Existing shared application structure

```text
lib/
├── main.dart
├── app/
│   ├── book_services_catalog.dart
│   ├── config.dart
│   ├── home_page.dart
│   └── profile_banner.dart
├── core/
│   ├── api/
│   │   ├── amount.dart
│   │   ├── api_client.dart
│   │   ├── api_service_manager.dart
│   │   ├── json_values.dart
│   │   ├── machine_profile.dart
│   │   ├── machine_profile_service.dart
│   │   └── session_token.dart
│   ├── local_db/
│   │   ├── database_helper.dart
│   │   ├── local_database.dart
│   │   └── user_local_data.dart
│   ├── offline/
│   │   └── sync_service.dart
│   ├── realtime/
│   │   └── realtime_service.dart
│   └── widgets/
│       └── could_not_read.dart
└── features/
```

This establishes that Vimbai already has a substantial feature-oriented Flutter application. Replacing it with an entirely new application architecture would create unnecessary duplication and migration risk.

### 4\. Existing feature directories

I verified all 38 existing feature directories.

| Existing feature     | Application responsibility           |
| -------------------- | ------------------------------------ |
| accounting/          | Accounting workflows and statements  |
| accruals/            | Accrual and prepayment workflows     |
| aged_payables/       | Payables ageing presentation         |
| aged_receivables/    | Receivables ageing presentation      |
| assets/              | Asset management                     |
| authentication/      | Authentication workflows             |
| automation/          | Automation outcomes                  |
| bank_reconciliation/ | Reconciliation workflows             |
| banking/             | Bank account and currency interfaces |
| books/               | Book creation, access and management |
| budgeting/           | Budgeting and spending plans         |
| cashbook/            | Cash account workflows               |
| close/               | Period-closing workflows             |
| depreciation/        | Depreciation workflows               |
| doubtful_debts/      | Provision workflows                  |
| expenses/            | Expense recording                    |
| facts/               | Economic fact recording              |
| find/                | Search                               |
| group_savings/       | Group savings workflows              |
| household_finance/   | Household financial management       |
| integrity/           | Ledger integrity presentation        |
| invoicing/           | Sales and invoicing                  |
| multimodal/          | Multimodal input                     |
| npo/                 | Nonprofit financial workflows        |
| opening_balances/    | Initial financial balances           |
| organisations/       | Organisation management              |
| overview/            | Financial position presentation      |
| payables/            | Supplier and purchase workflows      |
| payroll/             | Payroll workflows                    |
| personal_finance/    | Personal financial management        |
| progress/            | Financial progress presentation      |
| reporting/           | Financial reporting                  |
| stock_adjustments/   | Inventory adjustment workflows       |
| suspense/            | Suspense account resolution          |
| tax/                 | Tax workflows                        |
| trend/               | Financial trends                     |
| year_end/            | Year-end workflows                   |

These responsibilities are inferred from the existing directory and file names. Detailed implementation behaviour requires source inspection.

### 5\. Existing testing foundation

The repository already contains tests covering important areas, including:

* Exact monetary representations and large financial values.

* Authentication, session renewal and second-factor authentication.

* Book sharing, key wrapping and encrypted Book payloads.

* Offline Book synchronisation.

* Journal drafting, posting and reversal.

* Accounting statements and general ledger presentation.

* Invoicing, payroll, taxation and reconciliation.

* Organisation management.

* Multimodal capture.

* Model serialization and round-trip compatibility.

The existing tests shall be preserved, expanded and reconciled with authoritative Rust conformance tests. Their presence does not establish that they currently pass.

### 6\. Verified source-code findings

Beyond the directory inventory, I inspected the actual application entry points, package configuration, API client, Book context, authentication, local database, Book synchronisation and journal drafting source files.

### 6.1 Application entry point

There are two `main.dart` files.

The root-level `main.dart` explicitly identifies itself as a legacy draft. The authoritative Flutter entry point is `lib/main.dart`.

The current entry point:

* Initialises `AuthService`.

* Registers `AuthService.refreshSession` with `ApiClient.beforeRequest`.

* Checks the user's authentication status.

* Selects the login or home page.

* Handles session termination through a navigation callback.

* Creates a Material application.

This existing bootstrap must be expanded rather than introducing another competing entry point.

### 6.2 Existing dependencies

The actual `pubspec.yaml` declares:

| Dependency         | Declared version     | Responsibility           |
| ------------------ | -------------------- | ------------------------ |
| Flutter            | SDK                  | Application framework    |
| Dart               | 3.8.0 to below 4.0.0 | Language environment     |
| http               | ^1.2.1               | API communication        |
| shared_preferences | ^2.2.3               | Local preferences        |
| connectivity_plus  | ^6.0.3               | Connectivity             |
| decimal            | ^2.3.3               | Decimal representations  |
| intl               | ^0.19.0              | Internationalisation     |
| image_picker       | ^1.1.1               | Image capture            |
| record             | ^7.0.0               | Audio capture            |
| sqflite            | ^2.3.2               | Local SQLite access      |
| path_provider      | ^2.1.3               | Platform paths           |
| provider           | ^6.1.2               | Dependency injection     |
| uuid               | ^4.4.0               | Identifiers              |
| pointycastle       | ^3.9.1               | Cryptographic operations |
| path               | ^1.9.0               | Path manipulation        |
| json_annotation    | ^4.9.0               | Serialization            |

The existing development dependencies include Flutter testing, linting, serialization generation and SQLite FFI testing.

The proposed architecture shall reuse suitable existing dependencies. Introducing another state-management framework, database library or cryptographic library requires a demonstrated architectural need.

### 6.3 Existing configuration

The current `lib/app/config.dart` supports environment-based API configuration using `VIMBAI_API_URL`.

However, its default API endpoint is:

```text
http://10.0.2.2:8081
```

This is intended for Android emulator development and is not an appropriate universal production endpoint.

The configuration also contains service route prefixes, fixed timeout defaults and retry settings.

The expanded configuration architecture shall support local runtime, self-hosted, managed and federated environments without assuming every device is an Android emulator.

### 6.4 Existing Book service catalogue

The actual `lib/app/book_services_catalog.dart` is approximately 22,665 characters long and imports numerous feature presentation pages.

Its documented purpose is to determine which services appear for the selected Book type.

This is the correct existing foundation for a capability-driven application.

It shall evolve into an extensible presentation registry so that adding another Book does not require rewriting the entire application.

### 6.5 Existing Book context

The current `BookContext` is a singleton containing the selected Book and its listeners.

It attaches the selected Book identifier using:

```http
X-Book-ID: selected-book-id
```

The gateway is expected to verify membership and establish authoritative role information.

This is a useful existing boundary, but a single mutable global selection must be reconciled with concurrent windows, background operations, multiple browser tabs and asynchronous requests.

Each financial invocation must retain its original Book context even when the user switches to another Book.

### 6.6 Existing authentication

The inspected `AuthService` explicitly documents that the engine decides authentication outcomes, including offline authentication through a local engine.

It supports authoritative login, registration, session tokens and second-factor challenges.

This principle must be preserved.

A cached profile, successful device unlock or previously selected Book must never independently establish financial authorisation.

### 6.7 Existing Book synchronisation and cryptography

The inspected `book_sync_service.dart` is approximately 40,002 characters long.

Its opening documentation describes:

* Separate SQLite databases for Books.

* Personal Books remaining on the device.

* AES-256-GCM encrypted shared Book payloads.

* RSA wrapping of Book keys.

* Append-only shared entries.

* Per-Book sequence numbers.

* Last-write-wins metadata synchronisation.

These are documented intentions in the existing source, not independently verified cryptographic or financial guarantees.

The file imports SQLite, PointyCastle and native `dart:io` facilities.

Its responsibilities require careful reconciliation with the authoritative Rust database, cryptography, identity and synchronisation components. Flutter must not retain a competing financial or key-management authority.

### 6.8 Existing mock database

The inspected `LocalDatabaseImpl` explicitly describes itself as a demonstration mock using in-memory maps.

This must not become production financial persistence.

Mock implementations belong in test support or explicitly isolated development environments.

### 6.9 Existing journal drafting

The actual `journal_entry_drafting.dart` distinguishes:

```dart
enum JournalEntryIntent {
  post,
  keepAsDraft,
}
```

It builds the request using the corresponding `posted` or `draft` status.

The existing comments correctly recognise that drafts must not contribute to financial statements.

The expanded application must preserve this distinction while relying on authoritative engine responses to determine whether posting actually succeeded.

### 6.10 Consolidated findings

| Finding                               | Required architectural action               |
| ------------------------------------- | ------------------------------------------- |
| Existing feature-oriented application | Preserve and expand                         |
| Existing entry point                  | Retain lib/main.dart                        |
| Legacy root entry point               | Retire through controlled migration         |
| Existing Book catalogue               | Make extensible                             |
| Global mutable Book context           | Introduce scoped execution context          |
| Emulator-specific default endpoint    | Restrict to development                     |
| Existing API client                   | Expand existing transport                   |
| Native dart:io dependencies           | Reconcile Web compatibility                 |
| Existing authentication               | Preserve engine authority                   |
| Existing Book cryptography            | Reconcile with authoritative security       |
| Existing SQLite consumers             | Classify and migrate responsibilities       |
| Mock local database                   | Exclude from production financial authority |
| Existing journal intent model         | Preserve and verify                         |
| Existing platform designs             | Reference rather than duplicate             |
| Existing tests                        | Preserve and expand                         |

### PART II — MASTER ARCHITECTURE

### 7\. Fundamental purpose

Vimbai Flutter shall provide the complete user-facing environment for Vimbai, from an individual recording a small expense on an inexpensive phone to an international organisation managing complex financial operations across independently controlled infrastructure.

It shall be:

| Characteristic | Architectural objective                                                                |
| -------------- | -------------------------------------------------------------------------------------- |
| Universal      | Support individuals, households, communities, businesses, governments and institutions |
| Offline-first  | Support authorised local financial execution                                           |
| Sovereign      | Support independently controlled infrastructure                                        |
| Cross-platform | Share application functionality across six platforms                                   |
| Modular        | Add features without rewriting unrelated components                                    |
| Resilient      | Recover from interrupted operations                                                    |
| Concurrent     | Support multiple independent workflows                                                 |
| Secure         | Integrate authoritative zero-trust security                                            |
| Privacy-first  | Minimise unnecessary information disclosure                                            |
| Accessible     | Support diverse users and abilities                                                    |
| International  | Support languages, currencies and jurisdictions                                        |
| Intelligent    | Present authoritative insights and assistance                                          |
| Multimodal     | Support text, documents, images, audio and other approved inputs                       |
| Scalable       | Adapt to device and infrastructure capabilities                                        |
| Maintainable   | Establish explicit component boundaries                                                |
| Verifiable     | Require executable conformance evidence                                                |

### 8\. Unified system architecture

Android

iOS

Windows

macOS

Linux

Web

### Vimbai Flutter

Application shell

Design system

Book workspaces

Feature presentation

User workflows

Multimodal interaction

Application state

Accessibility

### Shared execution interface

Canonical requests, responses, events and operation references

Native Rust

Rust WebAssembly

Remote API

### Authoritative Rust architecture

Runtime

Security

Financial domains

Common primitives

Ledger Core

Database adapters

Flutter shall own the user experience. Rust shall own authoritative financial behaviour.

### 9\. Application architectural pattern

The existing feature-oriented architecture shall evolve into a modular presentation and data-access architecture, using view models, repositories, services and application workflow controllers where justified.

This is consistent with Flutter's recommended separation of presentation and data-access responsibilities. docs.flutter.dev

For Vimbai, however, client repositories are sources of application-facing state, not independent sources of financial truth.

```text
Presentation
    ↓
View model / controller
    ↓
Application workflow
    ↓
Client repository
    ↓
Existing service adapter
    ↓
Authoritative execution interface
    ↓
Rust runtime and financial domains
```

A simple screen does not require every intermediate layer. Complexity shall be introduced only where necessary.

### 10\. Responsibility and non-duplication matrix

| Component         | Authoritative responsibility   | Flutter responsibility                    |
| ----------------- | ------------------------------ | ----------------------------------------- |
| Ledger Core       | Financial recording            | Transaction entry and result presentation |
| Ledger Services   | Ledger workflows               | Invoke operations                         |
| Accounting        | Accounting principles          | Accounting interfaces                     |
| Common Money      | Exact monetary semantics       | Exact input and display                   |
| Currency          | Currency definitions           | Currency selection                        |
| Financial Math    | Financial mathematics          | Present calculation results               |
| Actuarial         | Actuarial calculations         | Scenario and result interfaces            |
| Standards         | Financial standards            | Standards selection and disclosure        |
| Jurisdiction      | Jurisdiction definitions       | Regional configuration                    |
| Calendar          | Financial calendar semantics   | Date and period selection                 |
| Assets            | Asset behaviour                | Asset management screens                  |
| Liabilities       | Liability behaviour            | Liability screens                         |
| Taxation          | Tax calculation                | Tax workflows                             |
| Reporting         | Financial report generation    | Report presentation                       |
| Intelligence      | Financial intelligence         | Interactive assistance                    |
| Multimodal        | Recognition and interpretation | Capture and review                        |
| Security          | Security decisions             | Security interaction                      |
| Identity          | Identity authority             | Authentication screens                    |
| RBAC and ABAC     | Authorisation                  | Display permitted capabilities            |
| Runtime           | Execution coordination         | Application lifecycle integration         |
| Database adapters | Financial persistence          | Approved client access                    |
| Synchronisation   | Replication and reconciliation | Synchronisation presentation              |
| Events            | Authoritative event production | Event consumption                         |
| Notifications     | Notification policy            | Notification presentation                 |
| Monetization      | Commercial entitlements        | Contextual subscription interfaces        |
| Contracts         | Interface definitions          | Contract consumers                        |
| Catalogue         | Authoritative catalogue data   | Product and service interfaces            |
| Platform hosts    | Operating-system integration   | Shared platform abstractions              |

### PART III — COMPLETE EXPANDED ROOT STRUCTURE

### 11\. Master Flutter directory

```text
Vimbai/apps/flutter/
├── .gitignore
├── analysis_options.yaml
├── pubspec.yaml
├── pubspec.lock
├── main.dart                         # Legacy; controlled retirement
├── migration-baseline.txt
├── l10n.yaml
├── build.yaml
│
├── README.md
├── AGENTS.md
├── FLUTTER-DESIGN.md
├── FLUTTER-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── AUTHORITY-MATRIX.md
├── DEPENDENCY-POLICY.md
├── DESIGN-SYSTEM.md
├── ACCESSIBILITY.md
├── SECURITY.md
├── PRIVACY.md
├── OFFLINE.md
├── INTEROPERABILITY.md
├── COMPATIBILITY.md
├── PERFORMANCE.md
├── BUILD.md
├── RELEASE.md
├── VERIFICATION.md
├── IMPLEMENTATION-STATUS.md
├── CHANGELOG.md
│
├── lib/
├── assets/
├── configuration/
├── contracts/
├── native/
├── android/
├── ios/
├── windows/
├── macos/
├── linux/
├── web/
├── test/
├── integration_test/
├── benchmarks/
├── fixtures/
├── verification/
├── evidence/
├── tooling/
├── distribution/
└── docs/
```

The six platform directories shall retain their existing implementation and individual design documents.

The proposed new root directories shall contain shared responsibilities only.

### 12\. Shared library architecture

```text
lib/
├── main.dart
├── app/
├── core/
├── design_system/
├── shared/
├── workspaces/
├── features/
├── l10n/
└── generated/
```

The existing `app/`, `core/` and `features/` structure is retained and expanded.

### PART IV — APPLICATION SHELL

### 13\. Expanded `lib/app/`

```text
app/
├── README.md
├── APP-DESIGN.md
├── APP-CONTRACT.md
├── book_services_catalog.dart
├── config.dart
├── home_page.dart
├── profile_banner.dart
│
├── bootstrap/
│   ├── app_bootstrap.dart
│   ├── bootstrap_coordinator.dart
│   ├── bootstrap_state.dart
│   ├── bootstrap_result.dart
│   ├── dependency_initialisation.dart
│   ├── engine_initialisation.dart
│   ├── session_restoration.dart
│   └── startup_recovery.dart
│
├── composition/
│   ├── application_dependencies.dart
│   ├── dependency_registry.dart
│   ├── dependency_scopes.dart
│   ├── feature_registration.dart
│   └── platform_registration.dart
│
├── configuration/
│   ├── application_configuration.dart
│   ├── configuration_loader.dart
│   ├── configuration_validation.dart
│   ├── environment_profile.dart
│   ├── endpoint_configuration.dart
│   ├── resource_configuration.dart
│   └── configuration_precedence.dart
│
├── lifecycle/
│   ├── application_lifecycle.dart
│   ├── lifecycle_coordinator.dart
│   ├── foreground_state.dart
│   ├── background_state.dart
│   ├── lifecycle_observer.dart
│   └── application_restoration.dart
│
├── navigation/
│   ├── application_router.dart
│   ├── route_registry.dart
│   ├── route_context.dart
│   ├── navigation_state.dart
│   ├── navigation_guards.dart
│   ├── deep_link_router.dart
│   ├── route_restoration.dart
│   └── unknown_route_page.dart
│
├── shell/
│   ├── application_shell.dart
│   ├── authenticated_shell.dart
│   ├── unauthenticated_shell.dart
│   ├── workspace_shell.dart
│   ├── desktop_shell.dart
│   ├── mobile_shell.dart
│   ├── tablet_shell.dart
│   └── adaptive_shell.dart
│
├── catalogue/
│   ├── feature_descriptor.dart
│   ├── feature_registry.dart
│   ├── book_capability_projection.dart
│   ├── feature_availability.dart
│   ├── feature_navigation.dart
│   └── catalogue_compatibility.dart
│
├── session/
│   ├── application_session.dart
│   ├── session_coordinator.dart
│   ├── session_state.dart
│   ├── session_expiration.dart
│   └── session_termination.dart
│
├── windows/
│   ├── application_window_context.dart
│   ├── window_registry.dart
│   ├── window_restoration.dart
│   └── window_workspace_binding.dart
│
└── recovery/
    ├── startup_failure_page.dart
    ├── application_recovery_page.dart
    ├── incompatible_version_page.dart
    └── restricted_mode_page.dart
```

### 14\. Application startup sequence

Initialise platform host

Load verified configuration

Discover device capabilities

Initialise application dependencies

Discover authorised execution targets

Restore or establish session

Resolve interrupted operations

Discover available Books

Load applicable capabilities

Open the application workspace

Startup shall be staged and lazy where appropriate. Opening Vimbai must not require initialising every financial feature.

### PART V — SHARED CORE

### 15\. Expanded `lib/core/`

```text
core/
├── README.md
├── CORE-DESIGN.md
├── foundation/
├── api/
├── execution/
├── interoperability/
├── context/
├── state/
├── workflows/
├── repositories/
├── local_db/
├── storage/
├── offline/
├── realtime/
├── synchronisation/
├── concurrency/
├── security/
├── identity/
├── privacy/
├── permissions/
├── platform/
├── connectivity/
├── resources/
├── streaming/
├── recovery/
├── diagnostics/
├── validation/
├── formatting/
├── configuration/
├── compatibility/
└── widgets/
```

The shared core is application infrastructure. It shall not become a Dart implementation of Vimbai's Rust common or domain crates.

### 16\. Foundation

```text
core/foundation/
├── result/
│   ├── application_result.dart
│   ├── success.dart
│   └── failure.dart
├── errors/
│   ├── application_error.dart
│   ├── error_category.dart
│   ├── authoritative_error.dart
│   └── error_presentation.dart
├── identifiers/
│   ├── operation_reference.dart
│   ├── correlation_reference.dart
│   └── context_reference.dart
├── lifecycle/
│   ├── disposable.dart
│   ├── resource_scope.dart
│   └── cancellation_scope.dart
├── time/
│   ├── presentation_clock.dart
│   └── elapsed_time.dart
└── collections/
    ├── paged_result.dart
    ├── cursor_reference.dart
    └── immutable_snapshot.dart
```

Identifiers generated by Flutter shall be client operation references or other explicitly permitted identifiers. Financial identity semantics remain authoritative.

### PART VI — API AND INTEROPERABILITY

### 17\. Existing API architecture expanded

```text
core/api/
├── amount.dart
├── api_client.dart
├── api_service_manager.dart
├── json_values.dart
├── machine_profile.dart
├── machine_profile_service.dart
├── session_token.dart
│
├── transport/
│   ├── transport_interface.dart
│   ├── native_transport.dart
│   ├── browser_transport.dart
│   ├── local_transport.dart
│   └── transport_error.dart
│
├── requests/
│   ├── request_context.dart
│   ├── request_builder.dart
│   ├── request_metadata.dart
│   ├── idempotency_reference.dart
│   └── request_cancellation.dart
│
├── responses/
│   ├── response_decoder.dart
│   ├── response_validation.dart
│   ├── response_metadata.dart
│   └── operation_outcome.dart
│
├── authentication/
│   ├── authenticated_transport.dart
│   ├── session_refresh.dart
│   └── credential_reference.dart
│
├── resilience/
│   ├── retry_policy.dart
│   ├── timeout_policy.dart
│   ├── backoff_policy.dart
│   └── endpoint_availability.dart
│
├── pagination/
│   ├── cursor_request.dart
│   ├── cursor_response.dart
│   └── snapshot_reference.dart
│
└── compatibility/
    ├── contract_version.dart
    ├── capability_negotiation.dart
    └── incompatible_response.dart
```

The existing `ApiClient` shall remain the shared integration foundation.

Feature services shall not independently implement authentication, retries, timeout handling or transport security.

### 18\. Execution interface

```text
core/execution/
├── execution_interface.dart
├── execution_context.dart
├── execution_target.dart
├── execution_capabilities.dart
├── execution_coordinator.dart
├── execution_result.dart
├── local/
│   ├── local_engine_client.dart
│   ├── local_engine_lifecycle.dart
│   └── local_engine_health.dart
├── remote/
│   ├── remote_engine_client.dart
│   ├── remote_engine_health.dart
│   └── remote_execution_context.dart
├── wasm/
│   ├── wasm_engine_client.dart
│   └── wasm_execution_context.dart
├── selection/
│   ├── execution_target_resolver.dart
│   └── authority_resolution.dart
└── recovery/
    ├── interrupted_execution.dart
    └── operation_outcome_resolution.dart
```

### 19\. Native and WebAssembly interoperability

```text
core/interoperability/
├── engine_bridge.dart
├── bridge_contract.dart
├── bridge_capabilities.dart
├── native/
│   ├── native_engine_bridge.dart
│   ├── native_library_loader.dart
│   ├── native_buffer_owner.dart
│   └── native_callback_bridge.dart
├── web/
│   ├── web_engine_bridge.dart
│   ├── javascript_interop.dart
│   └── worker_message_bridge.dart
├── serialization/
│   ├── canonical_request.dart
│   ├── canonical_response.dart
│   └── serialization_validation.dart
├── streaming/
│   ├── engine_stream_bridge.dart
│   └── stream_cancellation.dart
└── compatibility/
    ├── engine_version.dart
    └── interface_negotiation.dart
```

The exact native ABI and WebAssembly interfaces must be derived from the existing Rust interoperability architecture.

Flutter shall not introduce a competing financial protocol.

### 20\. Execution modes

Local execution

Flutter invokes the authoritative local Rust runtime. Internet connectivity is not required for supported operations.

Browser-local execution

Flutter Web invokes a verified Rust WebAssembly runtime with approved browser persistence.

Self-hosted execution

Flutter communicates with infrastructure controlled by the user or organisation.

Managed execution

Flutter communicates with an approved managed environment.

Federated execution

Flutter interacts with authorised federated environments through existing contracts.

Execution target selection must not silently transfer private financial information from a local environment to a remote environment.

### PART VII — BOOK, ORGANISATION AND EXECUTION CONTEXT

### 21\. Scoped context architecture

```text
core/context/
├── application_context.dart
├── user_context.dart
├── session_context.dart
├── book_context_reference.dart
├── organisation_context.dart
├── workspace_context.dart
├── operation_context.dart
├── execution_authority.dart
├── scope/
│   ├── context_scope.dart
│   ├── context_snapshot.dart
│   ├── context_lifecycle.dart
│   └── context_disposal.dart
├── switching/
│   ├── context_switch_coordinator.dart
│   ├── pending_operation_context.dart
│   └── context_restoration.dart
└── isolation/
    ├── context_validation.dart
    ├── context_cache_scope.dart
    └── stale_context_rejection.dart
```

The existing `features/books/data/book_context.dart` shall be reconciled with this architecture rather than duplicated.

### 22\. Concurrent Book workspaces

Personal

Isolated context

Household

Isolated context

Company

Isolated context

### Scoped operation contexts

Book identity, user identity, authority and operation reference

### Authoritative runtime

Financial isolation and security enforcement

Switching from one Book to another must not redirect an already submitted operation into the newly selected Book.

### PART VIII — APPLICATION STATE AND WORKFLOWS

### 23\. State management

```text
core/state/
├── application_state.dart
├── observable_state.dart
├── asynchronous_state.dart
├── state_snapshot.dart
├── state_controller.dart
├── scopes/
│   ├── application_state_scope.dart
│   ├── session_state_scope.dart
│   ├── book_state_scope.dart
│   └── feature_state_scope.dart
├── lifecycle/
│   ├── state_initialisation.dart
│   ├── state_invalidation.dart
│   └── state_disposal.dart
└── restoration/
    ├── presentation_state_restoration.dart
    └── restorable_state_reference.dart
```

The existing `provider` dependency shall be evaluated and reused where sufficient.

Financial state must be distinguished from presentation state.

### 24\. Application workflows

```text
core/workflows/
├── workflow_controller.dart
├── workflow_state.dart
├── workflow_step.dart
├── workflow_result.dart
├── commands/
│   ├── application_command.dart
│   ├── command_submission.dart
│   └── command_outcome.dart
├── queries/
│   ├── application_query.dart
│   ├── query_refresh.dart
│   └── query_result.dart
├── confirmation/
│   ├── operation_confirmation.dart
│   └── authoritative_preview.dart
├── approvals/
│   ├── approval_request_view.dart
│   └── approval_status.dart
└── recovery/
    ├── workflow_restoration.dart
    └── interrupted_workflow.dart
```

These workflows coordinate user interactions. They do not implement financial business rules.

### PART IX — LOCAL STORAGE AND OFFLINE OPERATION

### 25\. Existing local database expanded

```text
core/local_db/
├── database_helper.dart
├── local_database.dart
├── user_local_data.dart
├── README.md
├── LOCAL-DATA-CONTRACT.md
├── classification/
│   ├── local_data_category.dart
│   └── storage_authority.dart
├── adapters/
│   ├── application_storage_adapter.dart
│   ├── engine_storage_bridge.dart
│   └── preference_storage_adapter.dart
├── cache/
│   ├── read_projection_cache.dart
│   ├── cache_scope.dart
│   └── cache_invalidation.dart
├── drafts/
│   ├── draft_storage.dart
│   └── draft_restoration.dart
└── migration/
    ├── legacy_data_inventory.dart
    ├── legacy_storage_migration.dart
    └── migration_verification.dart
```

The mock database implementation shall be migrated into test support once existing consumers are reconciled.

### 26\. Storage authority

| Data                        | Flutter storage responsibility             |
| --------------------------- | ------------------------------------------ |
| Theme preference            | Own                                        |
| Language preference         | Own                                        |
| Window layout               | Own                                        |
| Unsaved form                | Own, with appropriate protection           |
| Reconstructable query cache | Own approved cache                         |
| Financial transaction       | Authoritative engine                       |
| Posted journal              | Authoritative engine                       |
| Account balance             | Authoritative projection                   |
| Book encryption keys        | Approved cryptographic authority           |
| Financial audit trail       | Authoritative audit architecture           |
| Synchronisation outbox      | Authoritative synchronisation architecture |
| Backup data                 | Authoritative backup mechanisms            |

### 27\. Storage integration

```text
core/storage/
├── storage_capabilities.dart
├── storage_context.dart
├── preferences/
│   ├── preference_repository.dart
│   └── preference_policy.dart
├── secure/
│   ├── secure_storage_interface.dart
│   └── protected_reference.dart
├── files/
│   ├── file_reference.dart
│   ├── file_access_interface.dart
│   └── temporary_file_owner.dart
├── capacity/
│   ├── storage_capacity.dart
│   └── storage_pressure.dart
├── backup/
│   ├── backup_request.dart
│   ├── backup_status.dart
│   └── restore_request.dart
└── recovery/
    ├── storage_failure.dart
    └── storage_recovery.dart
```

### 28\. Offline architecture

```text
core/offline/
├── sync_service.dart
├── offline_coordinator.dart
├── offline_capabilities.dart
├── offline_state.dart
├── authority/
│   ├── offline_authority_context.dart
│   └── offline_authorisation_status.dart
├── execution/
│   ├── offline_execution_bridge.dart
│   └── offline_operation_status.dart
├── drafts/
│   ├── offline_draft_reference.dart
│   └── offline_draft_restoration.dart
├── presentation/
│   ├── offline_availability.dart
│   └── offline_restriction_reason.dart
└── recovery/
    ├── interrupted_offline_operation.dart
    └── offline_recovery.dart
```

### 29\. Offline operation semantics

The application shall distinguish the following conditions.

Draft saved

User input retained, but no authoritative financial posting.

Locally committed

The authoritative local engine confirms commitment.

Pending synchronisation

A committed or deferred operation awaits applicable reconciliation.

Remotely committed

The designated remote authority confirms commitment.

Outcome indeterminate

The application must resolve the authoritative outcome before retrying.

Rejected

The authoritative engine refused the operation.

The exact operation state vocabulary shall be reconciled with the existing contracts.

### PART X — SYNCHRONISATION AND REAL-TIME UPDATES

### 30\. Synchronisation integration

```text
core/synchronisation/
├── synchronisation_interface.dart
├── synchronisation_coordinator.dart
├── synchronisation_status.dart
├── triggers/
│   ├── connectivity_trigger.dart
│   ├── lifecycle_trigger.dart
│   └── manual_trigger.dart
├── progress/
│   ├── synchronisation_progress.dart
│   ├── book_sync_status.dart
│   └── pending_operation_status.dart
├── reconciliation/
│   ├── reconciliation_request.dart
│   ├── reconciliation_status.dart
│   └── reconciliation_presentation.dart
└── recovery/
    ├── interrupted_synchronisation.dart
    └── synchronisation_resumption.dart
```

The existing `SyncService` and `BookSyncService` shall be reconciled into one coordinated application-facing synchronisation architecture.

No additional independent replication engine shall be created.

### 31\. Real-time architecture

```text
core/realtime/
├── realtime_service.dart
├── realtime_connection.dart
├── realtime_state.dart
├── subscriptions/
│   ├── subscription_reference.dart
│   ├── book_subscription.dart
│   └── subscription_lifecycle.dart
├── events/
│   ├── authoritative_event.dart
│   ├── event_decoder.dart
│   ├── event_dispatcher.dart
│   └── event_context_validation.dart
├── projections/
│   ├── projection_invalidation.dart
│   └── projection_refresh.dart
└── recovery/
    ├── reconnect_coordinator.dart
    ├── missed_event_recovery.dart
    └── event_cursor_restoration.dart
```

A real-time event may trigger an authoritative refresh. It must not cause Flutter to independently reconstruct financial truth.

### PART XI — CONCURRENCY, STREAMING AND RESOURCE MANAGEMENT

### 32\. Concurrency

```text
core/concurrency/
├── concurrency_coordinator.dart
├── operation_scope.dart
├── asynchronous_task.dart
├── cancellation/
│   ├── cancellation_token.dart
│   └── cancellation_result.dart
├── isolates/
│   ├── isolate_capabilities.dart
│   ├── isolate_execution.dart
│   └── isolate_lifecycle.dart
├── coordination/
│   ├── session_refresh_coordination.dart
│   ├── duplicate_submission_guard.dart
│   └── context_execution_guard.dart
└── recovery/
    ├── interrupted_task.dart
    └── task_failure_isolation.dart
```

Dart isolates may support application-side parsing, presentation preparation and other suitable workloads.

Authoritative transaction concurrency remains the responsibility of the Rust runtime and database adapters.

### 33\. Streaming

```text
core/streaming/
├── stream_reference.dart
├── stream_capabilities.dart
├── stream_result.dart
├── binary/
│   ├── binary_input_stream.dart
│   └── binary_output_stream.dart
├── records/
│   ├── record_stream.dart
│   └── paginated_record_stream.dart
├── control/
│   ├── backpressure.dart
│   ├── stream_cancellation.dart
│   └── stream_lifecycle.dart
└── recovery/
    ├── interrupted_stream.dart
    └── stream_resumption.dart
```

### 34\. Resource management

```text
core/resources/
├── resource_profile.dart
├── resource_capabilities.dart
├── resource_coordinator.dart
├── memory/
│   ├── memory_pressure.dart
│   └── buffer_budget.dart
├── processing/
│   ├── processing_capacity.dart
│   └── presentation_workload.dart
├── power/
│   ├── power_state.dart
│   └── discretionary_work_policy.dart
├── network/
│   ├── network_constraints.dart
│   └── transfer_budget.dart
└── adaptation/
    ├── resource_adaptation.dart
    └── runtime_resource_signal.dart
```

The application shall adapt to inexpensive mobile devices, limited memory, intermittent connectivity and constrained electricity availability.

No arbitrary universal limit shall be imposed on the number of Books, accounts, organisations or financial records.

Safety-related resource limits shall be configurable or capability-derived.

### PART XII — SECURITY, IDENTITY AND PRIVACY

### 35\. Security integration

```text
core/security/
├── security_interface.dart
├── security_context.dart
├── security_decision.dart
├── authorisation/
│   ├── permission_projection.dart
│   ├── capability_availability.dart
│   ├── operation_authorisation.dart
│   └── refusal_presentation.dart
├── evidence/
│   ├── device_evidence.dart
│   ├── authentication_evidence.dart
│   └── operation_evidence.dart
├── step_up/
│   ├── step_up_request.dart
│   └── step_up_result.dart
├── cryptography/
│   ├── cryptographic_provider_bridge.dart
│   ├── protected_key_reference.dart
│   └── encryption_status.dart
├── sessions/
│   ├── session_protection.dart
│   └── sensitive_session_state.dart
└── recovery/
    ├── security_restriction.dart
    └── security_recovery.dart
```

### 36\. Authoritative security decisions

| Engine decision   | Flutter behaviour                          |
| ----------------- | ------------------------------------------ |
| Permit            | Continue authorised workflow               |
| Deny              | Present refusal                            |
| Approval required | Present approval workflow                  |
| Step-up required  | Request additional authentication evidence |
| Indeterminate     | Restrict affected operation                |
| Not applicable    | Follow applicable authoritative contract   |

A hidden button is not a security boundary. A visible button is not proof of authorisation.

### 37\. Identity

```text
core/identity/
├── identity_interface.dart
├── identity_reference.dart
├── authenticated_identity.dart
├── device/
│   ├── device_identity_reference.dart
│   └── device_enrolment_bridge.dart
├── credentials/
│   ├── credential_reference.dart
│   └── credential_provider.dart
├── session/
│   ├── identity_session.dart
│   └── identity_session_status.dart
└── recovery/
    ├── identity_recovery_request.dart
    └── credential_recovery.dart
```

### 38\. Privacy

```text
core/privacy/
├── privacy_context.dart
├── privacy_preferences.dart
├── consent/
│   ├── consent_reference.dart
│   └── consent_presentation.dart
├── disclosure/
│   ├── data_disclosure_preview.dart
│   └── external_transfer_confirmation.dart
├── presentation/
│   ├── sensitive_value_visibility.dart
│   ├── background_redaction.dart
│   └── clipboard_policy.dart
├── diagnostics/
│   ├── diagnostic_redaction.dart
│   └── diagnostic_consent.dart
└── deletion/
    ├── local_data_deletion_request.dart
    └── deletion_confirmation.dart
```

### 39\. Permissions

```text
core/permissions/
├── permission_interface.dart
├── permission_request.dart
├── permission_result.dart
├── permission_capabilities.dart
├── camera_permission.dart
├── microphone_permission.dart
├── document_permission.dart
├── notification_permission.dart
├── peripheral_permission.dart
└── permission_recovery.dart
```

Platform permissions shall be requested only when required by an applicable workflow.

### PART XIII — PLATFORM ABSTRACTIONS

### 40\. Shared platform architecture

```text
core/platform/
├── platform_interface.dart
├── platform_context.dart
├── platform_capabilities.dart
├── platform_registry.dart
├── lifecycle/
│   ├── lifecycle_interface.dart
│   └── lifecycle_events.dart
├── storage/
│   ├── platform_storage.dart
│   └── platform_secure_storage.dart
├── authentication/
│   ├── biometric_interface.dart
│   └── passkey_interface.dart
├── capture/
│   ├── camera_interface.dart
│   ├── microphone_interface.dart
│   └── scanner_interface.dart
├── documents/
│   ├── file_picker_interface.dart
│   ├── sharing_interface.dart
│   └── printing_interface.dart
├── notifications/
│   └── notification_interface.dart
├── peripherals/
│   ├── peripheral_interface.dart
│   └── peripheral_capabilities.dart
├── windows/
│   └── window_interface.dart
├── power/
│   └── power_interface.dart
└── adapters/
    ├── android_adapter.dart
    ├── ios_adapter.dart
    ├── windows_adapter.dart
    ├── macos_adapter.dart
    ├── linux_adapter.dart
    └── web_adapter.dart
```

These adapters shall reuse existing Flutter plugins and platform-specific host implementations.

Native operating-system functionality shall remain within its appropriate platform boundary.

### 41\. Connectivity

```text
core/connectivity/
├── connectivity_interface.dart
├── connectivity_state.dart
├── connectivity_observer.dart
├── endpoint_availability.dart
├── connection_quality.dart
├── network_constraints.dart
└── connectivity_recovery.dart
```

Network availability must be distinguished from authenticated access to the intended Vimbai endpoint.

### PART XIV — VIMBAI DESIGN SYSTEM

### 42\. Shared design system

```text
lib/design_system/
├── README.md
├── DESIGN-SYSTEM.md
├── tokens/
│   ├── colours.dart
│   ├── typography.dart
│   ├── spacing.dart
│   ├── dimensions.dart
│   ├── elevation.dart
│   ├── motion.dart
│   └── semantic_colours.dart
├── themes/
│   ├── light_theme.dart
│   ├── dark_theme.dart
│   ├── high_contrast_theme.dart
│   └── theme_controller.dart
├── components/
│   ├── buttons/
│   ├── inputs/
│   ├── cards/
│   ├── tables/
│   ├── dialogs/
│   ├── sheets/
│   ├── menus/
│   ├── navigation/
│   ├── badges/
│   ├── indicators/
│   ├── progress/
│   ├── tooltips/
│   └── notifications/
├── financial/
│   ├── money_text.dart
│   ├── money_input.dart
│   ├── currency_selector.dart
│   ├── account_selector.dart
│   ├── quantity_input.dart
│   ├── financial_table.dart
│   ├── financial_period_selector.dart
│   └── operation_status_indicator.dart
├── charts/
│   ├── chart_container.dart
│   ├── chart_legend.dart
│   ├── accessible_chart.dart
│   ├── time_series_chart.dart
│   └── financial_chart_adapter.dart
├── layouts/
│   ├── adaptive_layout.dart
│   ├── responsive_grid.dart
│   ├── split_view.dart
│   ├── master_detail_layout.dart
│   └── workspace_layout.dart
├── states/
│   ├── loading_state.dart
│   ├── empty_state.dart
│   ├── error_state.dart
│   ├── offline_state.dart
│   ├── restricted_state.dart
│   └── stale_data_state.dart
└── accessibility/
    ├── semantic_labels.dart
    ├── focus_management.dart
    ├── keyboard_navigation.dart
    └── accessible_financial_values.dart
```

### 43\. Responsive user experience

Conceptual target layout, not a screenshot of the existing application.

The interface shall adapt to available space, input devices, accessibility preferences and the complexity of the current task.

### 44\. Financial presentation rules

Financial widgets shall preserve exact monetary values, distinguish currencies, support large values, disclose rounding and display authoritative report freshness.

Charts may use approximate graphical coordinates, but tooltips, labels and exported financial values must retain authoritative exact representations.

### PART XV — SHARED APPLICATION COMPONENTS

### 45\. Shared workflows and components

```text
lib/shared/
├── forms/
│   ├── financial_form.dart
│   ├── form_controller.dart
│   ├── field_validation.dart
│   ├── form_draft.dart
│   └── unsaved_changes.dart
├── selection/
│   ├── entity_selector.dart
│   ├── searchable_selector.dart
│   └── multiple_selection.dart
├── tables/
│   ├── record_table.dart
│   ├── virtualised_table.dart
│   ├── table_columns.dart
│   └── table_preferences.dart
├── filters/
│   ├── filter_controller.dart
│   ├── filter_expression.dart
│   └── saved_filter.dart
├── search/
│   ├── search_input.dart
│   ├── search_result.dart
│   └── search_navigation.dart
├── documents/
│   ├── document_viewer.dart
│   ├── document_attachment.dart
│   └── document_preview.dart
├── operations/
│   ├── operation_confirmation.dart
│   ├── operation_receipt.dart
│   ├── operation_progress.dart
│   └── operation_recovery.dart
├── history/
│   ├── activity_timeline.dart
│   └── change_history_view.dart
└── collaboration/
    ├── member_selector.dart
    ├── presence_indicator.dart
    └── approval_status_view.dart
```

Feature-specific financial rules shall not be placed in shared widgets.

### PART XVI — BOOK WORKSPACE ARCHITECTURE

### 46\. Extensible workspaces

```text
lib/workspaces/
├── README.md
├── WORKSPACES-DESIGN.md
├── workspace_descriptor.dart
├── workspace_registry.dart
├── workspace_controller.dart
├── workspace_capabilities.dart
├── workspace_navigation.dart
├── workspace_context.dart
│
├── common/
│   ├── workspace_dashboard.dart
│   ├── workspace_activity.dart
│   ├── workspace_settings.dart
│   └── workspace_feature_grid.dart
│
├── personal/
│   ├── personal_workspace.dart
│   ├── personal_descriptor.dart
│   └── personal_navigation.dart
├── household/
│   ├── household_workspace.dart
│   ├── household_descriptor.dart
│   └── household_navigation.dart
├── community/
│   ├── community_workspace.dart
│   ├── community_descriptor.dart
│   └── community_navigation.dart
├── sole_trader/
│   ├── sole_trader_workspace.dart
│   ├── sole_trader_descriptor.dart
│   └── sole_trader_navigation.dart
├── company/
│   ├── company_workspace.dart
│   ├── company_descriptor.dart
│   └── company_navigation.dart
├── nonprofit/
│   ├── nonprofit_workspace.dart
│   └── nonprofit_descriptor.dart
├── institutional/
│   ├── institutional_workspace.dart
│   └── institutional_descriptor.dart
└── extensions/
    ├── workspace_extension.dart
    ├── extension_registration.dart
    └── extension_compatibility.dart
```

Personal, Household, Community, Sole Trader and Company are the intended initial Book experiences. The existing repository vocabulary of `personal`, `household`, `group`, `business` and `nonprofit` must be reconciled with the authoritative Book contracts before changing persisted identifiers.

### 47\. Capability-driven Book interface

Illustrative Book workspace selectorPersonal

### Personal Book

Individual financial management

Transactions

Cashbook

Accounts

Personal statements

Documents

Illustrative capabilities only. Actual availability depends on authoritative Book configuration, security decisions and applicable entitlements.

Adding a Book shall require a new workspace descriptor, applicable feature registrations and Book-specific presentation where necessary.

It shall not require copying the accounting, reporting, security or transaction interfaces.

### PART XVII — FEATURE ARCHITECTURE

### 48\. Standard feature structure

The existing `data/`, `models/` and `presentation/` pattern shall be preserved.

Each substantial feature may expand into:

```text
features/<feature>/
├── README.md
├── FEATURE-DESIGN.md
├── FEATURE-CONTRACT.md
├── feature_registration.dart
├── data/
│   ├── feature_api_service.dart
│   ├── feature_repository.dart
│   ├── request_mapper.dart
│   └── response_mapper.dart
├── models/
│   ├── feature_models.dart
│   ├── feature_view_state.dart
│   └── feature_models.g.dart
├── application/
│   ├── feature_controller.dart
│   ├── feature_workflows.dart
│   └── feature_queries.dart
├── presentation/
│   ├── pages/
│   ├── widgets/
│   ├── forms/
│   ├── sheets/
│   ├── dialogs/
│   └── states/
├── navigation/
│   └── feature_routes.dart
└── integration/
    ├── feature_capabilities.dart
    └── feature_events.dart
```

Simple features may retain their smaller existing structure.

There shall be no requirement to create empty directories or placeholder classes.

### 49\. Complete feature inventory — existing and proposed

The existing feature directories shall remain. Additional directories shall be introduced only when corresponding authoritative capabilities are available or formally designed.

```text
features/
├── accounting/                 # Existing
├── accruals/                   # Existing
├── aged_payables/              # Existing
├── aged_receivables/           # Existing
├── assets/                     # Existing
├── authentication/             # Existing
├── automation/                 # Existing
├── bank_reconciliation/        # Existing
├── banking/                    # Existing
├── books/                      # Existing
├── budgeting/                  # Existing
├── cashbook/                   # Existing
├── close/                      # Existing
├── depreciation/               # Existing
├── doubtful_debts/             # Existing
├── expenses/                   # Existing
├── facts/                      # Existing
├── find/                       # Existing
├── group_savings/              # Existing
├── household_finance/          # Existing
├── integrity/                  # Existing
├── invoicing/                  # Existing
├── multimodal/                 # Existing
├── npo/                        # Existing
├── opening_balances/           # Existing
├── organisations/              # Existing
├── overview/                   # Existing
├── payables/                   # Existing
├── payroll/                    # Existing
├── personal_finance/           # Existing
├── progress/                   # Existing
├── reporting/                  # Existing
├── stock_adjustments/          # Existing
├── suspense/                   # Existing
├── tax/                        # Existing
├── trend/                      # Existing
├── year_end/                   # Existing
│
├── receivables/                # Proposed
├── liabilities/                # Proposed
├── ownership/                  # Proposed
├── equity/                     # Proposed
├── investment/                 # Proposed
├── treasury/                   # Proposed
├── risk/                       # Proposed
├── insurance/                  # Proposed
├── pensions/                   # Proposed
├── costing/                    # Proposed
├── inventory/                  # Proposed
├── catalogue/                  # Proposed
├── transport/                  # Proposed
├── partnerships/               # Proposed
├── environmental/              # Proposed
├── compliance/                 # Proposed
├── audit/                      # Proposed
├── analytics/                  # Proposed
├── consolidation/              # Proposed
├── intelligence/               # Proposed
├── documents/                  # Proposed
├── import_export/              # Proposed
├── migration/                  # Proposed
├── integrations/               # Proposed
├── collaboration/              # Proposed
├── approvals/                  # Proposed
├── workflow/                   # Proposed
├── notifications/              # Proposed
├── security/                   # Proposed
├── data_management/            # Proposed
├── backup_recovery/            # Proposed
├── synchronisation/            # Proposed
├── monetization/               # Proposed
├── settings/                   # Proposed
├── onboarding/                 # Proposed
├── help/                       # Proposed
└── diagnostics/                # Proposed
```

These are presentation modules, not additional implementations of Rust domain crates.

### PART XVIII — ACCOUNTING FEATURE

### 50\. Existing accounting structure expanded

```text
features/accounting/
├── README.md
├── ACCOUNTING-UI-DESIGN.md
├── ACCOUNTING-UI-CONTRACT.md
├── feature_registration.dart
├── data/
│   ├── accounting_api_service.dart
│   ├── cash_movement.dart
│   ├── currency_exposure.dart
│   ├── exchange_differences.dart
│   ├── fx_restatement.dart
│   ├── general_ledger.dart
│   ├── position.dart
│   ├── accounting_repository.dart
│   └── accounting_response_mapper.dart
├── models/
│   ├── accounting_models.dart
│   ├── accounting_models.g.dart
│   ├── journal_entry_drafting.dart
│   ├── accounting_view_state.dart
│   └── statement_snapshot.dart
├── application/
│   ├── accounts/
│   │   ├── chart_of_accounts_controller.dart
│   │   └── account_detail_controller.dart
│   ├── journals/
│   │   ├── journal_draft_controller.dart
│   │   ├── journal_submission_controller.dart
│   │   ├── journal_reversal_controller.dart
│   │   └── journal_outcome_controller.dart
│   ├── ledger/
│   │   ├── ledger_query_controller.dart
│   │   └── ledger_navigation_controller.dart
│   └── statements/
│       ├── statement_query_controller.dart
│       ├── statement_refresh_controller.dart
│       └── statement_comparison_controller.dart
└── presentation/
    ├── account_picker_sheet.dart
    ├── balance_sheet_page.dart
    ├── cash_flow_statement_page.dart
    ├── chart_of_accounts_page.dart
    ├── currency_exposure_page.dart
    ├── exchange_differences_page.dart
    ├── fx_restatement_page.dart
    ├── general_ledger_page.dart
    ├── income_statement_page.dart
    ├── journal_entries_list_page.dart
    ├── journal_entry_detail_page.dart
    ├── journal_entry_form_page.dart
    ├── ledger_page.dart
    ├── trial_balance_page.dart
    ├── journals/
    │   ├── journal_line_editor.dart
    │   ├── journal_preview.dart
    │   └── journal_posting_status.dart
    ├── statements/
    │   ├── statement_table.dart
    │   ├── statement_period_selector.dart
    │   ├── statement_freshness.dart
    │   └── statement_drill_down.dart
    └── widgets/
        ├── account_balance_view.dart
        └── accounting_operation_status.dart
```

All existing accounting presentation files are retained in this proposed structure.

### 51\. Continuous accounting experience

Transaction entered

Flutter form or multimodal capture

Authoritative validation

Financial and security rules

Financial commitment

Ledger Core and database adapter

Accounting projections updated

Authoritative accounting architecture

Applicable reports refreshed

Reporting and event integration

User sees current financial position

Flutter presentation

Users shall be able to view applicable statements at any supported minute, hour, day, month or year without being forced to close a financial period first.

Period closing remains a legitimate accounting control, not a prerequisite for displaying ordinary current financial information.

Where projections are asynchronous, the application shall disclose the actual freshness and completeness of the displayed report.

### PART XIX — TRANSACTION ENTRY EXPERIENCE

### 52\. Unified transaction workflows

Vimbai shall provide simple and advanced transaction entry without requiring separate financial engines.

### Record a transaction

Money received

Money spent

Transfer

Sale

Purchase

Journal entry

Scan document

Voice entry

Proposed transaction entry interface. Available actions depend on the current Book and authoritative capabilities.

Existing features such as `expenses`, `facts`, `cashbook`, `invoicing`, `payables` and `accounting` shall register applicable transaction entry actions.

There shall not be another independent transaction-posting implementation in the application shell.

### PART XX — BOOK MANAGEMENT

### 53\. Existing Books feature expanded

```text
features/books/
├── README.md
├── BOOKS-UI-DESIGN.md
├── BOOKS-UI-CONTRACT.md
├── feature_registration.dart
├── data/
│   ├── book_context.dart
│   ├── book_sync_service.dart
│   ├── book_repository.dart
│   └── book_capability_repository.dart
├── models/
│   ├── book_models.dart
│   ├── book_view_state.dart
│   └── book_capability_view.dart
├── application/
│   ├── creation/
│   │   ├── create_book_controller.dart
│   │   └── book_creation_workflow.dart
│   ├── selection/
│   │   ├── book_selection_controller.dart
│   │   └── book_switch_controller.dart
│   ├── membership/
│   │   ├── invitation_controller.dart
│   │   ├── membership_controller.dart
│   │   └── member_access_controller.dart
│   ├── configuration/
│   │   ├── book_settings_controller.dart
│   │   └── book_capability_controller.dart
│   └── recovery/
│       ├── book_access_recovery.dart
│       └── book_key_recovery_workflow.dart
└── presentation/
    ├── book_activity_sheet.dart
    ├── book_inbox_page.dart
    ├── book_settings_sheet.dart
    ├── books_page.dart
    ├── create_book_wizard.dart
    ├── no_books_yet.dart
    ├── members/
    │   ├── book_members_page.dart
    │   └── invite_member_sheet.dart
    ├── access/
    │   ├── book_access_status.dart
    │   └── book_access_recovery_page.dart
    └── capabilities/
        └── book_capabilities_page.dart
```

### 54\. Book creation experience

Book creation shall discover the authoritative Book types, required configuration and applicable capabilities.

The creation wizard shall support identity, Book type, currency, jurisdiction, applicable accounting configuration, storage location and membership.

Only relevant questions shall appear for the selected Book.

Adding a Book to an organisation shall follow existing authoritative lifecycle rules. Flutter shall not invent unsupported detachment, transfer or deletion operations.

### PART XXI — AUTHENTICATION FEATURE

### 55\. Existing authentication expanded

```text
features/authentication/
├── data/
│   ├── auth_service.dart
│   └── authentication_repository.dart
├── models/
│   ├── user.dart
│   ├── authentication_state.dart
│   └── authentication_challenge.dart
├── application/
│   ├── login_controller.dart
│   ├── registration_controller.dart
│   ├── logout_controller.dart
│   ├── password_change_controller.dart
│   ├── password_recovery_controller.dart
│   ├── second_factor_controller.dart
│   └── passkey_controller.dart
└── presentation/
    ├── change_password_page.dart
    ├── login_page.dart
    ├── password_reset_page.dart
    ├── register_page.dart
    ├── second_factor_page.dart
    ├── two_step_settings_page.dart
    ├── device_enrolment_page.dart
    ├── active_sessions_page.dart
    └── authentication_recovery_page.dart
```

Authentication outcomes must come from the authoritative identity architecture.

Biometrics, passkeys and device credentials provide evidence through approved interfaces.

### PART XXII — MULTIMODAL AND OCR+ INTERFACE

### 56\. Existing multimodal feature expanded

```text
features/multimodal/
├── README.md
├── MULTIMODAL-UI-DESIGN.md
├── MULTIMODAL-UI-CONTRACT.md
├── data/
│   ├── multimodal_api_service.dart
│   ├── multimodal_repository.dart
│   └── capture_stream_adapter.dart
├── models/
│   ├── multimodal_models.dart
│   ├── multimodal_models.g.dart
│   ├── capture_session.dart
│   └── extraction_view_state.dart
├── application/
│   ├── capture/
│   │   ├── capture_controller.dart
│   │   ├── image_capture_controller.dart
│   │   ├── audio_capture_controller.dart
│   │   └── document_capture_controller.dart
│   ├── processing/
│   │   ├── processing_controller.dart
│   │   ├── streaming_controller.dart
│   │   └── processing_progress.dart
│   ├── review/
│   │   ├── extraction_review_controller.dart
│   │   ├── correction_controller.dart
│   │   └── confidence_presentation.dart
│   └── submission/
│       ├── reviewed_input_submission.dart
│       └── financial_workflow_handoff.dart
└── presentation/
    ├── multimodal_entry_window.dart
    ├── multimodal_input_page.dart
    ├── capture/
    │   ├── camera_capture_page.dart
    │   ├── audio_capture_page.dart
    │   ├── document_capture_page.dart
    │   └── batch_capture_page.dart
    ├── review/
    │   ├── extracted_fields_page.dart
    │   ├── source_document_preview.dart
    │   ├── extraction_correction_form.dart
    │   └── uncertain_field_indicator.dart
    └── progress/
        ├── processing_progress_view.dart
        └── interrupted_capture_view.dart
```

### 57\. Multimodal experience

### Capture financial information

Camera

Voice

Document

Image

Video

Text

### Authoritative recognition and extraction

Review extracted information

Supplier

Example supplier

Amount

125.50

Currency

USD

Account classification

Review required

Authorised financial submission

Illustrative capture workflow using synthetic example data.

OCR, speech recognition, document interpretation and financial classification remain authoritative multimodal responsibilities.

Flutter owns capture, streaming, correction, review and user confirmation.

### PART XXIII — INTELLIGENCE INTERFACE

### 58\. Proposed intelligence feature

```text
features/intelligence/
├── INTELLIGENCE-UI-DESIGN.md
├── data/
│   ├── intelligence_service.dart
│   └── intelligence_repository.dart
├── models/
│   ├── insight_view.dart
│   ├── recommendation_view.dart
│   └── explanation_view.dart
├── application/
│   ├── insight_controller.dart
│   ├── explanation_controller.dart
│   └── assistance_controller.dart
└── presentation/
    ├── intelligence_page.dart
    ├── insights/
    │   ├── financial_insights_page.dart
    │   ├── unusual_activity_view.dart
    │   └── opportunity_view.dart
    ├── explanations/
    │   ├── financial_explanation_view.dart
    │   └── evidence_reference_view.dart
    ├── assistance/
    │   ├── contextual_assistant.dart
    │   └── suggested_action_view.dart
    └── review/
        ├── recommendation_review.dart
        └── recommendation_confirmation.dart
```

Vimbai's intelligence interface shall support authoritative deterministic intelligence as well as optional approved model-assisted capabilities.

An external AI provider shall not be mandatory for ordinary accounting operations.

Suggestions must remain distinguishable from verified financial facts. The application shall not silently execute a financial recommendation.

### PART XXIV — REPORTING AND ANALYTICS

### 59\. Reporting

```text
features/reporting/
├── data/
│   ├── reporting_service.dart
│   └── reporting_repository.dart
├── models/
│   ├── report_descriptor.dart
│   ├── report_snapshot.dart
│   └── report_freshness.dart
├── application/
│   ├── report_query_controller.dart
│   ├── report_comparison_controller.dart
│   ├── report_export_controller.dart
│   └── report_refresh_controller.dart
└── presentation/
    ├── financial_ratios_page.dart
    ├── report_catalogue_page.dart
    ├── report_viewer_page.dart
    ├── filters/
    │   ├── period_filter.dart
    │   ├── organisation_filter.dart
    │   └── currency_filter.dart
    ├── comparison/
    │   ├── period_comparison_view.dart
    │   └── comparative_statement_view.dart
    ├── drill_down/
    │   ├── report_detail_view.dart
    │   └── source_transaction_view.dart
    └── export/
        ├── report_export_sheet.dart
        └── report_print_preview.dart
```

### 60\. Analytics

```text
features/analytics/
├── data/
│   ├── analytics_service.dart
│   └── analytics_repository.dart
├── models/
│   ├── analytical_measure.dart
│   └── analytical_snapshot.dart
├── application/
│   ├── analytics_controller.dart
│   └── scenario_query_controller.dart
└── presentation/
    ├── analytics_dashboard.dart
    ├── trends/
    ├── comparisons/
    ├── scenarios/
    ├── indicators/
    └── explanations/
```

Existing `overview/`, `progress/` and `trend/` features shall be reconciled with these interfaces to avoid duplicate dashboards and analytical calculations.

### PART XXV — OTHER EXISTING FINANCIAL FEATURES

### 61\. Required expansion of existing features

Every existing feature shall retain its existing pages, models and service adapters until controlled migration is complete.

| Feature             | Required presentation expansion                                                |
| ------------------- | ------------------------------------------------------------------------------ |
| Accruals            | Accrual schedules, adjustments, prepayments and authoritative posting previews |
| Aged payables       | Ageing buckets, supplier drill-down and as-of dates                            |
| Aged receivables    | Customer ageing, collection status and drill-down                              |
| Assets              | Asset register, lifecycle, depreciation, impairment and disposal               |
| Automation          | Rule configuration, execution outcomes, approvals and exceptions               |
| Bank reconciliation | Matching, discrepancies, evidence and reconciliation review                    |
| Banking             | Accounts, statements, currencies and bank-feed presentation                    |
| Budgeting           | Budget creation, revisions, scenarios and variance reports                     |
| Cashbook            | Cash accounts, receipts, disbursements and reconciliation                      |
| Close               | Closing checklist, exceptions and authoritative closure outcomes               |
| Depreciation        | Depreciation schedules, previews and posting                                   |
| Doubtful debts      | Provision evidence, review and authoritative adjustments                       |
| Expenses            | Expense capture, classification, attachments and approvals                     |
| Facts               | Economic event capture and source evidence                                     |
| Find                | Authorised search, filters and result navigation                               |
| Group savings       | Contributions, member records and group financial position                     |
| Household finance   | Shared expenditure, household accounts and member context                      |
| Integrity           | Ledger verification evidence and integrity exceptions                          |
| Invoicing           | Customers, sales, invoices, credits, returns and receipts                      |
| NPO                 | Funds, grants, donations and restricted fund reporting                         |
| Opening balances    | Initial balances, migration evidence and verification                          |
| Organisations       | Organisation structure, membership and Book relationships                      |
| Overview            | Current financial position and contextual summaries                            |
| Payables            | Suppliers, purchases, bills, due dates and settlements                         |
| Payroll             | Employees, payroll periods, approved calculations and statements               |
| Personal finance    | Personal financial records and applicable capabilities                         |
| Progress            | Goals, measures and authoritative progress                                     |
| Stock adjustments   | Inventory counts, discrepancies and adjustments                                |
| Suspense            | Unclassified records, investigation and resolution                             |
| Tax                 | Tax obligations, returns, evidence and authoritative calculations              |
| Trend               | Historical comparisons and trend visualisation                                 |
| Year-end            | Year-end review, adjustments and authoritative closing                         |

Financial calculations, classifications, depreciation methods, tax rules and posting semantics shall remain outside Flutter.

### PART XXVI — PROPOSED ADVANCED FINANCIAL FEATURES

### 62\. Assets, liabilities, equity and ownership

```text
features/
├── assets/
│   └── presentation/
│       ├── register/
│       ├── acquisition/
│       ├── depreciation/
│       ├── impairment/
│       ├── valuation/
│       ├── transfers/
│       └── disposal/
├── liabilities/
│   ├── data/
│   ├── models/
│   ├── application/
│   └── presentation/
│       ├── obligations/
│       ├── loans/
│       ├── leases/
│       ├── schedules/
│       └── settlements/
├── equity/
│   ├── data/
│   ├── models/
│   ├── application/
│   └── presentation/
│       ├── capital/
│       ├── reserves/
│       ├── distributions/
│       └── equity_statements/
└── ownership/
    ├── data/
    ├── models/
    ├── application/
    └── presentation/
        ├── owners/
        ├── ownership_interests/
        ├── ownership_changes/
        └── ownership_history/
```

### 63\. Investment, treasury and risk

```text
features/
├── investment/
│   ├── data/
│   ├── models/
│   ├── application/
│   └── presentation/
│       ├── portfolios/
│       ├── instruments/
│       ├── holdings/
│       ├── valuations/
│       ├── performance/
│       └── disclosures/
├── treasury/
│   ├── data/
│   ├── models/
│   ├── application/
│   └── presentation/
│       ├── cash_positions/
│       ├── liquidity/
│       ├── funding/
│       ├── exposures/
│       └── forecasts/
└── risk/
    ├── data/
    ├── models/
    ├── application/
    └── presentation/
        ├── risk_register/
        ├── assessments/
        ├── exposures/
        ├── scenarios/
        └── mitigation/
```

### 64\. Insurance, pensions and actuarial interfaces

```text
features/
├── insurance/
│   ├── data/
│   ├── models/
│   ├── application/
│   └── presentation/
│       ├── policies/
│       ├── premiums/
│       ├── claims/
│       ├── reserves/
│       ├── actuarial_results/
│       └── disclosures/
└── pensions/
    ├── data/
    ├── models/
    ├── application/
    └── presentation/
        ├── members/
        ├── contributions/
        ├── benefits/
        ├── obligations/
        ├── actuarial_assumptions/
        ├── actuarial_results/
        └── funding_status/
```

Actuarial models, assumptions evaluation, mortality calculations and financial valuations shall remain authoritative Rust responsibilities.

### 65\. Costing, inventory and catalogue

```text
features/
├── costing/
│   ├── data/
│   ├── models/
│   ├── application/
│   └── presentation/
│       ├── cost_centres/
│       ├── cost_objects/
│       ├── job_costing/
│       ├── process_costing/
│       ├── allocations/
│       └── cost_variances/
├── inventory/
│   ├── data/
│   ├── models/
│   ├── application/
│   └── presentation/
│       ├── items/
│       ├── locations/
│       ├── movements/
│       ├── counts/
│       ├── valuations/
│       └── availability/
└── catalogue/
    ├── data/
    ├── models/
    ├── application/
    └── presentation/
        ├── products/
        ├── services/
        ├── variants/
        ├── classifications/
        ├── pricing/
        └── units/
```

### 66\. Transport

```text
features/transport/
├── data/
├── models/
├── application/
└── presentation/
    ├── vehicles/
    ├── routes/
    ├── trips/
    ├── passengers/
    ├── freight/
    ├── fares/
    ├── fuel/
    ├── maintenance/
    ├── operating_expenses/
    ├── trip_revenue/
    └── profitability/
```

A transport operator shall use the same accounting, asset, expense, catalogue and reporting interfaces as other users, with transport-specific workflows added where needed.

### 67\. Institutional and specialised financial workflows

```text
features/
├── partnerships/
│   └── presentation/
│       ├── partners/
│       ├── contributions/
│       ├── allocations/
│       └── distributions/
├── environmental/
│   └── presentation/
│       ├── environmental_assets/
│       ├── obligations/
│       ├── measurements/
│       └── disclosures/
├── consolidation/
│   └── presentation/
│       ├── organisation_groups/
│       ├── reporting_entities/
│       ├── consolidation_runs/
│       ├── eliminations/
│       └── consolidated_statements/
└── receivables/
    └── presentation/
        ├── customer_accounts/
        ├── outstanding_balances/
        ├── collections/
        ├── adjustments/
        └── statements/
```

Each shall follow the standard feature architecture where appropriate.

Existing invoicing and aged receivables components shall be reused rather than copied into the proposed receivables module.

### PART XXVII — AUDIT, COMPLIANCE AND INTEGRITY

### 68\. Audit interface

```text
features/audit/
├── data/
├── models/
├── application/
└── presentation/
    ├── engagements/
    ├── audit_trails/
    ├── evidence/
    ├── findings/
    ├── exceptions/
    ├── working_papers/
    ├── verification/
    └── audit_reports/
```

### 69\. Compliance interface

```text
features/compliance/
├── data/
├── models/
├── application/
└── presentation/
    ├── obligations/
    ├── standards/
    ├── jurisdictions/
    ├── assessments/
    ├── deadlines/
    ├── evidence/
    ├── exceptions/
    └── disclosures/
```

The existing `integrity/` feature shall remain the presentation boundary for applicable ledger integrity verification.

Flutter must not independently certify compliance, audit correctness or ledger integrity.

### PART XXVIII — DOCUMENTS, MIGRATION AND INTEROPERABILITY

### 70\. Documents

```text
features/documents/
├── data/
├── models/
├── application/
└── presentation/
    ├── document_library/
    ├── document_capture/
    ├── document_viewer/
    ├── attachments/
    ├── classification/
    ├── search/
    ├── sharing/
    ├── retention/
    └── document_history/
```

### 71\. Import and export

```text
features/import_export/
├── data/
├── models/
├── application/
└── presentation/
    ├── import/
    │   ├── source_selection/
    │   ├── format_selection/
    │   ├── field_mapping/
    │   ├── validation/
    │   └── import_preview/
    ├── export/
    │   ├── export_selection/
    │   ├── format_configuration/
    │   └── export_progress/
    └── history/
        ├── import_history/
        └── export_history/
```

### 72\. Migration

```text
features/migration/
├── data/
├── models/
├── application/
└── presentation/
    ├── source_discovery/
    ├── paper_records/
    ├── spreadsheets/
    ├── external_systems/
    ├── opening_balances/
    ├── account_mapping/
    ├── currency_mapping/
    ├── duplicate_review/
    ├── reconciliation/
    ├── migration_preview/
    ├── migration_progress/
    └── migration_verification/
```

### 73\. Migration user experience

Select existing accounting source

Capture or import records

Map source fields and accounts

Review authoritative validation results

Resolve duplicates and discrepancies

Verify opening balances and reconciliation

Approve migration

Display migration evidence

Users shall be able to migrate from paper books, spreadsheets and compatible external accounting systems.

Financial migration semantics and reconciliation remain authoritative engine responsibilities.

### PART XXIX — COLLABORATION AND ORGANISATIONS

### 74\. Organisation management

```text
features/organisations/
├── data/
│   ├── organisation_service.dart
│   └── organisation_repository.dart
├── models/
│   ├── organisation_models.dart
│   └── organisation_view_state.dart
├── application/
│   ├── organisation_controller.dart
│   ├── membership_controller.dart
│   └── book_relationship_controller.dart
└── presentation/
    ├── organisation_page.dart
    ├── put_book_in_organisation_sheet.dart
    ├── structure/
    ├── members/
    ├── departments/
    ├── branches/
    ├── books/
    └── settings/
```

### 75\. Collaboration

```text
features/collaboration/
├── data/
├── models/
├── application/
└── presentation/
    ├── members/
    ├── invitations/
    ├── shared_workspaces/
    ├── activity/
    ├── comments/
    └── collaboration_settings/
```

### 76\. Approvals and workflows

```text
features/
├── approvals/
│   ├── data/
│   ├── models/
│   ├── application/
│   └── presentation/
│       ├── approval_inbox/
│       ├── approval_requests/
│       ├── approval_details/
│       ├── approval_evidence/
│       └── approval_history/
└── workflow/
    ├── data/
    ├── models/
    ├── application/
    └── presentation/
        ├── workflow_catalogue/
        ├── workflow_configuration/
        ├── tasks/
        ├── assignments/
        ├── exceptions/
        └── execution_history/
```

Workflow execution, approval validity and separation of duties shall remain authoritative.

### PART XXX — MONETIZATION INTERFACE

### 77\. Contextual subscription architecture

```text
features/monetization/
├── README.md
├── MONETIZATION-UI-DESIGN.md
├── data/
│   ├── entitlement_service.dart
│   ├── subscription_service.dart
│   └── monetization_repository.dart
├── models/
│   ├── entitlement_view.dart
│   ├── subscription_view.dart
│   ├── plan_descriptor.dart
│   └── trial_status.dart
├── application/
│   ├── book_entitlement_controller.dart
│   ├── subscription_controller.dart
│   ├── trial_controller.dart
│   └── subscription_recovery_controller.dart
└── presentation/
    ├── book_subscription_page.dart
    ├── applicable_plans_page.dart
    ├── plan_comparison_view.dart
    ├── entitlement_status_view.dart
    ├── upgrade_sheet.dart
    ├── trial_offer_view.dart
    └── subscription_management_page.dart
```

### 78\. Commercial presentation policy

The application shall display subscription options only within the applicable Book context.

Personal Basic shall remain free, without managed cloud storage, budgeting or financial analysis. Paid Personal capabilities shall start from the configured first paid tier, previously established at US$3 per month.

Personal shall not have a free trial. Applicable other Books may present the configured optional trial.

Pricing, entitlement enforcement, subscription state and trial eligibility shall be obtained from the authoritative monetization architecture rather than hardcoded into Flutter.

Adding another Book shall require registering its applicable presentation and entitlement descriptors, not rewriting the subscription interface.

### PART XXXI — SETTINGS, ONBOARDING AND HELP

### 79\. Settings

```text
features/settings/
├── data/
├── models/
├── application/
└── presentation/
    ├── appearance/
    ├── language/
    ├── accessibility/
    ├── privacy/
    ├── security/
    ├── notifications/
    ├── storage/
    ├── connectivity/
    ├── self_hosting/
    ├── synchronisation/
    ├── devices/
    ├── resource_preferences/
    └── application_information/
```

### 80\. Onboarding

```text
features/onboarding/
├── application/
│   ├── onboarding_controller.dart
│   └── onboarding_state.dart
└── presentation/
    ├── welcome_page.dart
    ├── language_selection_page.dart
    ├── deployment_selection_page.dart
    ├── account_setup_page.dart
    ├── book_setup_page.dart
    ├── migration_option_page.dart
    └── onboarding_completion_page.dart
```

Onboarding shall be progressively disclosed. Users must not be required to understand advanced accounting terminology before recording ordinary financial activity.

### 81\. Help

```text
features/help/
├── data/
├── application/
└── presentation/
    ├── help_centre/
    ├── contextual_help/
    ├── accounting_guidance/
    ├── tutorials/
    ├── troubleshooting/
    ├── accessibility_help/
    └── support/
```

Core offline help should remain available without internet connectivity.

### PART XXXII — INTERNATIONALISATION AND ACCESSIBILITY

### 82\. Localisation architecture

```text
lib/l10n/
├── README.md
├── app_en.arb
├── supported_locales.dart
├── localisation_controller.dart
├── terminology/
│   ├── financial_terminology.dart
│   └── terminology_context.dart
└── formatting/
    ├── locale_context.dart
    ├── date_presentation.dart
    ├── number_presentation.dart
    └── currency_presentation.dart
```

Additional ARB resources shall be added for supported languages.

The architecture shall accommodate African languages, international languages, right-to-left scripts and regional financial terminology.

Language support shall be data-driven and extensible rather than restricted to a fixed universal list.

### 83\. Exact monetary presentation

```text
core/formatting/
├── amount_formatter.dart
├── amount_input_parser.dart
├── currency_formatter.dart
├── quantity_formatter.dart
├── percentage_formatter.dart
├── date_formatter.dart
└── authoritative_rounding_view.dart
```

The existing `core/api/amount.dart` shall remain the compatibility foundation.

Authoritative money shall cross application boundaries without floating-point precision loss.

```json
{
  "amount": "12345678901234567890.550000",
  "currency": "USD"
}
```

The six-decimal wire convention shall not be mistaken for a universal internal financial precision limit.

### 84\. Accessibility requirements

| Area                | Required behaviour               |
| ------------------- | -------------------------------- |
| Screen readers      | Meaningful financial semantics   |
| Keyboard navigation | Complete applicable workflows    |
| Text scaling        | Responsive layout                |
| Contrast            | Accessible themes                |
| Colour blindness    | Non-colour status indicators     |
| Motor accessibility | Suitable interaction targets     |
| Reduced motion      | Respect user preferences         |
| Financial tables    | Accessible headers and values    |
| Charts              | Textual alternatives             |
| Forms               | Clear field errors               |
| Audio input         | Alternative text-based workflows |

Applicable interfaces shall target WCAG 2.2 AA and platform accessibility requirements, subject to actual verification.

### PART XXXIII — VALIDATION AND ERROR PRESENTATION

### 85\. Validation

```text
core/validation/
├── input_validation.dart
├── required_field_validation.dart
├── format_validation.dart
├── amount_input_validation.dart
├── document_input_validation.dart
├── authoritative_validation_result.dart
└── validation_error_mapping.dart
```

Flutter may validate input structure and provide immediate feedback.

It shall not independently establish that a transaction is financially valid.

### 86\. Error presentation

The existing `core/widgets/could_not_read.dart` shall be preserved and expanded through reusable application states.

```text
core/widgets/
├── could_not_read.dart
├── authoritative_error_view.dart
├── permission_refused_view.dart
├── engine_unavailable_view.dart
├── offline_restriction_view.dart
├── stale_information_view.dart
├── operation_indeterminate_view.dart
└── recovery_action_view.dart
```

A failed query must not be displayed as an empty account, zero balance or successful operation.

### PART XXXIV — RESILIENCE AND RECOVERY

### 87\. Recovery architecture

```text
core/recovery/
├── recovery_coordinator.dart
├── recovery_context.dart
├── recovery_result.dart
├── application/
│   ├── application_restoration.dart
│   └── interrupted_startup.dart
├── operations/
│   ├── pending_operation_reference.dart
│   ├── operation_outcome_resolver.dart
│   └── interrupted_operation.dart
├── sessions/
│   ├── session_restoration.dart
│   └── expired_session_recovery.dart
├── storage/
│   ├── storage_recovery_bridge.dart
│   └── storage_unavailable.dart
├── execution/
│   ├── engine_recovery.dart
│   └── execution_target_recovery.dart
└── connectivity/
    ├── interrupted_connection.dart
    └── connection_restoration.dart
```

### 88\. Financial interruption recovery

User submits financial operation

Application crashes, power fails or connection is interrupted

### Resolve authoritative operation outcome

Committed

Show existing result

Not committed

Safe authorised retry

Indeterminate

Reconcile first

The application shall never blindly repeat a financial operation merely because it did not receive a response.

### 89\. Failure isolation

| Failure                           | Required isolation             |
| --------------------------------- | ------------------------------ |
| Camera failure                    | Camera capture                 |
| Audio failure                     | Audio capture                  |
| Reporting failure                 | Affected report                |
| One Book unavailable              | Affected Book                  |
| One organisation unavailable      | Affected organisation          |
| Network unavailable               | Dependent connected operations |
| Remote infrastructure unavailable | Dependent remote operations    |
| Optional intelligence unavailable | Intelligence functionality     |
| Notification failure              | Notifications                  |
| Peripheral disconnected           | Affected peripheral            |
| Local engine unavailable          | Dependent local operations     |
| Storage exhausted                 | Affected writes                |

Failure in one organisation shall not bring down unrelated authorised workspaces.

### PART XXXV — DIAGNOSTICS AND OBSERVABILITY

### 90\. Diagnostics

```text
core/diagnostics/
├── diagnostic_event.dart
├── diagnostic_context.dart
├── diagnostics_coordinator.dart
├── logging/
│   ├── application_logger.dart
│   ├── log_category.dart
│   └── log_redaction.dart
├── performance/
│   ├── startup_metrics.dart
│   ├── frame_metrics.dart
│   └── application_latency.dart
├── health/
│   ├── application_health.dart
│   ├── engine_health_bridge.dart
│   └── storage_health_bridge.dart
├── tracing/
│   ├── correlation_context.dart
│   └── operation_trace_bridge.dart
└── export/
    ├── diagnostic_export.dart
    └── diagnostic_consent.dart
```

Diagnostics must not disclose credentials, private keys or unnecessary financial records.

External telemetry shall not be mandatory for normal application operation.

### PART XXXVI — ASSETS AND CONFIGURATION

### 91\. Shared assets

```text
assets/
├── README.md
├── branding/
│   ├── logos/
│   └── illustrations/
├── icons/
│   ├── navigation/
│   ├── financial/
│   ├── status/
│   └── accessibility/
├── fonts/
├── onboarding/
├── help/
├── empty_states/
├── error_states/
└── licences/
```

Platform launcher icons shall remain in their respective platform directories.

### 92\. Configuration

```text
configuration/
├── README.md
├── CONFIGURATION-CONTRACT.md
├── schemas/
│   ├── application.schema.json
│   ├── execution.schema.json
│   ├── endpoint.schema.json
│   └── resource_profile.schema.json
├── environments/
│   ├── development/
│   ├── testing/
│   ├── production/
│   ├── self_hosted/
│   └── disconnected/
├── compatibility/
│   ├── platform_matrix.json
│   └── capability_matrix.json
└── validation/
    └── configuration_validation.md
```

Configuration files must not contain production credentials or private signing keys.

The authoritative capability registry shall remain outside Flutter. Local configuration may control presentation and approved application behaviour, but not grant financial authority.

### PART XXXVII — CONTRACTS AND GENERATED BINDINGS

### 93\. Client contract integration

```text
contracts/
├── README.md
├── CONTRACT-CONSUMPTION.md
├── sources/
│   └── authoritative_contract_references.md
├── generation/
│   ├── generation_configuration.md
│   └── generation_ownership.md
├── compatibility/
│   ├── supported_contract_versions.md
│   └── compatibility_policy.md
└── verification/
    ├── serialization_conformance.md
    └── consumer_contract_tests.md

lib/generated/
├── README.md
├── contracts/
├── interoperability/
└── localisation/
```

Existing generated feature model files such as `accounting_models.g.dart` shall retain their established generation ownership unless deliberately migrated.

Flutter shall consume authoritative contracts rather than establish another independently maintained contract registry.

### PART XXXVIII — NATIVE ENGINE ARTIFACTS

### 94\. Shared native integration directory

```text
native/
├── README.md
├── NATIVE-INTEGRATION.md
├── engine/
│   ├── engine_source_reference.md
│   ├── engine_version_policy.md
│   └── artifact_manifest.schema.json
├── bindings/
│   ├── binding_generation.md
│   └── binding_compatibility.md
├── targets/
│   ├── android.md
│   ├── ios.md
│   ├── windows.md
│   ├── macos.md
│   ├── linux.md
│   └── web.md
└── verification/
    ├── artifact_integrity.md
    ├── abi_conformance.md
    └── release_provenance.md
```

This directory shall contain integration specifications and generated artifact references.

The actual financial engine source shall remain in the Rust workspace.

### PART XXXIX — PLATFORM DESIGN INTEGRATION

### 95\. Existing platform directories

| Directory | Existing design document | Responsibility |
| --------- | ------------------------ | -------------- |
| android/  | ANDROID-DESIGN.md        | Android host   |
| ios/      | IOS-DESIGN.md            | iOS host       |
| windows/  | WINDOWS-DESIGN.md        | Windows host   |
| macos/    | macOS-DESIGN.md          | macOS host     |
| linux/    | LINUX-DESIGN.md          | Linux host     |
| web/      | WEB-DESIGN.md            | Browser host   |

The master design shall establish common requirements.

The platform designs shall define how those requirements are realised using each operating system or browser.

### 96\. Cross-platform parity

| Capability               | Android | iOS    | Windows | macOS  | Linux  | Web         |
| ------------------------ | ------- | ------ | ------- | ------ | ------ | ----------- |
| Shared Flutter interface | Target  | Target | Target  | Target | Target | Target      |
| Native Rust execution    | Target  | Target | Target  | Target | Target | —           |
| Rust WebAssembly         | —       | —      | —       | —      | —      | Target      |
| Remote execution         | Target  | Target | Target  | Target | Target | Target      |
| Offline execution        | Target  | Target | Target  | Target | Target | Conditional |
| Secure storage           | Target  | Target | Target  | Target | Target | Conditional |
| Multimodal capture       | Target  | Target | Target  | Target | Target | Conditional |
| Self-hosting access      | Target  | Target | Target  | Target | Target | Target      |
| Accessibility            | Target  | Target | Target  | Target | Target | Target      |

This is a target compatibility matrix, not evidence that all capabilities currently work.

### PART XL — PERFORMANCE AND SCALABILITY

### 97\. Application performance architecture

The application shall avoid loading complete financial datasets into memory merely to display a small portion.

| Workload                     | Required approach                           |
| ---------------------------- | ------------------------------------------- |
| Large general ledger         | Cursor pagination and virtualised rendering |
| Large account catalogue      | Search and incremental retrieval            |
| Large documents              | Bounded streaming                           |
| Many Books                   | Lazy workspace initialisation               |
| Many organisations           | Scoped navigation and queries               |
| Complex financial statements | Authoritative projections                   |
| Real-time updates            | Scoped subscriptions                        |
| Large analytical workloads   | Authoritative engine execution              |
| Limited memory               | Adaptive caches and buffers                 |
| Limited electricity          | Reduced discretionary background activity   |
| Slow networks                | Resource-aware transfer                     |
| High-capacity workstations   | Appropriate concurrent presentation         |

### 98\. Resource adaptation profiles

Entry-level mobile device

Essential workflows, lazy loading, bounded caches

Ordinary mobile device

Expanded local capabilities and efficient capture

Laptop or desktop

Advanced tables, multi-window workflows and local execution

Enterprise workstation

Multiple workspaces and authoritative distributed processing

Conceptual resource profiles, not measured device performance.

Scalability shall come from the authoritative runtime, storage and distributed architecture combined with efficient Flutter presentation.

### PART XLI — TESTING

### 99\. Existing testing structure expanded

```text
test/
├── accounting_models_test.dart
├── amount_test.dart
├── app/
├── core/
├── features/
├── models/
├── design_system/
├── shared/
├── workspaces/
├── contracts/
├── interoperability/
├── security/
├── privacy/
├── concurrency/
├── resilience/
├── accessibility/
├── localisation/
├── compatibility/
└── support/
    ├── fakes/
    ├── mocks/
    ├── fixtures/
    ├── test_engine/
    ├── test_transport/
    └── test_storage/
```

All existing tests shall remain unless replaced by demonstrably equivalent or stronger coverage.

### 100\. Integration tests

```text
integration_test/
├── startup/
│   ├── application_startup_test.dart
│   └── offline_startup_test.dart
├── authentication/
│   ├── authoritative_login_test.dart
│   └── session_recovery_test.dart
├── books/
│   ├── create_book_test.dart
│   ├── switch_book_test.dart
│   └── book_isolation_test.dart
├── accounting/
│   ├── transaction_to_statement_test.dart
│   ├── journal_reversal_test.dart
│   └── continuous_reporting_test.dart
├── execution/
│   ├── local_engine_test.dart
│   ├── remote_engine_test.dart
│   └── wasm_engine_test.dart
├── synchronisation/
│   ├── offline_commit_test.dart
│   └── reconciliation_test.dart
├── multimodal/
│   ├── capture_to_review_test.dart
│   └── review_to_transaction_test.dart
├── resilience/
│   ├── interrupted_operation_test.dart
│   ├── process_recovery_test.dart
│   └── storage_exhaustion_test.dart
└── compatibility/
    ├── platform_capabilities_test.dart
    └── contract_compatibility_test.dart
```

### 101\. Financial verification boundary

| Test                         | Primary authority               |
| ---------------------------- | ------------------------------- |
| Monetary arithmetic          | Common Money                    |
| Accounting principles        | Accounting domain               |
| Transaction atomicity        | Ledger and database adapters    |
| Financial immutability       | Ledger Core                     |
| Authentication correctness   | Identity                        |
| Authorisation correctness    | Security architecture           |
| Synchronisation correctness  | Synchronisation architecture    |
| Flutter request construction | Flutter                         |
| Financial value presentation | Flutter                         |
| Context switching            | Flutter and runtime integration |
| Complete user workflow       | End-to-end integration tests    |

### PART XLII — BUILD, RELEASE AND DISTRIBUTION

### 102\. Tooling

```text
tooling/
├── README.md
├── generation/
│   ├── model_generation.md
│   ├── contract_generation.md
│   └── binding_generation.md
├── build/
│   ├── shared_build.md
│   ├── platform_build_matrix.md
│   └── native_artifact_integration.md
├── analysis/
│   ├── static_analysis.md
│   └── dependency_analysis.md
├── verification/
│   ├── test_execution.md
│   ├── contract_verification.md
│   └── release_verification.md
└── integration/
    ├── xtask_integration.md
    └── ci_integration.md
```

The existing Flutter build system shall remain authoritative for Flutter application compilation.

Repository-wide verification shall integrate with the existing XTASK architecture rather than create a competing verification system.

### 103\. Distribution

```text
distribution/
├── README.md
├── RELEASE-CONTRACT.md
├── manifests/
│   ├── release_manifest.schema.json
│   └── compatibility_manifest.schema.json
├── channels/
│   ├── development/
│   ├── testing/
│   ├── stable/
│   ├── enterprise/
│   └── self_hosted/
├── integrity/
│   ├── checksum_policy.md
│   ├── signing_policy.md
│   └── provenance_policy.md
└── recovery/
    ├── update_compatibility.md
    └── rollback_policy.md
```

Each supported platform shall produce its appropriate native or browser release artifact.

A consolidated release archive may contain independently verifiable platform artifacts, SHA-256 checksums, signatures, software bills of materials and compatibility information.

Signing keys must remain outside the repository.

### PART XLIII — BENCHMARKS, EVIDENCE AND DOCUMENTATION

### 104\. Benchmarks

```text
benchmarks/
├── README.md
├── methodology.md
├── startup/
├── responsiveness/
├── memory/
├── transaction_entry/
├── continuous_reporting/
├── large_books/
├── multi_workspace/
├── multimodal_streaming/
├── synchronisation/
├── power_efficiency/
└── results/
    └── benchmark_result.schema.json
```

### 105\. Verification

```text
verification/
├── README.md
├── architecture/
├── dependencies/
├── contracts/
├── interoperability/
├── financial_presentation/
├── security/
├── privacy/
├── offline/
├── concurrency/
├── resilience/
├── accessibility/
├── compatibility/
├── performance/
└── readiness/
    ├── acceptance_criteria.md
    └── readiness_report.schema.json
```

### 106\. Evidence

```text
evidence/
├── README.md
├── evidence.schema.json
├── builds/
├── tests/
├── financial_conformance/
├── security/
├── compatibility/
├── accessibility/
├── performance/
└── releases/
```

### 107\. Documentation

```text
docs/
├── README.md
├── architecture/
│   ├── application_overview.md
│   ├── authority_boundaries.md
│   ├── feature_architecture.md
│   └── platform_integration.md
├── development/
│   ├── environment_setup.md
│   ├── adding_features.md
│   ├── adding_books.md
│   └── adding_platform_capabilities.md
├── user_experience/
│   ├── design_system.md
│   ├── navigation.md
│   ├── accessibility.md
│   └── financial_presentation.md
├── security/
├── privacy/
├── offline/
├── deployment/
├── self_hosting/
├── migration/
├── recovery/
└── troubleshooting/
```

Every authored component shall have documentation appropriate to its complexity.

### PART XLIV — MANDATORY ARCHITECTURAL INVARIANTS

### 108\. Financial correctness

| ID      | Requirement                                   |
| ------- | --------------------------------------------- |
| FLT-001 | Never implement another Ledger Core           |
| FLT-002 | Never establish independent financial truth   |
| FLT-003 | Never duplicate accounting principles         |
| FLT-004 | Preserve exact monetary values                |
| FLT-005 | Preserve authoritative rounding semantics     |
| FLT-006 | Never represent failed reads as zero balances |
| FLT-007 | Never display drafts as posted transactions   |
| FLT-008 | Preserve authoritative transaction identities |
| FLT-009 | Preserve financial traceability               |
| FLT-010 | Resolve indeterminate operation outcomes      |
| FLT-011 | Never blindly retry financial writes          |
| FLT-012 | Preserve authoritative transaction boundaries |
| FLT-013 | Preserve financial record immutability        |
| FLT-014 | Disclose report freshness                     |
| FLT-015 | Support continuous financial reporting        |

### 109\. Security and privacy

| ID      | Requirement                                           |
| ------- | ----------------------------------------------------- |
| FLT-016 | Authentication shall remain authoritative             |
| FLT-017 | Authorisation shall remain authoritative              |
| FLT-018 | Device authentication shall provide evidence          |
| FLT-019 | Never fabricate authenticated sessions                |
| FLT-020 | Preserve Book isolation                               |
| FLT-021 | Preserve organisation isolation                       |
| FLT-022 | Preserve operation context during Book switching      |
| FLT-023 | Protect sensitive credentials                         |
| FLT-024 | Never introduce competing Book key authority          |
| FLT-025 | Minimise platform permissions                         |
| FLT-026 | Redact sensitive diagnostics                          |
| FLT-027 | Never silently disclose local financial data remotely |
| FLT-028 | Never bypass transport certificate validation         |
| FLT-029 | Treat imported content as untrusted                   |
| FLT-030 | Never rely on hidden controls for security            |

### 110\. Offline and resilience

| ID      | Requirement                                        |
| ------- | -------------------------------------------------- |
| FLT-031 | Support authorised offline startup                 |
| FLT-032 | Support verified local execution                   |
| FLT-033 | Distinguish drafts from committed operations       |
| FLT-034 | Never use mock storage as financial authority      |
| FLT-035 | Reconcile existing synchronisation implementations |
| FLT-036 | Never duplicate financial replication algorithms   |
| FLT-037 | Recover interrupted application workflows          |
| FLT-038 | Recover from process termination                   |
| FLT-039 | Recover from network interruption                  |
| FLT-040 | Handle storage exhaustion safely                   |
| FLT-041 | Isolate unrelated feature failures                 |
| FLT-042 | Isolate unrelated Book failures                    |
| FLT-043 | Isolate unrelated organisation failures            |
| FLT-044 | Preserve compatible recovery across updates        |
| FLT-045 | Never depend on graceful shutdown for commitment   |

### 111\. Scalability and maintainability

| ID      | Requirement                                         |
| ------- | --------------------------------------------------- |
| FLT-046 | Preserve existing feature architecture              |
| FLT-047 | Preserve existing useful tests                      |
| FLT-048 | Maintain one authoritative application entry point  |
| FLT-049 | Avoid competing state-management systems            |
| FLT-050 | Avoid competing transport implementations           |
| FLT-051 | Reuse approved platform plugins                     |
| FLT-052 | Support capability-driven execution                 |
| FLT-053 | Support bounded streaming                           |
| FLT-054 | Support cursor pagination                           |
| FLT-055 | Support virtualised financial tables                |
| FLT-056 | Support resource-aware presentation                 |
| FLT-057 | Avoid arbitrary universal financial limits          |
| FLT-058 | Initialise features lazily where appropriate        |
| FLT-059 | Maintain explicit dependency boundaries             |
| FLT-060 | Avoid circular feature dependencies                 |
| FLT-061 | Add Books without rewriting unrelated features      |
| FLT-062 | Add platforms without rewriting financial workflows |
| FLT-063 | Add languages without rewriting business logic      |
| FLT-064 | Keep generated files generated                      |
| FLT-065 | Avoid placeholder implementations                   |

### 112\. Verification and interoperability

| ID      | Requirement                              |
| ------- | ---------------------------------------- |
| FLT-066 | Consume authoritative contracts          |
| FLT-067 | Verify native ABI compatibility          |
| FLT-068 | Verify WebAssembly compatibility         |
| FLT-069 | Verify serialization conformance         |
| FLT-070 | Verify large monetary values             |
| FLT-071 | Verify concurrent Book contexts          |
| FLT-072 | Verify authentication recovery           |
| FLT-073 | Verify offline financial workflows       |
| FLT-074 | Verify end-to-end reporting              |
| FLT-075 | Verify accessibility                     |
| FLT-076 | Verify platform compatibility            |
| FLT-077 | Verify release provenance                |
| FLT-078 | Document authored components             |
| FLT-079 | Preserve repository governance           |
| FLT-080 | Require formal evidence for D4 readiness |

### PART XLV — IMPLEMENTATION ROADMAP

### 113\. Ordered implementation programme

| Stage | Required work                                       |
| ----- | --------------------------------------------------- |
| 1     | Complete repository governance discovery            |
| 2     | Audit existing Flutter source files                 |
| 3     | Audit existing tests and migration baseline         |
| 4     | Reconcile all six platform design documents         |
| 5     | Establish authoritative responsibility boundaries   |
| 6     | Establish master Flutter design and contracts       |
| 7     | Reconcile package dependencies and lockfile         |
| 8     | Consolidate application entry point                 |
| 9     | Expand bootstrap and dependency composition         |
| 10    | Establish production configuration                  |
| 11    | Reconcile API transport                             |
| 12    | Establish scoped operation contexts                 |
| 13    | Reconcile authentication and session lifecycle      |
| 14    | Establish authoritative execution interface         |
| 15    | Verify existing Rust interoperability               |
| 16    | Establish native engine integration                 |
| 17    | Establish browser-compatible execution              |
| 18    | Reconcile exact monetary representation             |
| 19    | Reconcile SQLite consumers                          |
| 20    | Isolate mock persistence                            |
| 21    | Reconcile Book cryptography                         |
| 22    | Reconcile existing synchronisation services         |
| 23    | Establish operation recovery                        |
| 24    | Establish concurrency boundaries                    |
| 25    | Establish shared platform abstractions              |
| 26    | Establish design system                             |
| 27    | Establish responsive application shell              |
| 28    | Expand existing Book service catalogue              |
| 29    | Establish extensible Book workspaces                |
| 30    | Expand existing accounting workflows                |
| 31    | Verify transaction-to-statement processing          |
| 32    | Expand remaining existing financial features        |
| 33    | Establish multimodal streaming                      |
| 34    | Establish document and migration interfaces         |
| 35    | Establish intelligence presentation                 |
| 36    | Establish continuous reporting interfaces           |
| 37    | Establish advanced financial features               |
| 38    | Establish organisation and collaboration interfaces |
| 39    | Establish approval and workflow presentation        |
| 40    | Establish contextual monetization presentation      |
| 41    | Establish localisation                              |
| 42    | Establish accessibility                             |
| 43    | Establish adaptive resource management              |
| 44    | Establish privacy-preserving diagnostics            |
| 45    | Establish release and update compatibility          |
| 46    | Expand unit and widget tests                        |
| 47    | Establish end-to-end integration tests              |
| 48    | Establish financial conformance tests               |
| 49    | Establish resilience and concurrency tests          |
| 50    | Establish cross-platform compatibility tests        |
| 51    | Establish performance benchmarks                    |
| 52    | Establish release integrity verification            |
| 53    | Complete per-file documentation                     |
| 54    | Complete independent verification                   |
| 55    | Assess formal D4 readiness                          |

### PART XLVI — D4 READINESS

### 114\. Proposed readiness gates

Proposed Flutter verification checklist

### 0 / 40

### 0%

Repository governance reconciled

Existing Flutter source audited

Existing tests reconciled

Six platform designs reconciled

Authoritative boundaries documented

Application entry point reconciled

Dependency graph verified

Production configuration verified

API transport verified

Scoped Book contexts verified

Authentication verified

Native Rust integration verified

WebAssembly integration verified where supported

Exact monetary conformance verified

Local database authority reconciled

Book cryptography reconciled

Synchronisation reconciled

Interrupted operation recovery verified

Concurrent workflows verified

Shared design system established

Extensible Book registry verified

Existing features reconciled

Continuous accounting verified

Multimodal integration verified

Document migration verified

Reporting freshness verified

Organisation isolation verified

Commercial entitlement integration verified

Accessibility verified

Localisation verified

Resource-constrained operation verified

Offline startup verified

Offline financial execution verified

Cross-platform compatibility verified

Security and privacy verified

Performance benchmarks completed

Release provenance verified

Per-file documentation completed

Independent evidence available

Formal repository D4 criteria satisfied

Reset checklist

This checklist is a proposed assessment instrument, not a measured readiness score. The formal repository D4 criteria remain authoritative.

### PART XLVII — PER-FILE DOCUMENTATION STANDARD

### 115\. Required documentation

Every authored Dart file, configuration, test, integration specification and substantial application component shall document applicable information.

| Field         | Required information                      |
| ------------- | ----------------------------------------- |
| Purpose       | Why the component exists                  |
| Ownership     | What it owns                              |
| Authority     | Which authoritative component it consumes |
| Boundaries    | Responsibilities it must not implement    |
| Dependencies  | Approved dependencies                     |
| Inputs        | Accepted data                             |
| Outputs       | Produced results                          |
| Lifecycle     | Initialisation and disposal               |
| Context       | User, Book and organisation scope         |
| Concurrency   | Asynchronous and concurrent behaviour     |
| Security      | Trust boundaries                          |
| Privacy       | Sensitive information handling            |
| Offline       | Supported offline behaviour               |
| Errors        | Expected failure conditions               |
| Recovery      | Restoration behaviour                     |
| Performance   | Resource considerations                   |
| Accessibility | Applicable accessibility requirements     |
| Compatibility | Platform and contract requirements        |
| Verification  | Associated tests                          |

Generated files shall reference their authoritative generation sources.

### PART XLVIII — ACCEPTANCE SCENARIOS

### 116\. Mandatory end-to-end scenarios

| Scenario                                  | Expected outcome                            |
| ----------------------------------------- | ------------------------------------------- |
| First application launch                  | Appropriate onboarding                      |
| Authorised offline launch                 | Supported local capabilities                |
| Invalid password                          | Authoritative refusal                       |
| Session expires                           | Safe renewal or reauthentication            |
| Switch Book during transaction submission | Original operation context preserved        |
| Open multiple Books                       | Independent scoped workspaces               |
| Record expense                            | Authoritative financial processing          |
| Save journal draft                        | Excluded from posted balances               |
| Post journal                              | Authoritative commitment                    |
| Reverse journal                           | Authoritative reversal                      |
| View current statements                   | Current available authoritative projections |
| View historical statements                | Correct requested reporting context         |
| Enter very large monetary value           | No precision loss                           |
| Scan paper receipt                        | Capture, extraction and review              |
| Import accounting spreadsheet             | Validated migration workflow                |
| Browser or application crashes            | Recover operation outcome                   |
| Power fails during posting                | No duplicate commitment                     |
| Storage becomes full                      | Safe restriction and recovery               |
| Internet disconnects                      | Applicable local operation continues        |
| Internet reconnects                       | Authoritative synchronisation resumes       |
| One Book becomes unavailable              | Unrelated Books remain usable               |
| Organisation infrastructure fails         | Unrelated contexts remain isolated          |
| User adds another Book type               | Existing features remain reusable           |
| User changes language                     | Financial truth unchanged                   |
| User changes device time                  | Authoritative ordering preserved            |
| User upgrades subscription                | Authoritative entitlement refresh           |
| Unsupported peripheral                    | Unrelated workflows remain available        |
| Application update                        | Compatible state and data preserved         |
| Malicious imported file                   | Safe rejection or isolated processing       |
| Tampered release artifact                 | Verification fails                          |

### PART XLIX — REPOSITORY VERIFICATION STATUS

### 117\. Actual inspection and remaining work

| Item                                            | Status                    |
| ----------------------------------------------- | ------------------------- |
| Repository access                               | Successful                |
| Pinned commit                                   | Verified                  |
| Recursive Flutter inventory                     | All 665 entries retrieved |
| Existing root structure                         | Verified                  |
| Existing 38 feature directories                 | Verified                  |
| Six platform design document paths              | Verified                  |
| Existing test inventory                         | Verified                  |
| pubspec.yaml                                    | Fully read                |
| Root main.dart                                  | Fully read                |
| lib/main.dart                                   | Fully read                |
| lib/app/config.dart                             | Fully read                |
| book_context.dart                               | Fully read                |
| journal_entry_drafting.dart                     | Fully read                |
| book_services_catalog.dart                      | Partially read            |
| api_client.dart                                 | Partially read            |
| local_database.dart                             | Partially read            |
| book_sync_service.dart                          | Partially read            |
| auth_service.dart                               | Partially read            |
| Complete source audit                           | Pending                   |
| Complete platform design content reconciliation | Pending                   |
| Current Rust dependency and ABI audit           | Pending                   |
| Complete repository governance audit            | Pending                   |
| Flutter compilation                             | Not executed              |
| Existing test execution                         | Not executed              |
| Proposed architecture implementation            | Not performed             |
| Repository modifications                        | None                      |
| Formal D4 certification                         | Pending                   |

### 118\. Important limitations and design decisions

I read the actual repository inventory and selected source files before establishing this design.

However, I have not read every source file within the 665-entry directory tree or the complete contents of all six existing platform design documents at the pinned commit.

The proposed directory expansions, view-model architecture, scoped workspaces, shared execution interface and additional feature modules are architectural recommendations, not claims that those implementations already exist.

The largest unresolved technical issues are:

* Reconciliation of existing Flutter SQLite and cryptographic responsibilities with authoritative Rust components.

* Verification of native Rust and WebAssembly execution interfaces.

* Reconciliation of existing synchronisation implementations.

* Removal of production dependence on demonstration persistence.

* Preservation of existing behaviour during migration.

These must be resolved before claiming complete implementation readiness.

### PART L — IMMEDIATE IMPLEMENTATION PRIORITIES

### 119\. Recommended priority order

| Priority | Required work                                         |
| -------- | ----------------------------------------------------- |
| P0       | Complete repository and governance audit              |
| P0       | Establish authoritative Rust execution integration    |
| P0       | Reconcile financial persistence                       |
| P0       | Reconcile Book cryptography                           |
| P0       | Preserve exact monetary semantics                     |
| P0       | Establish scoped Book and operation contexts          |
| P0       | Establish interrupted-operation recovery              |
| P0       | Verify transaction entry through financial statements |
| P1       | Expand existing Book capability catalogue             |
| P1       | Establish shared design system                        |
| P1       | Establish responsive application shell                |
| P1       | Reconcile existing 38 features                        |
| P1       | Verify all six platform integrations                  |
| P1       | Establish offline and synchronisation conformance     |
| P2       | Expand advanced financial presentation                |
| P2       | Expand intelligence and multimodal interaction        |
| P2       | Expand enterprise and institutional interfaces        |
| P2       | Expand specialised industry workspaces                |

The first priority is not creating more screens. It is ensuring that the existing screens communicate with a correct, secure and authoritative financial engine.

### PART LI — PERMANENT ARCHITECTURAL PRINCIPLE

### 120\. Final responsibility separation

### People and organisations

Individuals · Households · Communities · Businesses · Institutions

### Vimbai Flutter

Interaction, presentation, capture and user workflows

### Authoritative application orchestration

Execution, security, context and financial workflows

Common financial primitives

Financial domains

Runtime and security

Database adapters

### Ledger Core

Authoritative financial truth

Vimbai Flutter shall make the complete financial architecture accessible without requiring users to understand its internal complexity.

An individual should be able to record an expense in seconds. An accountant should be able to investigate detailed financial records. A company should be able to manage complex operations. An international organisation should be able to use independently controlled infrastructure.

All shall use the same authoritative financial architecture.

Six platforms. Extensible Books. Reusable features. One Flutter application. One authoritative Rust financial engine. One financial truth.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 095 reconciliation.** Static Dart import/schema/preflight checks are distinct from executing Flutter app restart and persistence tests. See [xtask companion coverage](../../review/BATCH-095-XTASK-COVERAGE.md).

**Batch 093 implementation handoff reconciliation.** Present profile change separately from directory moves, Company creation and independently authorized archive reads. See [operation contracts](../../review/BATCH-093-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-093-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 088 reconciliation.** Display authorized local, inert sync and separately posted states independently. See [state model and fault oracle](../../review/BATCH-088-HUSTLE-STATE-AND-FAULT-ORACLE.md).

**Batch 087 implementation handoff reconciliation.** Preserve exact local operation identities and frozen drafts across local schema upgrades and device restart. See [operation contracts](../../review/BATCH-087-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-087-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 086 implementation handoff reconciliation.** Pin exact framed wire format to frozen origin bytes and do not regenerate a pending sale from the view. See [operation contracts](../../review/BATCH-086-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-086-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 085 implementation handoff reconciliation.** Use strict exact sale money, admitted Book context and provisional local acknowledgement only. See [operation contracts](../../review/BATCH-085-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-085-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** Show opening claim, provider disposition, expected debit, confirmed bank debit, separately confirmed recovery and posted journal as distinct visible stages with exact Money. See [operation contracts](../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Show exact Money, pending versus confirmed tender, expected versus received bank net, and unknown posting independently. Never float-collapse legacy and new amounts. See [operation contracts](../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Separate observed paid, qualified advance, applied amount, open liability and posting with exact Money. Offline drafts never show authoritative applied status. See [operation contracts](../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Show exact physical, held and available independently, and visibly distinguish customer delivery, invoice, cash observation and posting. See [operation contracts](../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Show reserved, dispatched, in transit, received, saleable and held independently, with exact quantities and narrow read authority. See [operation contracts](../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Keep captured observations blind under least privilege across UI, caching, analytics and export. Hide neither approved partials nor unknown states from authorized reviewers. See [operation contracts](../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Show delivered, accepted, held, matched, owed, observed paid and posted independently. A USD25 document with USD22.50 eligible is not an approved USD22.50 debt by default. See [operation contracts](../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Show exact monetary and physical evidence without conflating pending, unknown, accepted, issued, observed or posted stages. See [operation contracts](../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Route portable inspection into a scoped staging UI, not into Book creation or automatic submission. Report independently whether accepted data, local drafts and write access recovered. See [operation contracts](../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Show exact amount and uncertainty consistently across screen, accessibility and exports. Track enrolled local draft separately from accepted month review. See [operation contracts](../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Separate provisional, partial, inaccessible, inactive and finalized close views. A zero amount requires complete covered evidence. Screen, accessibility and localized monetary views do not assert durable effect. See [operation contracts](../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** Current remote-only createBook must continue surfacing engine unavailability. New local pending-sale support must recover the same key and digest after restart and must distinguish pending, rejected, unknown and accepted. See [operation contracts](../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** The remote-only Book profile must retain engine-unavailable behavior. A qualified local profile may persist provisional records without asserting shared-state acceptance. Candidate migrations preserve exact wire semantics, read old archives under permission and do not silently enable a second writer. [Implementation gates](../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.

**Batch 106 reconciliation.** The scoped Flutter file register extends the design to exact Dart and native/build files, including separately reviewed Books offline, signed receipt and exact amount boundaries. [Coverage and scope](../../review/BATCH-106-PATH-COVERAGE.md).

**Batch 107 reconciliation.** Separate scoped navigation and runtime discovery, durable local custody, owner outcome and actual replica application. See [depth review](../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md).
