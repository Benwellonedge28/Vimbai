Worked for 1m 27s

### VIMBAI WEB — COMPREHENSIVE SYSTEM DESIGN

### Browser-native financial application hosting, WebAssembly, offline execution, security, concurrency, resilience, scalability and sovereign deployment

| Attribute                         | Specification                                           |
| --------------------------------- | ------------------------------------------------------- |
| Repository                        | Benwellonedge28/Vimbai                                  |
| Target directory                  | Vimbai/apps/flutter/web/                                |
| Master design document            | WEB-DESIGN.md                                           |
| Normative specification           | WEB-CONTRACT.md                                         |
| Architectural classification      | Browser application host                                |
| Presentation framework            | Flutter Web                                             |
| Target local execution technology | Rust WebAssembly                                        |
| Financial authority               | Existing authoritative Rust architecture                |
| Target design readiness           | D4                                                      |
| Development strategy              | Expand existing implementation                          |
| Operating model                   | Offline-first, privacy-first, self-hosted and federated |
| Inspected commit                  | 942dcffaccfd1c67b3a589c727eb35b552195838                |

### PART I — EXISTING REPOSITORY INSPECTION

### 1\. Verified repository baseline

I accessed the actual Vimbai repository through the Repository Manager and retrieved the complete recursive inventory of [`apps/flutter/web/`](https://github.com/Benwellonedge28/Vimbai/tree/942dcffaccfd1c67b3a589c727eb35b552195838/apps/flutter/web?utm_source=chatgpt.com).

The directory currently contains eight repository entries: seven files and one subdirectory.

It is an existing Flutter web platform directory, not an independent Rust crate. Its expansion must preserve Flutter's existing build architecture while integrating the authoritative Rust financial engine through approved browser-compatible interfaces.

### 2\. Existing directory structure

```text
Vimbai/apps/flutter/web/
├── favicon.png
├── index.html
├── manifest.json
└── icons/
    ├── Icon-192.png
    ├── Icon-512.png
    ├── Icon-maskable-192.png
    └── Icon-maskable-512.png
```

### 2.1 Existing file inventory

| File                        | Repository size |
| --------------------------- | --------------- |
| index.html                  | 2,130 bytes     |
| manifest.json               | 936 bytes       |
| favicon.png                 | 917 bytes       |
| icons/Icon-192.png          | 5,292 bytes     |
| icons/Icon-512.png          | 8,252 bytes     |
| icons/Icon-maskable-192.png | 5,594 bytes     |
| icons/Icon-maskable-512.png | 20,998 bytes    |

The existing directory provides the initial browser application shell and installation assets.

There are no separately tracked WebAssembly integration modules, browser workers, browser storage adapters, web-specific tests or deployment configurations within this directory at the inspected commit. Equivalent functionality elsewhere in the repository must be reconciled before adding new components.

### 3\. Verified `index.html` implementation

The existing `index.html` is a standard Flutter browser application shell.

Its verified responsibilities include:

* HTML document initialisation.

* Flutter base-path configuration.

* UTF-8 character encoding.

* Browser compatibility metadata.

* Mobile web application metadata.

* Apple touch icon registration.

* Favicon registration.

* Web application manifest registration.

* Asynchronous Flutter bootstrap loading.

The existing Flutter base-path configuration is:

```html
<base href="$FLUTTER_BASE_HREF">
```

This is important for Vimbai's self-hosting architecture because installations may be deployed at a domain root or under an organisational subdirectory.

The existing application startup mechanism is:

```html
<script src="flutter_bootstrap.js" async></script>
```

This mechanism shall be preserved and expanded through Flutter's supported bootstrap customisation rather than replaced with a competing application loader.

### 3.1 Existing HTML limitations

| Existing configuration                     | Required improvement                                                  |
| ------------------------------------------ | --------------------------------------------------------------------- |
| Title vimbai_mobile_client                 | Controlled production branding                                        |
| Description A new Flutter project.         | Accurate Vimbai description                                           |
| Flutter-generated bootstrap                | Preserve and extend                                                   |
| Commented viewport configuration           | Reconcile with Flutter responsive layout                              |
| Legacy IE=Edge metadata                    | Review against supported browsers                                     |
| No authored startup failure interface      | Establish accessible recovery interface                               |
| No explicit document language              | Establish localisation integration                                    |
| No authored browser capability discovery   | Establish                                                             |
| No explicit browser security configuration | Establish through deployment headers and applicable document policies |
| No authored offline recovery interface     | Establish                                                             |

Security headers must primarily be enforced by the deployment environment. Their absence from `index.html` alone does not establish that they are absent from every existing server deployment.

### 4\. Verified web application manifest

The actual `manifest.json` contains the following configuration:

| Property                    | Existing value         |
| --------------------------- | ---------------------- |
| name                        | vimbai_mobile_client   |
| short_name                  | vimbai_mobile_client   |
| start_url                   | .                      |
| display                     | standalone             |
| background_color            | #0175C2                |
| theme_color                 | #0175C2                |
| description                 | A new Flutter project. |
| orientation                 | portrait-primary       |
| prefer_related_applications | false                  |

The manifest also references four existing application icons, including two maskable icons.

### 4.1 Required manifest improvements

The manifest shall support:

* Stable application identity.

* Controlled application naming.

* Explicit application scope.

* Responsive desktop, tablet and mobile operation.

* Appropriate installation metadata.

* Localised application descriptions.

* Optional supported application shortcuts.

* Approved file-handling capabilities.

* Approved sharing capabilities.

* Self-hosted installation paths.

The current `portrait-primary` orientation restriction should be removed or changed to an unrestricted orientation policy following compatibility verification.

Vimbai Web must not be designed exclusively as a mobile application.

### 5\. Verified Flutter dependencies

I also inspected the actual `apps/flutter/pubspec.yaml` and `apps/flutter/lib/main.dart` at the same repository commit.

The existing Flutter application declares the following relevant dependencies:

| Dependency         | Declared version | Web reconciliation requirement                           |
| ------------------ | ---------------- | -------------------------------------------------------- |
| shared_preferences | ^2.2.3           | Browser preference storage                               |
| http               | ^1.2.1           | Browser transport restrictions                           |
| connectivity_plus  | ^6.0.3           | Browser connectivity evidence                            |
| decimal            | ^2.3.3           | Authoritative monetary boundary                          |
| intl               | ^0.19.0          | Regional presentation                                    |
| image_picker       | ^1.1.1           | Browser document and image access                        |
| record             | ^7.0.0           | Browser audio recording                                  |
| sqflite            | ^2.3.2           | Browser database compatibility                           |
| path_provider      | ^2.1.3           | Browser storage abstraction                              |
| provider           | ^6.1.2           | Existing application state                               |
| uuid               | ^4.4.0           | Identifier compatibility                                 |
| pointycastle       | ^3.9.1           | Existing cryptographic consumers                         |
| path               | ^1.9.0           | Filesystem abstraction                                   |
| json_annotation    | ^4.9.0           | Serialization                                            |
| sqflite_common_ffi | ^2.4.7           | Development dependency; browser compatibility assessment |

The declared Dart SDK constraint is:

```yaml
environment:
  sdk: '>=3.8.0 <4.0.0'
```

The declared dependencies do not establish that all existing Flutter application features work in browsers.

In particular, native filesystem paths, SQLite access, cryptographic storage and session persistence require explicit browser compatibility reconciliation.

### 6\. Verified application startup and authentication

The existing `main.dart`:

* Instantiates `AuthService`.

* Assigns `AuthService.refreshSession` to `ApiClient.beforeRequest`.

* Starts the Flutter application.

* Checks existing login status.

* Displays either the login page or home page.

* Handles session termination through navigation.

* Displays a loading indicator during session discovery.

This existing application architecture shall be reused.

The web implementation must reconcile session refreshing across multiple browser tabs, offline authentication policy, browser credential storage and session termination.

It must not introduce a competing authentication system.

### 7\. Verified monetary contract

The actual repository's [`rust/MONEY.md`](https://github.com/Benwellonedge28/Vimbai/blob/942dcffaccfd1c67b3a589c727eb35b552195838/rust/MONEY.md?utm_source=chatgpt.com) establishes:

* `vimbai_common::Money` as the authoritative monetary type.

* Exact monetary arithmetic.

* Monetary values serialized as strings.

* No floating-point intermediate for authoritative monetary calculations.

* Six fractional places at the current documented journal and publication boundary.

* Rejection of journal amounts containing nonzero digits beyond the permitted scale.

This is particularly important for WebAssembly and JavaScript interoperability.

JavaScript's ordinary `Number` type must never become the authoritative representation of Vimbai monetary values.

The documented six-decimal boundary must not be confused with a universal six-decimal restriction on internal financial calculations.

### 8\. Repository governance

The inspected opening sections of `AGENTS.md` establish mandatory principles including financial correctness, offline-first operation, database neutrality, security, privacy, resource awareness, accessibility, reproducibility and technological independence.

They also explicitly require contributors to distinguish existing functionality from proposed functionality.

The following design is therefore a repository-grounded proposed architecture, not a claim that every described component already exists or has been approved under the complete repository governance process.

### 9\. Verified integration boundaries outside the web directory

I also retrieved the repository inventories for `rust/apps/`, `rust/crates/adapters/` and `apps/flutter/lib/core/` at the pinned commit.

The following existing paths are particularly relevant:

```text
rust/
├── apps/
│   └── api-server/
│       ├── Cargo.toml
│       ├── API-SERVER-DESIGN.md
│       ├── src/
│       └── tests/
└── crates/
    └── adapters/
        ├── database/
        ├── gateway/
        └── wire/

apps/flutter/lib/core/
├── api/
│   ├── amount.dart
│   ├── api_client.dart
│   ├── api_service_manager.dart
│   ├── json_values.dart
│   ├── machine_profile.dart
│   ├── machine_profile_service.dart
│   └── session_token.dart
├── local_db/
│   ├── database_helper.dart
│   ├── local_database.dart
│   └── user_local_data.dart
├── offline/
│   └── sync_service.dart
├── realtime/
│   └── realtime_service.dart
└── widgets/
    └── could_not_read.dart
```

These are existing repository paths, not proposed additions.

Their presence establishes that Vimbai already has application-level components concerned with API communication, monetary representations, local persistence, offline synchronisation and real-time communication.

The web platform must integrate with these components rather than create an independent implementation of each.

### 10\. Critical existing implementation findings

Further inspection of the actual Flutter and Rust integration files establishes several important requirements that must be addressed before Vimbai Web can become production-ready.

### 10.1 Existing HTTP client

The existing `apps/flutter/lib/core/api/api_client.dart` imports:

```dart
import 'dart:async';
import 'dart:io';
import 'package:http/http.dart' as http;
```

It already implements timeout handling, offline error classification and controlled retry behaviour.

However, its dependency on `dart:io` and native socket exceptions requires browser-compatible abstraction.

The existing `ApiClient` shall be expanded through conditional platform implementations rather than replaced with an independent web API client.

### 10.2 Existing exact monetary representation

The existing `apps/flutter/lib/core/api/amount.dart` contains an `ExactAmount` class that represents amounts using decimal digits and a separate sign.

It also contains a display-oriented `amountFromJson()` function that converts values into `double`, including returning zero for certain invalid inputs.

The web implementation must ensure:

* Exact amounts remain exact across JavaScript, Dart and Rust.

* Invalid authoritative monetary values are not silently converted into zero.

* Large integer values do not lose precision when compiled for browsers.

* Existing `ExactAmount` operations conform to the authoritative Rust monetary contract.

* Display-only floating-point values never become authoritative financial inputs.

### 10.3 Existing local database implementation

The inspected `local_database.dart` contains a `LocalDatabase` abstraction and an explicitly described mock implementation using in-memory maps.

This implementation is not suitable as authoritative durable browser storage.

It must not be presented as a production offline ledger.

### 10.4 Existing synchronisation implementation

The existing `sync_service.dart` contains:

* An application-wide `SyncService` instance.

* A periodic five-minute synchronisation timer.

* Connectivity-triggered synchronisation.

* Push-before-pull processing.

* An `_isSyncing` flag preventing overlapping cycles within that instance.

* Book-specific references for offline journal entry synchronisation.

The `_isSyncing` flag does not independently coordinate multiple browser tabs or separate workers.

The existing synchronisation implementation requires cross-context coordination, authoritative operation identity and recovery verification.

### 10.5 Existing Rust database adapter

The actual `rust/crates/adapters/database/Cargo.toml` declares:

```toml
[dependencies]
neo4j = "0.2"
vimbai_common = { path = "../../common" }
vimbai-ledger-core = { path = "../../kernel/ledger-core" }
serde = { workspace = true }
serde_json = { workspace = true }
rusqlite = { version = "0.42.0", features = ["bundled"] }
postgres = { version = "0.19", features = ["with-serde_json-1"] }
```

This is a significant WebAssembly compatibility consideration.

The existing native database dependency graph cannot simply be assumed to compile and operate inside a browser.

The database adapter architecture must provide target-specific implementations while preserving its existing authoritative interfaces.

### 10.6 Existing wire adapter

The actual wire adapter package is:

```toml
[package]
name = "vimbai_bridge"
```

Its declared purpose is to provide a common JSON interface to Vimbai's calculation libraries.

It is an existing integration boundary that should be investigated and reused.

Its presence does not establish that it currently exposes a complete browser-compatible financial runtime.

### 10.7 Existing API server

The existing `rust/apps/api-server/` package is named `vimbai_api`.

Its inspected dependency declaration includes accounting, ledger services, database storage, tenancy, identity, offline synchronisation, events, reporting and other financial components.

This establishes an existing foundation for remote browser execution.

Vimbai Web shall reuse this API architecture rather than introduce an independent financial web server.

### 11\. Consolidated repository findings

| ID       | Finding                                                       | Required action                           |
| -------- | ------------------------------------------------------------- | ----------------------------------------- |
| WEB-F001 | Existing Flutter web shell                                    | Preserve                                  |
| WEB-F002 | Existing application manifest                                 | Expand                                    |
| WEB-F003 | Existing maskable icons                                       | Preserve                                  |
| WEB-F004 | Existing configurable base path                               | Preserve                                  |
| WEB-F005 | Placeholder application branding                              | Correct                                   |
| WEB-F006 | Portrait orientation restriction                              | Reconcile                                 |
| WEB-F007 | Existing Flutter bootstrap                                    | Extend                                    |
| WEB-F008 | Existing shared application startup                           | Reuse                                     |
| WEB-F009 | Existing authentication lifecycle                             | Reconcile                                 |
| WEB-F010 | Native dart:io dependency                                     | Introduce platform compatibility          |
| WEB-F011 | Existing exact amount abstraction                             | Verify browser precision                  |
| WEB-F012 | Lossy display amount conversion                               | Restrict to presentation                  |
| WEB-F013 | Invalid values can become zero in display parser              | Prevent misleading financial presentation |
| WEB-F014 | Existing mock local database                                  | Do not use as durable authority           |
| WEB-F015 | Existing synchronisation service                              | Expand existing implementation            |
| WEB-F016 | Instance-local synchronisation guard                          | Reconcile multi-tab concurrency           |
| WEB-F017 | Fixed synchronisation interval                                | Make resource-aware and configurable      |
| WEB-F018 | Native database dependencies                                  | Establish target compatibility            |
| WEB-F019 | Existing wire adapter                                         | Reuse where applicable                    |
| WEB-F020 | Existing API server                                           | Reuse                                     |
| WEB-F021 | No authored browser workers in target directory               | Establish                                 |
| WEB-F022 | No authored WebAssembly integration in target directory       | Establish                                 |
| WEB-F023 | No authored browser storage integration in target directory   | Establish                                 |
| WEB-F024 | No web-specific testing directory                             | Establish                                 |
| WEB-F025 | No dedicated web deployment configuration in target directory | Establish                                 |
| WEB-F026 | No dedicated web design document in target directory          | Establish                                 |

### PART II — PURPOSE AND ARCHITECTURAL BOUNDARIES

### 12\. Fundamental purpose

Vimbai Web shall provide a secure, scalable, resilient, accessible and independently deployable browser environment for Vimbai.

It shall support:

* Desktop, mobile and tablet browsers.

* Installable Progressive Web Applications.

* Authorised offline financial operation.

* Local WebAssembly execution.

* Self-hosted deployments.

* Managed deployments.

* Federated organisational environments.

* Multiple browser tabs and windows.

* Financial document capture and streaming.

* Resource-constrained devices.

* Enterprise workstations.

* Restricted and disconnected networks.

* Long-term browser and technological evolution.

These are architectural objectives subject to implementation and verification.

### 13\. Three operating modes

### Local Web

Flutter Web application

Web Worker + Rust WebAssembly

Approved browser-local persistence

Supported financial operations execute locally without requiring a remote server.

### Self-hosted Web

Flutter Web application

Organisation-controlled Vimbai API

Organisation-controlled runtime and database

Users retain control of their infrastructure and financial information.

### Managed Web

Flutter Web application

Approved managed API infrastructure

Authoritative managed financial runtime

Optional managed infrastructure without making cloud services mandatory for every user.

A deployment may support multiple modes, but the authority responsible for a particular financial operation must always be explicit.

### 14\. Responsibility and non-duplication matrix

| Component         | Authoritative responsibility   | Web responsibility                  |
| ----------------- | ------------------------------ | ----------------------------------- |
| Flutter lib/      | Application presentation       | Browser hosting                     |
| Ledger Core       | Financial recording            | Invoke authoritative operations     |
| Ledger Services   | Ledger workflows               | Preserve operation references       |
| Accounting        | Accounting principles          | Display authoritative results       |
| Common Money      | Exact monetary arithmetic      | Preserve exact representations      |
| Common Currency   | Currency definitions           | Browser presentation integration    |
| Common Calendar   | Financial calendar semantics   | Browser time and locale evidence    |
| Runtime           | Execution coordination         | Browser execution capabilities      |
| Local Runtime     | Local financial execution      | WebAssembly hosting                 |
| Database adapters | Financial persistence          | Browser storage primitives          |
| Wire adapter      | Canonical interoperability     | Browser-compatible transport        |
| API server        | Remote financial operations    | Browser API access                  |
| Security          | Security policy                | Browser security controls           |
| Identity          | Identity authority             | WebAuthn and session evidence       |
| RBAC              | Role-based authorisation       | Consume authoritative decisions     |
| ABAC              | Attribute-based authorisation  | Supply approved browser evidence    |
| Cryptography      | Cryptographic policy           | WebCrypto provider integration      |
| Synchronisation   | Replication and reconciliation | Browser connectivity signals        |
| Events            | Authoritative events           | Browser event delivery              |
| Multimodal        | Recognition and interpretation | Browser media capture               |
| Documents         | Document processing            | Browser file access                 |
| Intelligence      | Financial intelligence         | Browser execution capabilities      |
| Notifications     | Notification policy            | Browser notification delivery       |
| Monetization      | Entitlement authority          | Applicable presentation integration |
| Contracts         | Interoperable interfaces       | Browser contract conformance        |
| Catalog           | Capability discovery           | Consume capability metadata         |
| Infrastructure    | Deployment infrastructure      | Web deployment requirements         |
| XTASK             | Repository verification        | Web verification integration        |

### 15\. Placement rules

Not every web-related component belongs inside `apps/flutter/web/`.

| Component                                  | Correct ownership                                              |
| ------------------------------------------ | -------------------------------------------------------------- |
| HTML application shell                     | apps/flutter/web/                                              |
| Web manifest                               | apps/flutter/web/                                              |
| JavaScript bootstrap                       | apps/flutter/web/                                              |
| Service Worker                             | apps/flutter/web/                                              |
| Browser Worker hosting                     | apps/flutter/web/                                              |
| Browser JavaScript interoperability        | apps/flutter/web/                                              |
| Flutter conditional platform imports       | apps/flutter/lib/                                              |
| Shared Dart application models             | apps/flutter/lib/                                              |
| Rust WebAssembly exports                   | Existing Rust interoperability boundary, expanded as necessary |
| Financial database implementation          | Existing database adapter architecture                         |
| Ledger processing                          | Existing Ledger Core                                           |
| Browser-specific deployment infrastructure | Existing infrastructure architecture                           |
| Generated WebAssembly binaries             | Generated build artifacts                                      |

The web directory shall not become a second financial codebase.

### PART III — COMPLETE EXPANDED DIRECTORY STRUCTURE

### 16\. Master web directory

```text
Vimbai/apps/flutter/web/
├── index.html
├── manifest.json
├── favicon.png
├── flutter_bootstrap.js
├── README.md
├── AGENTS.md
├── WEB-DESIGN.md
├── WEB-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── AUTHORITY-MATRIX.md
├── SECURITY.md
├── PRIVACY.md
├── COMPATIBILITY.md
├── BUILD.md
├── DEPLOYMENT.md
├── RELEASE.md
├── VERIFICATION.md
├── CHANGELOG.md
├── IMPLEMENTATION-STATUS.md
│
├── icons/
├── assets/
├── foundation/
├── bootstrap/
├── application/
├── lifecycle/
├── browser/
├── capabilities/
├── installation/
├── wasm/
├── bridge/
├── workers/
├── execution/
├── concurrency/
├── multi_tab/
├── communication/
├── storage/
├── security/
├── identity/
├── privacy/
├── permissions/
├── connectivity/
├── offline/
├── synchronisation/
├── federation/
├── notifications/
├── capture/
├── documents/
├── sharing/
├── printing/
├── links/
├── accessibility/
├── localisation/
├── display/
├── input/
├── devices/
├── peripherals/
├── power/
├── resources/
├── enterprise/
├── recovery/
├── updates/
├── diagnostics/
├── performance/
├── configuration/
├── compatibility/
├── deployment/
├── distribution/
├── build/
├── tests/
├── verification/
├── evidence/
├── benchmarks/
├── fixtures/
├── tooling/
└── docs/
```

Every proposed directory must have a justified responsibility. Related small modules may be consolidated to avoid unnecessary fragmentation.

The proposed structure shall not be implemented as hundreds of empty files merely to satisfy a directory inventory.

### PART IV — FOUNDATION

### 17\. Browser foundation

```text
foundation/
├── README.md
├── FOUNDATION-DESIGN.md
├── FOUNDATION-CONTRACT.md
├── platform_context.js
├── platform_result.js
├── platform_error.js
├── platform_configuration.js
├── ownership/
│   ├── resource_owner.js
│   ├── disposable_resource.js
│   ├── abort_controller_owner.js
│   ├── object_url_owner.js
│   └── event_listener_owner.js
├── validation/
│   ├── input_validation.js
│   ├── message_validation.js
│   ├── origin_validation.js
│   └── resource_validation.js
├── encoding/
│   ├── utf8_bridge.js
│   ├── binary_buffer.js
│   └── canonical_value_bridge.js
├── clock/
│   ├── system_clock.js
│   ├── monotonic_clock.js
│   └── clock_change_signal.js
├── identifiers/
│   ├── installation_reference.js
│   ├── browser_context_reference.js
│   └── invocation_reference.js
├── errors/
│   ├── browser_error.js
│   ├── dom_exception_mapping.js
│   └── error_mapping.js
└── contracts/
    ├── platform_contract_version.js
    └── capability_contract.js
```

### 17.1 Responsibilities

The foundation shall provide:

* Browser resource ownership.

* Structured error handling.

* Explicit cancellation.

* Event listener lifecycle management.

* Safe binary-buffer handling.

* Unicode compatibility.

* Origin validation.

* Browser capability context.

* Versioned platform contracts.

It shall not implement financial calculations, accounting principles or financial identifier authority.

### PART V — APPLICATION SHELL AND BOOTSTRAP

### 18\. Expanded application shell

The existing `index.html` shall remain the browser entry point.

Its expanded responsibilities shall include:

| Responsibility       | Required behaviour                            |
| -------------------- | --------------------------------------------- |
| Application metadata | Accurate production identity                  |
| Base path            | Configurable deployment                       |
| Language             | Accessible localisation                       |
| Responsive viewport  | Desktop, tablet and mobile compatibility      |
| Bootstrap            | Supported Flutter initialisation              |
| Loading state        | Accessible startup feedback                   |
| Failure state        | Recoverable startup diagnostics               |
| JavaScript disabled  | Clear capability explanation                  |
| Manifest             | Installable application metadata              |
| Security             | Compatibility with deployment security policy |

### 19\. Bootstrap architecture

```text
bootstrap/
├── README.md
├── BOOTSTRAP-DESIGN.md
├── bootstrap_coordinator.js
├── bootstrap_state.js
├── bootstrap_result.js
├── configuration/
│   ├── configuration_loader.js
│   ├── configuration_validation.js
│   └── deployment_configuration.js
├── environment/
│   ├── browser_environment.js
│   ├── secure_context_detection.js
│   ├── origin_context.js
│   └── installation_environment.js
├── flutter/
│   ├── flutter_loader_bridge.js
│   ├── flutter_initialisation.js
│   └── renderer_selection.js
├── engine/
│   ├── engine_capability_discovery.js
│   ├── local_engine_bootstrap.js
│   └── remote_engine_bootstrap.js
├── storage/
│   ├── storage_capability_discovery.js
│   └── storage_initialisation.js
├── presentation/
│   ├── startup_status.js
│   ├── startup_error.js
│   └── startup_accessibility.js
└── recovery/
    ├── interrupted_bootstrap.js
    └── startup_recovery.js
```

### 20\. Startup sequence

Browser opens Vimbai

Validate deployment and origin

Discover browser capabilities

Verify compatible application artifacts

Discover local storage availability

Determine approved execution mode

Initialise Flutter and applicable runtime

Restore authorised session

Resolve interrupted operations

Application ready

The application shall not require a remote configuration request during every authorised offline startup.

Configuration necessary for offline execution must be available through a verified local mechanism.

### PART VI — APPLICATION AND LIFECYCLE

### 21\. Browser application integration

```text
application/
├── application_context.js
├── application_mode.js
├── application_capabilities.js
├── routing/
│   ├── browser_history_bridge.js
│   ├── base_path_resolution.js
│   └── navigation_context.js
├── state/
│   ├── browser_application_state.js
│   └── presentation_restoration.js
├── integration/
│   ├── flutter_application_bridge.js
│   └── runtime_application_bridge.js
└── recovery/
    └── application_restoration.js
```

Flutter shall remain responsible for user workflows, navigation semantics and application state.

The browser host shall integrate those responsibilities with browser facilities.

### 22\. Lifecycle

```text
lifecycle/
├── lifecycle_coordinator.js
├── lifecycle_state.js
├── visibility/
│   ├── visibility_observer.js
│   └── foreground_state.js
├── page/
│   ├── page_show_handler.js
│   ├── page_hide_handler.js
│   ├── page_freeze_handler.js
│   └── page_resume_handler.js
├── navigation/
│   ├── navigation_observer.js
│   └── navigation_interruption.js
├── termination/
│   ├── termination_signal.js
│   └── termination_preparation.js
└── restoration/
    ├── page_restoration.js
    └── session_restoration.js
```

### 23\. Browser lifecycle guarantees

| Event                        | Required behaviour                        |
| ---------------------------- | ----------------------------------------- |
| Tab opened                   | Establish authorised context              |
| Tab hidden                   | Adapt discretionary workloads             |
| Tab frozen                   | Preserve recoverable operation references |
| Tab discarded                | Recover authoritative state on reopening  |
| Browser closed               | Do not depend on shutdown callbacks       |
| Page refreshed               | Restore compatible session                |
| Browser crashes              | Resolve interrupted operations            |
| Device restarts              | Restore durable state where available     |
| Browser restores cached page | Revalidate sensitive context              |

The `beforeunload` event shall not be treated as a reliable financial commit mechanism.

### PART VII — BROWSER CAPABILITY ARCHITECTURE

### 24\. Browser integration

```text
browser/
├── browser_context.js
├── browser_environment.js
├── browser_capabilities.js
├── navigation/
│   ├── navigation_bridge.js
│   └── history_bridge.js
├── windows/
│   ├── browser_window_context.js
│   └── window_activation.js
├── origin/
│   ├── origin_context.js
│   ├── origin_policy.js
│   └── secure_context.js
├── preferences/
│   ├── system_preferences.js
│   ├── colour_scheme.js
│   └── reduced_motion.js
└── compatibility/
    ├── browser_api_detection.js
    └── browser_api_fallback.js
```

### 25\. Capability discovery

```text
capabilities/
├── capability_registry.js
├── capability_discovery.js
├── capability_profile.js
├── capability_status.js
├── execution/
│   ├── wasm_capabilities.js
│   ├── worker_capabilities.js
│   └── shared_memory_capabilities.js
├── storage/
│   ├── opfs_capabilities.js
│   ├── indexeddb_capabilities.js
│   └── persistence_capabilities.js
├── security/
│   ├── webcrypto_capabilities.js
│   ├── webauthn_capabilities.js
│   └── isolation_capabilities.js
├── communication/
│   ├── websocket_capabilities.js
│   ├── broadcast_capabilities.js
│   └── webtransport_capabilities.js
├── devices/
│   ├── media_capabilities.js
│   ├── peripheral_capabilities.js
│   └── graphics_capabilities.js
└── reporting/
    ├── capability_report.js
    └── unsupported_capability.js
```

### 26\. Capability-driven execution

| Browser capability | Intended use                      | Approved degradation                 |
| ------------------ | --------------------------------- | ------------------------------------ |
| WebAssembly        | Local Rust execution              | Remote mode where authorised         |
| Dedicated Worker   | Background execution              | Restricted execution profile         |
| Shared Worker      | Shared browser context            | Dedicated Worker coordination        |
| Service Worker     | Offline application shell         | Connected web application            |
| OPFS               | Browser-local files               | Verified alternative adapter         |
| IndexedDB          | Structured browser storage        | Restrict local capabilities          |
| Web Locks          | Cross-tab coordination            | Verified alternative coordination    |
| SharedArrayBuffer  | Shared-memory concurrency         | Single-threaded execution            |
| WebCrypto          | Approved cryptographic operations | Approved compatible provider         |
| WebAuthn           | Authentication evidence           | Approved authentication alternative  |
| WebGPU             | Optional acceleration             | CPU execution                        |
| WebUSB             | Optional peripherals              | File or supported input alternatives |

Browser capabilities shall be discovered through actual feature detection, not solely through browser names or user-agent strings.

### PART VIII — PROGRESSIVE WEB APPLICATION

### 27\. Installation architecture

```text
installation/
├── installation_coordinator.js
├── installation_capabilities.js
├── installation_state.js
├── manifest/
│   ├── manifest_contract.md
│   ├── application_identity.md
│   └── installation_scope.md
├── prompts/
│   ├── installation_prompt.js
│   └── installation_guidance.js
├── standalone/
│   ├── standalone_detection.js
│   └── standalone_context.js
├── shortcuts/
│   ├── shortcut_activation.js
│   └── shortcut_validation.js
└── recovery/
    ├── installation_unavailable.js
    └── installation_recovery.js
```

### 28\. Proposed manifest evolution

| Property          | Required policy                        |
| ----------------- | -------------------------------------- |
| id                | Stable application identity            |
| name              | Vimbai                                 |
| short_name        | Vimbai                                 |
| start_url         | Deployment-relative application entry  |
| scope             | Explicit application scope             |
| display           | Standalone where supported             |
| orientation       | Responsive, unrestricted orientation   |
| description       | Accurate product description           |
| icons             | Existing and approved additional icons |
| shortcuts         | Optional non-sensitive shortcuts       |
| file_handlers     | Conditional supported integration      |
| share_target      | Conditional supported integration      |
| protocol_handlers | Conditional approved integration       |

Manifest identity changes must be controlled to avoid breaking existing installed application identities.

### 29\. Installation experience

Conceptual browser installation experience. The shared Flutter application remains responsible for the actual interface.

Installation shall remain optional. Users must be able to access supported connected capabilities without installing the PWA.

### PART IX — WEBASSEMBLY INTEGRATION

### 30\. WebAssembly architecture

```text
wasm/
├── README.md
├── WASM-DESIGN.md
├── WASM-CONTRACT.md
├── ENGINE-REFERENCE.md
├── loader/
│   ├── wasm_loader.js
│   ├── wasm_instantiation.js
│   ├── wasm_artifact_resolution.js
│   └── wasm_loading_failure.js
├── compatibility/
│   ├── wasm_feature_detection.js
│   ├── wasm_version_negotiation.js
│   └── wasm_contract_compatibility.js
├── bindings/
│   ├── README.md
│   ├── generated_bindings_policy.md
│   └── binding_ownership.md
├── memory/
│   ├── wasm_memory_bridge.js
│   ├── buffer_ownership.js
│   ├── memory_growth_observer.js
│   └── memory_constraint_bridge.js
├── invocation/
│   ├── engine_invocation.js
│   ├── engine_response.js
│   ├── invocation_reference.js
│   └── invocation_cancellation.js
├── execution/
│   ├── single_threaded_execution.js
│   ├── threaded_execution.js
│   └── execution_profile.js
├── artifacts/
│   ├── README.md
│   └── artifact_manifest.schema.json
├── security/
│   ├── wasm_integrity.js
│   ├── wasm_import_policy.js
│   └── wasm_export_validation.js
└── recovery/
    ├── wasm_trap_mapping.js
    ├── engine_reinitialisation.js
    └── engine_recovery.js
```

### 31\. Rust target architecture

The primary candidate for browser execution is:

```text
wasm32-unknown-unknown
```

The existing Rust workspace must be assessed for compatibility with this target.

| Dependency category              | Required treatment                         |
| -------------------------------- | ------------------------------------------ |
| Pure Rust financial calculations | Compile and verify                         |
| Ledger Core                      | Verify browser-compatible dependency graph |
| Native SQLite                    | Target-specific adapter reconciliation     |
| PostgreSQL client                | Remain server-side where required          |
| Neo4j client                     | Remain server-side where required          |
| Native filesystem operations     | Approved browser storage abstraction       |
| Native sockets                   | Browser transport abstraction              |
| Operating-system threads         | Browser-compatible execution profile       |
| Cryptographic randomness         | Approved browser entropy provider          |
| Native clocks                    | Browser-compatible time evidence           |
| Rust FFI                         | Browser-compatible exported interface      |

A WebAssembly target must not be considered supported merely because an isolated calculation crate compiles.

### 32\. Local financial engine integration

### Flutter Web

Shared user interface and workflows

Versioned browser interoperability boundary

### Dedicated Web Worker

### Rust WebAssembly

Runtime

Ledger Core

Accounting

Security

Wire adapter

Financial domains

### Approved database adapter

Browser storage through verified persistence primitives

The browser shall host the financial engine, not redefine it.

### 33\. WebAssembly interoperability requirements

| Concern               | Required guarantee                               |
| --------------------- | ------------------------------------------------ |
| Exported interfaces   | Versioned                                        |
| Imported capabilities | Explicitly approved                              |
| Monetary values       | Exact strings or canonical binary representation |
| Binary buffers        | Explicit ownership                               |
| Memory growth         | Resource-aware                                   |
| Rust panics           | Controlled failure boundary                      |
| WebAssembly traps     | Structured recovery                              |
| Callbacks             | Explicit lifetime                                |
| Cancellation          | Authoritative semantics                          |
| Errors                | Structured and compatible                        |
| Artifact integrity    | Verifiable                                       |
| Financial results     | Cross-platform conformance                       |

WebAssembly isolation does not independently protect financial information from malicious JavaScript running within the same trusted application origin.

### PART X — BROWSER INTEROPERABILITY

### 34\. Bridge architecture

```text
bridge/
├── bridge_coordinator.js
├── bridge_registration.js
├── bridge_capabilities.js
├── dart/
│   ├── dart_interop_contract.md
│   ├── dart_callback_bridge.js
│   └── dart_message_bridge.js
├── javascript/
│   ├── javascript_interop.js
│   └── javascript_value_validation.js
├── requests/
│   ├── request_decoder.js
│   ├── request_validation.js
│   └── request_dispatch.js
├── responses/
│   ├── response_encoder.js
│   ├── response_delivery.js
│   └── error_mapping.js
├── events/
│   ├── browser_event_bridge.js
│   └── event_subscription.js
├── streaming/
│   ├── stream_bridge.js
│   ├── transferable_buffer.js
│   └── stream_cancellation.js
└── compatibility/
    ├── bridge_version.js
    └── bridge_negotiation.js
```

The existing wire adapter shall remain the authoritative source of applicable financial serialization semantics.

Browser-specific JavaScript code shall not define a competing financial protocol.

### PART XI — WORKERS AND BACKGROUND EXECUTION

### 35\. Worker architecture

```text
workers/
├── README.md
├── WORKERS-DESIGN.md
├── WORKERS-CONTRACT.md
├── coordinator/
│   ├── worker_coordinator.js
│   ├── worker_registry.js
│   └── worker_lifecycle.js
├── service/
│   ├── service_worker.js
│   ├── registration.js
│   ├── lifecycle.js
│   ├── installation/
│   │   ├── application_installation.js
│   │   └── artifact_verification.js
│   ├── caching/
│   │   ├── application_shell_cache.js
│   │   ├── static_asset_cache.js
│   │   ├── cache_versioning.js
│   │   └── cache_cleanup.js
│   ├── requests/
│   │   ├── request_routing.js
│   │   ├── navigation_fallback.js
│   │   └── sensitive_request_policy.js
│   ├── background/
│   │   ├── background_sync_signal.js
│   │   └── background_activity.js
│   └── recovery/
│       ├── worker_update_recovery.js
│       └── cache_recovery.js
├── dedicated/
│   ├── engine_worker.js
│   ├── engine_worker_host.js
│   ├── worker_invocation.js
│   └── worker_failure.js
├── shared/
│   ├── shared_worker.js
│   ├── shared_worker_host.js
│   └── shared_context_registry.js
├── processing/
│   ├── document_worker_bridge.js
│   ├── capture_worker_bridge.js
│   └── optional_compute_worker.js
├── messaging/
│   ├── worker_message_contract.js
│   ├── message_validation.js
│   ├── message_dispatch.js
│   └── message_cancellation.js
└── recovery/
    ├── worker_restart.js
    ├── worker_failure_isolation.js
    └── interrupted_worker_operation.js
```

### 36\. Worker responsibility matrix

| Worker           | Responsibility                                                        |
| ---------------- | --------------------------------------------------------------------- |
| Service Worker   | Application shell, offline resources and supported background signals |
| Dedicated Worker | Local engine hosting                                                  |
| Shared Worker    | Optional shared execution context                                     |
| Document Worker  | Native document streaming support                                     |
| Capture Worker   | Browser capture processing support                                    |
| Compute Worker   | Optional approved accelerated execution                               |

Service Workers are not guaranteed to remain running.

The authoritative financial engine must not depend on permanent Service Worker execution.

### 37\. Service Worker ownership

There shall be one coordinated Service Worker lifecycle for the application scope.

If the selected Flutter toolchain generates a Service Worker, the implementation must reconcile it with the proposed custom Service Worker architecture.

Two competing cache and update systems must not independently manage the same application scope.

### PART XII — CONCURRENCY AND EXECUTION

### 38\. Execution architecture

```text
execution/
├── execution_coordinator.js
├── execution_context.js
├── execution_profile.js
├── dispatch/
│   ├── main_thread_dispatcher.js
│   ├── worker_dispatcher.js
│   └── callback_dispatcher.js
├── asynchronous/
│   ├── asynchronous_invocation.js
│   ├── promise_lifecycle.js
│   └── asynchronous_error.js
├── cancellation/
│   ├── cancellation_bridge.js
│   └── cancellation_result.js
├── streaming/
│   ├── stream_execution.js
│   ├── backpressure_bridge.js
│   └── stream_resource_policy.js
└── isolation/
    ├── execution_context_isolation.js
    └── execution_failure_isolation.js
```

### 39\. Concurrency architecture

```text
concurrency/
├── concurrency_capabilities.js
├── concurrency_context.js
├── locks/
│   ├── web_locks_bridge.js
│   ├── lock_scope.js
│   └── lock_lifecycle.js
├── shared_memory/
│   ├── shared_array_buffer_bridge.js
│   ├── atomics_bridge.js
│   └── shared_memory_capabilities.js
├── coordination/
│   ├── worker_coordination.js
│   ├── execution_ownership.js
│   └── coordination_failure.js
├── constraints/
│   ├── concurrency_resource_profile.js
│   └── concurrency_constraint_bridge.js
└── recovery/
    ├── interrupted_lock.js
    └── concurrency_recovery.js
```

### 40\. Execution profiles

| Profile               | Required capability                      |
| --------------------- | ---------------------------------------- |
| Basic connected       | Browser and remote API                   |
| Local single-threaded | WebAssembly and compatible persistence   |
| Local worker-based    | Dedicated Worker                         |
| Shared execution      | Compatible Shared Worker or coordination |
| Parallel execution    | Verified shared-memory support           |
| Accelerated execution | Approved WebGPU or compatible provider   |

Parallel WebAssembly execution shall require the appropriate browser capabilities and cross-origin isolation where necessary.

The application shall retain a compatible single-threaded execution profile.

### PART XIII — MULTIPLE BROWSER TABS

### 41\. Multi-tab architecture

```text
multi_tab/
├── tab_coordinator.js
├── tab_context.js
├── tab_registry.js
├── discovery/
│   ├── tab_discovery.js
│   └── tab_presence.js
├── communication/
│   ├── broadcast_channel_bridge.js
│   ├── tab_message_contract.js
│   └── tab_message_validation.js
├── ownership/
│   ├── engine_context_ownership.js
│   ├── writer_coordination.js
│   └── ownership_transfer.js
├── sessions/
│   ├── session_refresh_coordination.js
│   ├── session_invalidation.js
│   └── logout_propagation.js
├── synchronisation/
│   ├── sync_activity_coordination.js
│   └── sync_status_broadcast.js
├── isolation/
│   ├── book_context_isolation.js
│   └── organisation_context_isolation.js
└── recovery/
    ├── abandoned_tab_recovery.js
    ├── stale_context_detection.js
    └── ownership_recovery.js
```

### 42\. Multiple-tab financial architecture

Personal Book

Company Book

Reports

### Browser context coordination

Session lifecycle, operation identity and execution ownership

### Authoritative runtime and persistence

Browser locks and tab coordination shall not replace authoritative database isolation.

The design must prevent stale writers from continuing after ownership changes. Where leases are used, fencing or an equivalent authoritative mechanism must be verified.

### PART XIV — COMMUNICATION

### 43\. Browser communication

```text
communication/
├── communication_capabilities.js
├── communication_context.js
├── http/
│   ├── browser_transport_bridge.js
│   ├── request_cancellation.js
│   └── transport_error_mapping.js
├── websocket/
│   ├── websocket_bridge.js
│   ├── connection_lifecycle.js
│   └── connection_recovery.js
├── events/
│   ├── server_event_bridge.js
│   └── event_stream_lifecycle.js
├── streaming/
│   ├── readable_stream_bridge.js
│   ├── writable_stream_bridge.js
│   └── stream_backpressure.js
├── optional/
│   ├── webtransport_capabilities.js
│   └── webrtc_capabilities.js
└── security/
    ├── communication_origin_policy.js
    └── message_validation.js
```

The existing `ApiClient` and `realtime_service.dart` shall remain the shared application integration points.

WebRTC and WebTransport are optional future transport capabilities, not mandatory dependencies.

### PART XV — BROWSER STORAGE

### 44\. Storage architecture

```text
storage/
├── README.md
├── STORAGE-DESIGN.md
├── STORAGE-CONTRACT.md
├── storage_coordinator.js
├── storage_capabilities.js
├── storage_context.js
├── opfs/
│   ├── opfs_provider.js
│   ├── opfs_directory_access.js
│   ├── opfs_file_access.js
│   ├── opfs_sync_access_handle.js
│   ├── opfs_file_lifecycle.js
│   └── opfs_error_mapping.js
├── indexeddb/
│   ├── indexeddb_provider.js
│   ├── indexeddb_connection.js
│   ├── indexeddb_transaction_bridge.js
│   ├── indexeddb_version_change.js
│   └── indexeddb_error_mapping.js
├── cache/
│   ├── cache_storage_bridge.js
│   ├── reconstructable_cache_policy.js
│   └── cache_cleanup.js
├── preferences/
│   ├── browser_preferences_bridge.js
│   └── preference_storage_policy.js
├── persistence/
│   ├── persistence_request.js
│   ├── persistence_status.js
│   └── persistence_evidence.js
├── capacity/
│   ├── storage_estimate.js
│   ├── quota_monitor.js
│   ├── storage_pressure.js
│   └── storage_constraint_bridge.js
├── isolation/
│   ├── storage_namespace.js
│   ├── installation_storage_context.js
│   └── book_storage_reference.js
├── protection/
│   ├── protected_storage_bridge.js
│   ├── storage_access_policy.js
│   └── temporary_storage_policy.js
├── backup/
│   ├── backup_export_bridge.js
│   ├── backup_import_bridge.js
│   └── backup_availability.js
├── migration/
│   ├── storage_migration_bridge.js
│   └── migration_compatibility.js
└── recovery/
    ├── quota_exhaustion.js
    ├── storage_eviction.js
    ├── storage_unavailable.js
    ├── interrupted_storage_operation.js
    └── storage_recovery_bridge.js
```

### 45\. Storage responsibility

| Storage technology  | Approved responsibility                    |
| ------------------- | ------------------------------------------ |
| OPFS                | Browser-local filesystem primitives        |
| IndexedDB           | Approved structured storage                |
| Cache Storage       | Reconstructable application assets         |
| Local Storage       | Non-sensitive preferences where justified  |
| Session Storage     | Limited non-sensitive session presentation |
| Memory              | Temporary execution state                  |
| Cookies             | Approved session mechanism                 |
| User-selected files | Authorised import, export and backup       |

Local Storage must not become an authoritative financial database or unrestricted credential store.

### 46\. SQLite WebAssembly integration

SQLite WebAssembly with OPFS is a candidate for browser-local financial persistence.

However, its implementation must remain governed by the existing database adapter architecture.

```text
Existing authoritative database adapter
    │
    ├── Native SQLite implementation
    ├── PostgreSQL implementation
    ├── Existing supported providers
    └── Proposed browser-compatible implementation
            │
            ├── SQLite WebAssembly
            ├── Approved OPFS integration
            └── Verified browser persistence semantics
```

The web directory shall supply browser capabilities and artifact hosting.

Database schemas, migrations, journal persistence, financial transaction boundaries and recovery semantics shall remain outside the browser host.

### 47\. Browser durability limitations

Browser storage is not equivalent to an independently controlled native filesystem.

| Risk                     | Required mitigation                        |
| ------------------------ | ------------------------------------------ |
| Storage eviction         | Persistence requests and backup policy     |
| User clears browser data | Verified restoration                       |
| Private browsing         | Detect or restrict durable local execution |
| Storage quota exhaustion | Explicit failure handling                  |
| Browser profile deletion | Independent backup                         |
| Origin changes           | Controlled migration                       |
| Browser corruption       | Recovery verification                      |
| Device loss              | Approved recovery mechanism                |
| Multiple tabs            | Authoritative concurrency control          |

Persistent storage permission reduces certain eviction risks but does not prevent users from deleting their data.

Vimbai shall disclose the actual durability guarantees of each supported browser profile.

### 48\. Storage authority states

The authoritative runtime shall determine which financial operations are permitted under the available persistence guarantees.

### PART XVI — SECURITY AND ZERO TRUST

### 49\. Browser security architecture

```text
security/
├── README.md
├── WEB-SECURITY-DESIGN.md
├── WEB-SECURITY-CONTRACT.md
├── security_coordinator.js
├── security_capabilities.js
├── secure_context/
│   ├── secure_context_validation.js
│   └── secure_context_policy.js
├── origin/
│   ├── origin_validation.js
│   ├── origin_isolation.js
│   └── trusted_origin_configuration.js
├── content_security/
│   ├── csp_contract.md
│   ├── script_source_policy.md
│   ├── trusted_types_policy.md
│   └── resource_source_policy.md
├── cross_origin/
│   ├── cors_contract.md
│   ├── coop_contract.md
│   ├── coep_contract.md
│   └── corp_contract.md
├── cryptography/
│   ├── webcrypto_bridge.js
│   ├── random_provider.js
│   ├── key_reference.js
│   ├── cryptographic_capabilities.js
│   └── cryptographic_error_mapping.js
├── credentials/
│   ├── credential_provider.js
│   ├── credential_reference.js
│   ├── credential_lifecycle.js
│   └── credential_invalidation.js
├── authentication/
│   ├── webauthn_bridge.js
│   ├── passkey_capabilities.js
│   ├── authentication_request.js
│   └── authentication_evidence.js
├── sessions/
│   ├── browser_session_context.js
│   ├── session_transport_policy.md
│   ├── session_refresh_bridge.js
│   └── session_invalidation.js
├── request_security/
│   ├── csrf_contract.md
│   ├── request_origin_validation.js
│   └── sensitive_request_policy.js
├── integrity/
│   ├── artifact_integrity.js
│   ├── release_manifest_validation.js
│   └── resource_integrity.js
├── isolation/
│   ├── worker_isolation.js
│   ├── frame_isolation.js
│   └── untrusted_content_isolation.js
├── threats/
│   ├── threat_model.md
│   ├── xss.md
│   ├── csrf.md
│   ├── malicious_dependencies.md
│   ├── compromised_origin.md
│   ├── malicious_extensions.md
│   └── service_worker_compromise.md
└── verification/
    ├── security_self_check.js
    └── security_diagnostics.js
```

### 50\. Browser security controls

| Control                  | Required treatment                         |
| ------------------------ | ------------------------------------------ |
| HTTPS                    | Mandatory production secure transport      |
| Content Security Policy  | Restrictive, compatible policy             |
| Trusted Types            | Enable where supported and compatible      |
| CORS                     | Explicit approved origins                  |
| COOP                     | Applicable browsing-context isolation      |
| COEP                     | Applicable cross-origin resource isolation |
| CORP                     | Resource-sharing restrictions              |
| HSTS                     | Applicable HTTPS deployment protection     |
| Permissions Policy       | Restrict unnecessary browser capabilities  |
| Frame protection         | Prevent unauthorised embedding             |
| Referrer Policy          | Minimise information disclosure            |
| CSRF protection          | Required for applicable credential models  |
| Dependency integrity     | Mandatory                                  |
| Secure session lifecycle | Mandatory                                  |

The final effective policy must be verified against Flutter's actual renderer, WebAssembly requirements, workers and authentication flows.

A restrictive policy that prevents Vimbai from starting is not a completed security implementation.

### 51\. Cross-origin isolation

Threaded WebAssembly may require cross-origin isolation.

Potential deployment headers include:

```http
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Embedder-Policy: require-corp
```

These are candidate configurations, not unconditional settings for every deployment.

They may affect:

* External authentication windows.

* Cross-origin resources.

* Embedded documents.

* External integrations.

* Browser opener relationships.

* Third-party assets.

The deployment shall select a verified security profile rather than weaken isolation globally.

### 52\. Browser cryptography

WebCrypto shall provide approved browser cryptographic primitives.

It shall not establish a separate Vimbai cryptographic policy or Book key hierarchy.

Browser-managed non-extractable keys can provide useful protections, but they must not automatically be represented as hardware-backed keys.

Malicious same-origin JavaScript may still be capable of invoking permitted operations using such keys.

### 53\. WebAuthn and passkeys

User requests protected operation

Authoritative policy determines authentication requirement

Browser invokes approved WebAuthn challenge

Authenticator produces evidence

Authoritative verifier validates evidence

Security authority determines operation permission

Passkeys shall provide authentication evidence, not independent financial authorisation.

Self-hosted deployments must account for WebAuthn relying-party identifiers and origin binding.

Changing a deployment's domain may require controlled credential re-enrolment.

### PART XVII — IDENTITY AND SESSION MANAGEMENT

### 54\. Identity architecture

```text
identity/
├── identity_bridge.js
├── installation_identity.js
├── browser_identity_context.js
├── authentication/
│   ├── authentication_session_bridge.js
│   ├── authentication_evidence_bridge.js
│   └── authentication_capabilities.js
├── sessions/
│   ├── session_context.js
│   ├── session_refresh_coordination.js
│   ├── session_expiration.js
│   └── session_termination.js
├── offline/
│   ├── offline_identity_evidence.js
│   ├── offline_session_bridge.js
│   └── offline_session_constraints.js
├── enterprise/
│   ├── enterprise_identity_bridge.js
│   └── external_identity_context.js
└── recovery/
    ├── credential_reenrolment.js
    └── identity_recovery_bridge.js
```

### 55\. Session security

The existing `AuthService` shall be expanded to support approved browser session semantics.

The architecture shall assess:

* Secure, HttpOnly cookies where appropriate.

* SameSite policies.

* In-memory access-token handling.

* Refresh-token protection.

* Concurrent refresh coordination.

* Session expiration.

* Cross-tab logout.

* Offline authentication evidence.

* Revocation reconciliation.

Long-lived sensitive tokens must not be placed in browser Local Storage merely for implementation convenience.

Offline authorisation shall remain subject to the authoritative security policy and its limitations regarding unavailable revocation information.

### PART XVIII — PRIVACY AND PERMISSIONS

### 56\. Privacy architecture

```text
privacy/
├── README.md
├── WEB-PRIVACY-CONTRACT.md
├── privacy_coordinator.js
├── data_disclosure_policy.js
├── browser/
│   ├── browser_data_inventory.md
│   ├── browser_tracking_policy.md
│   └── browser_fingerprinting_policy.md
├── presentation/
│   ├── sensitive_page_policy.js
│   ├── page_visibility_privacy.js
│   └── clipboard_privacy.js
├── consent/
│   ├── consent_reference.js
│   └── permission_disclosure.js
├── storage/
│   ├── local_data_privacy.md
│   ├── cache_privacy.md
│   └── temporary_data_cleanup.js
├── diagnostics/
│   ├── diagnostic_redaction.js
│   └── diagnostic_consent.js
└── deletion/
    ├── local_data_deletion_bridge.js
    └── deletion_confirmation.js
```

### 57\. Permissions

```text
permissions/
├── permission_coordinator.js
├── permission_registry.js
├── permission_request.js
├── permission_result.js
├── capabilities/
│   ├── camera_permission.js
│   ├── microphone_permission.js
│   ├── notification_permission.js
│   ├── storage_permission.js
│   ├── clipboard_permission.js
│   └── peripheral_permission.js
└── recovery/
    ├── permission_denied.js
    └── permission_revoked.js
```

Browser permissions shall be requested only when required by an applicable user workflow.

The browser host shall not collect device fingerprints, hardware identifiers or unnecessary behavioural telemetry.

The web application cannot guarantee prevention of screenshots, browser extensions accessing page content or privileged operating-system inspection.

### PART XIX — CONNECTIVITY AND SELF-HOSTING

### 58\. Connectivity

```text
connectivity/
├── connectivity_bridge.js
├── connectivity_state.js
├── connectivity_capabilities.js
├── discovery/
│   ├── online_state_observer.js
│   ├── endpoint_availability.js
│   └── network_change_signal.js
├── constraints/
│   ├── network_information_bridge.js
│   ├── data_saver_signal.js
│   └── network_constraint_bridge.js
├── endpoints/
│   ├── endpoint_configuration.js
│   ├── endpoint_validation.js
│   └── endpoint_identity.js
└── recovery/
    ├── connectivity_loss.js
    └── connectivity_restoration.js
```

The existing `connectivity_plus` integration shall be reused where sufficient.

`navigator.onLine` does not establish that a particular Vimbai server is reachable or authenticated.

### 59\. Self-hosting architecture

Browser client

Mobile browser

### Organisation-controlled HTTPS endpoint

Approved reverse proxy and static application hosting

### Existing Vimbai API server

### Organisation-controlled financial infrastructure

Production self-hosting should favour a same-origin deployment where practical, reducing unnecessary cross-origin session and transport complexity.

### 60\. Self-hosted environments

| Environment                   | Required behaviour                              |
| ----------------------------- | ----------------------------------------------- |
| Public HTTPS domain           | Supported deployment                            |
| Private HTTPS domain          | Supported with trusted certificates             |
| Local network                 | Secure-context requirements                     |
| Private certificate authority | Browser or operating-system trust configuration |
| Enterprise proxy              | Compatible browser transport                    |
| Air-gapped environment        | Locally distributed application assets          |
| Domain subdirectory           | Preserve Flutter base-path support              |
| Multiple installations        | Explicit origin and identity isolation          |

Unlike native applications, ordinary browser JavaScript cannot arbitrarily bypass browser TLS certificate validation.

Vimbai shall not attempt to weaken browser certificate protections.

### PART XX — OFFLINE EXECUTION

### 61\. Offline architecture

```text
offline/
├── README.md
├── OFFLINE-DESIGN.md
├── OFFLINE-CONTRACT.md
├── offline_coordinator.js
├── offline_environment.js
├── offline_capabilities.js
├── application/
│   ├── offline_shell_availability.js
│   ├── offline_asset_availability.js
│   └── offline_startup.js
├── execution/
│   ├── local_execution_bridge.js
│   ├── offline_operation_status.js
│   └── execution_availability.js
├── authority/
│   ├── offline_authority_context.js
│   └── authority_availability.js
├── deferred/
│   ├── deferred_operation_reference.js
│   └── deferred_execution_signal.js
├── presentation/
│   ├── offline_status_bridge.js
│   └── unavailable_capability.js
└── recovery/
    ├── offline_recovery.js
    └── interrupted_offline_operation.js
```

### 62\. Offline capability levels

| Level | Capability                                                       |
| ----- | ---------------------------------------------------------------- |
| W0    | Connected browser application                                    |
| W1    | Offline application shell                                        |
| W2    | Authorised offline cached information                            |
| W3    | Durable local drafts and capture                                 |
| W4    | Verified authoritative local financial execution                 |
| W5    | Local execution with verified synchronisation and reconciliation |

These proposed web capability levels are separate from the repository's formal D0–D7 design readiness classification.

A cached application shell does not establish offline financial execution.

### 63\. Financial operation states

The application must distinguish:

* Draft saved.

* Request submitted.

* Locally committed.

* Pending synchronisation.

* Remotely accepted.

* Remotely committed.

* Reconciliation required.

* Rejected.

* Indeterminate.

The exact state vocabulary shall be reconciled with the existing authoritative contracts.

A locally saved draft must never be displayed as a remotely committed transaction.

### PART XXI — SYNCHRONISATION AND FEDERATION

### 64\. Synchronisation integration

```text
synchronisation/
├── synchronisation_bridge.js
├── synchronisation_status.js
├── triggers/
│   ├── connectivity_trigger.js
│   ├── startup_trigger.js
│   ├── visibility_trigger.js
│   ├── background_trigger.js
│   └── user_initiated_trigger.js
├── coordination/
│   ├── tab_sync_coordination.js
│   └── worker_sync_coordination.js
├── constraints/
│   ├── network_constraints.js
│   ├── storage_constraints.js
│   └── resource_constraints.js
├── status/
│   ├── pending_operation_status.js
│   └── synchronisation_progress.js
└── recovery/
    ├── interrupted_synchronisation.js
    └── synchronisation_resumption.js
```

The existing Flutter `SyncService` and Rust offline synchronisation architecture shall be reconciled before implementation.

The browser host shall not implement another independent outbox, replication protocol or conflict-resolution engine.

### 65\. Federation

```text
federation/
├── federation_capabilities.js
├── federation_context.js
├── endpoints/
│   ├── federation_endpoint_bridge.js
│   └── endpoint_availability.js
├── trust/
│   ├── federation_trust_evidence.js
│   └── federation_origin_context.js
├── communication/
│   ├── federation_transport_bridge.js
│   └── federation_connection_status.js
└── recovery/
    └── federation_connection_recovery.js
```

Federation trust, financial reconciliation and distributed authority shall remain owned by their existing authoritative components.

### PART XXII — NOTIFICATIONS

### 66\. Browser notifications

```text
notifications/
├── notification_coordinator.js
├── notification_capabilities.js
├── providers/
│   ├── browser_notification_provider.js
│   ├── service_worker_notification_provider.js
│   └── optional_push_provider.js
├── delivery/
│   ├── notification_delivery.js
│   ├── notification_update.js
│   └── notification_cancellation.js
├── actions/
│   ├── notification_action_handler.js
│   └── notification_action_validation.js
├── privacy/
│   ├── notification_redaction.js
│   └── notification_visibility_policy.js
└── recovery/
    └── notification_unavailable.js
```

Web Push shall remain optional.

Browser notification delivery must not become the authoritative record of a financial event.

### PART XXIII — MULTIMODAL CAPTURE AND STREAMING

### 67\. Capture architecture

```text
capture/
├── capture_coordinator.js
├── capture_capabilities.js
├── capture_result.js
├── camera/
│   ├── camera_provider.js
│   ├── camera_discovery.js
│   ├── camera_session.js
│   └── camera_interruption.js
├── audio/
│   ├── audio_capture_bridge.js
│   ├── media_recorder_bridge.js
│   ├── audio_device_observer.js
│   └── audio_interruption.js
├── video/
│   ├── video_capture_bridge.js
│   └── video_stream_bridge.js
├── screen/
│   ├── screen_capture_capabilities.js
│   └── consented_screen_capture.js
├── images/
│   ├── image_input_bridge.js
│   └── image_capture_bridge.js
├── scanners/
│   ├── scanner_capabilities.js
│   └── scanned_document_input.js
├── streams/
│   ├── media_stream_bridge.js
│   ├── capture_stream_reference.js
│   └── capture_stream_cancellation.js
├── providers/
│   ├── media_devices_bridge.js
│   ├── webcodecs_capabilities.js
│   └── existing_flutter_plugin_integration.md
└── temporary/
    ├── capture_temporary_storage.js
    └── capture_cleanup.js
```

### 68\. Browser capture technologies

| Technology               | Potential responsibility                              |
| ------------------------ | ----------------------------------------------------- |
| MediaDevices             | Camera and microphone access                          |
| MediaRecorder            | Audio and video recording                             |
| Existing Flutter plugins | Reusable capture integration                          |
| File API                 | Document and image selection                          |
| WebCodecs                | Optional media processing                             |
| WebUSB                   | Conditional scanner and peripheral integration        |
| WebGPU                   | Optional approved processing acceleration             |
| WebAssembly              | Existing multimodal engine execution where compatible |

The authoritative multimodal architecture shall remain responsible for OCR, recognition, interpretation and extraction.

Camera

Audio

Documents

### Browser capture and streaming

### Authoritative multimodal processing

OCR, extraction, classification and interpretation

### User review and financial processing

### PART XXIV — DOCUMENTS, SHARING AND PRINTING

### 69\. Documents

```text
documents/
├── document_coordinator.js
├── document_capabilities.js
├── document_metadata.js
├── selection/
│   ├── file_input_bridge.js
│   ├── file_picker_bridge.js
│   └── directory_picker_bridge.js
├── access/
│   ├── file_access_reference.js
│   ├── file_access_validation.js
│   └── file_permission.js
├── streaming/
│   ├── file_read_stream.js
│   ├── file_write_stream.js
│   └── document_stream_cancellation.js
├── drag_drop/
│   ├── document_drop_handler.js
│   └── dropped_content_validation.js
├── download/
│   ├── download_bridge.js
│   ├── download_lifecycle.js
│   └── object_url_cleanup.js
├── preview/
│   ├── document_preview_bridge.js
│   └── untrusted_preview_isolation.js
└── recovery/
    ├── document_unavailable.js
    └── interrupted_document_access.js
```

Large documents shall support bounded streaming rather than requiring whole-file memory loading.

The File System Access API may be used where supported, with standard file inputs and downloads as compatible alternatives.

### 70\. Sharing

```text
sharing/
├── sharing_coordinator.js
├── sharing_capabilities.js
├── outgoing/
│   ├── web_share_bridge.js
│   └── export_document_bridge.js
├── incoming/
│   ├── share_target_handler.js
│   └── incoming_content_validation.js
└── cleanup/
    └── shared_content_cleanup.js
```

### 71\. Printing

```text
printing/
├── print_coordinator.js
├── print_capabilities.js
├── print_request.js
├── presentation/
│   ├── print_preview_bridge.js
│   ├── print_document_context.js
│   └── print_styles.css
├── execution/
│   ├── browser_print_bridge.js
│   └── print_dialog_lifecycle.js
└── recovery/
    └── print_failure.js
```

Financial reports, invoices and statements shall be generated by authoritative financial components.

The browser host shall not calculate their financial contents.

A browser print dialog closing shall not automatically be represented as successful physical printing.

### PART XXV — LINKS AND EXTERNAL ACTIVATION

### 72\. Links

```text
links/
├── link_coordinator.js
├── link_validation.js
├── routing/
│   ├── deep_link_bridge.js
│   ├── navigation_route_bridge.js
│   └── authentication_route_bridge.js
├── activation/
│   ├── shortcut_activation.js
│   ├── file_handler_activation.js
│   └── protocol_handler_activation.js
└── security/
    ├── untrusted_link_handling.js
    ├── redirect_validation.js
    └── link_scope_validation.js
```

External links, URL parameters, fragments, file handlers and sharing requests shall be treated as untrusted input.

Credentials and sensitive financial information shall not be embedded in URLs.

### PART XXVI — ACCESSIBILITY, LOCALISATION AND DISPLAY

### 73\. Accessibility

```text
accessibility/
├── accessibility_capabilities.js
├── accessibility_settings.js
├── semantics_bridge.js
├── focus/
│   ├── focus_management.js
│   └── focus_restoration.js
├── keyboard/
│   ├── keyboard_accessibility.js
│   └── keyboard_navigation.js
├── presentation/
│   ├── high_contrast_bridge.js
│   ├── reduced_motion_bridge.js
│   ├── text_scaling_bridge.js
│   └── zoom_capabilities.js
└── verification/
    └── accessibility_diagnostics.js
```

The target shall include WCAG 2.2 AA conformance for applicable workflows, subject to actual accessibility verification.

Flutter shall remain responsible for application accessibility semantics.

### 74\. Localisation

```text
localisation/
├── locale_bridge.js
├── locale_change_observer.js
├── time_zone_bridge.js
├── regional_preferences.js
├── language_preferences.js
├── layout_direction_bridge.js
└── native_metadata_localisation.js
```

Browser locale, time zone and regional settings shall influence presentation without silently changing authoritative financial semantics.

### 75\. Display

```text
display/
├── display_capabilities.js
├── display_context.js
├── viewport/
│   ├── viewport_observer.js
│   ├── visual_viewport_bridge.js
│   └── responsive_context.js
├── graphics/
│   ├── renderer_capabilities.js
│   ├── webgl_capabilities.js
│   └── webgpu_capabilities.js
├── presentation/
│   ├── colour_scheme_bridge.js
│   ├── full_screen_bridge.js
│   └── display_mode_bridge.js
└── recovery/
    ├── graphics_context_loss.js
    └── display_restoration.js
```

### 76\. Responsive presentation

One responsive Flutter application, not three separate financial interfaces.

### PART XXVII — INPUT, DEVICES AND PERIPHERALS

### 77\. Input

```text
input/
├── input_capabilities.js
├── keyboard/
│   ├── keyboard_bridge.js
│   └── keyboard_shortcuts.js
├── pointer/
│   ├── pointer_capabilities.js
│   └── pointer_bridge.js
├── touch/
│   ├── touch_capabilities.js
│   └── gesture_bridge.js
├── pen/
│   ├── pen_capabilities.js
│   └── pen_input_bridge.js
├── clipboard/
│   ├── clipboard_bridge.js
│   └── sensitive_clipboard_policy.js
└── text/
    └── text_input_capabilities.js
```

### 78\. Device capabilities

```text
devices/
├── device_capabilities.js
├── device_profile.js
├── processing/
│   ├── processor_capabilities.js
│   └── hardware_concurrency_bridge.js
├── memory/
│   └── memory_capabilities.js
├── graphics/
│   └── graphics_capabilities.js
└── environment/
    ├── device_environment.js
    └── browser_environment.js
```

Browser-reported hardware information may be approximate or deliberately restricted for privacy.

### 79\. Peripherals

```text
peripherals/
├── peripheral_coordinator.js
├── peripheral_capabilities.js
├── usb/
│   ├── webusb_bridge.js
│   └── usb_permission.js
├── hid/
│   ├── webhid_bridge.js
│   └── hid_permission.js
├── serial/
│   ├── webserial_bridge.js
│   └── serial_permission.js
├── bluetooth/
│   ├── webbluetooth_bridge.js
│   └── bluetooth_permission.js
├── barcode/
│   ├── barcode_input_bridge.js
│   └── barcode_scanner_capabilities.js
├── weighing/
│   ├── weighing_device_bridge.js
│   └── measurement_evidence.js
├── security_keys/
│   └── security_key_capabilities.js
└── recovery/
    ├── peripheral_disconnected.js
    └── peripheral_reconnection.js
```

| Peripheral       | Browser support strategy                  |
| ---------------- | ----------------------------------------- |
| Barcode scanner  | Keyboard input or supported device API    |
| Receipt printer  | Browser printing or approved integration  |
| Electronic scale | Compatible serial or USB interface        |
| Document scanner | File import or supported device interface |
| Security key     | WebAuthn                                  |
| Camera           | MediaDevices                              |
| Microphone       | MediaDevices                              |
| Signature pad    | Pointer or supported device interface     |

Browser peripheral APIs have uneven support. No particular device API shall be mandatory for unrelated accounting functionality.

### PART XXVIII — POWER AND RESOURCE MANAGEMENT

### 80\. Power architecture

```text
power/
├── power_capabilities.js
├── power_context.js
├── battery/
│   ├── battery_capabilities.js
│   └── battery_state_bridge.js
├── activity/
│   ├── visibility_power_signal.js
│   └── optional_wake_lock_bridge.js
├── efficiency/
│   ├── power_aware_execution.js
│   └── discretionary_work_policy.js
└── recovery/
    └── power_interruption_signal.js
```

### 81\. Resource architecture

```text
resources/
├── resource_coordinator.js
├── resource_profile.js
├── memory/
│   ├── memory_capabilities.js
│   ├── wasm_memory_observer.js
│   └── memory_constraint_bridge.js
├── processing/
│   ├── processing_capacity.js
│   ├── worker_capacity.js
│   └── processing_constraint_bridge.js
├── storage/
│   ├── storage_capacity.js
│   └── storage_constraint_bridge.js
├── network/
│   └── network_constraint_bridge.js
├── graphics/
│   └── graphics_resource_profile.js
└── adaptation/
    ├── resource_profile_discovery.js
    └── runtime_resource_signal.js
```

### 82\. Adaptive execution

| Environment                  | Required behaviour                                  |
| ---------------------------- | --------------------------------------------------- |
| Low-memory browser           | Bounded buffers and reduced discretionary workloads |
| Limited processor capacity   | Resource-aware concurrency                          |
| High-performance workstation | Verified parallel execution                         |
| Hidden tab                   | Reduce optional activity                            |
| Frozen tab                   | Recover interrupted work                            |
| Limited storage              | Restrict unsafe writes                              |
| Slow connection              | Adapt transfer behaviour                            |
| Metered connection           | Reduce discretionary synchronisation                |
| Battery-powered device       | Adapt where power information is available          |
| Unsupported resource API     | Conservative approved execution profile             |

The design shall not impose arbitrary universal limits on the number of Books, accounts, transactions or organisations.

Resource limits required for safety shall be configurable, capability-derived and explicitly handled.

### PART XXIX — ENTERPRISE BROWSER ENVIRONMENTS

### 83\. Enterprise architecture

```text
enterprise/
├── enterprise_capabilities.js
├── managed_environment.js
├── configuration/
│   ├── managed_configuration_bridge.js
│   ├── endpoint_configuration.js
│   └── managed_restrictions.js
├── identity/
│   ├── enterprise_identity_bridge.js
│   └── identity_provider_context.js
├── deployment/
│   ├── managed_pwa_deployment.md
│   ├── enterprise_browser_policy.md
│   └── air_gapped_deployment.md
├── workstations/
│   ├── shared_workstation_policy.js
│   └── restricted_session_cleanup.js
└── security/
    ├── managed_security_context.js
    └── managed_data_boundary.js
```

Vimbai shall support compatible enterprise-managed browsers without becoming a browser-management or device-management platform.

Enterprise administration must not automatically grant access to unrelated personal or organisational financial information.

### PART XXX — RESILIENCE AND RECOVERY

### 84\. Recovery architecture

```text
recovery/
├── README.md
├── RECOVERY-DESIGN.md
├── RECOVERY-CONTRACT.md
├── recovery_coordinator.js
├── recovery_state.js
├── recovery_result.js
├── application/
│   ├── application_crash_recovery.js
│   ├── page_reload_recovery.js
│   └── discarded_tab_recovery.js
├── engine/
│   ├── wasm_engine_recovery.js
│   ├── worker_failure_recovery.js
│   └── engine_compatibility_recovery.js
├── storage/
│   ├── storage_recovery_bridge.js
│   ├── storage_eviction_recovery.js
│   └── storage_availability_recovery.js
├── operations/
│   ├── pending_operation_reference.js
│   ├── operation_outcome_resolution.js
│   └── interrupted_operation_recovery.js
├── sessions/
│   ├── session_recovery.js
│   └── credential_recovery_bridge.js
├── connectivity/
│   ├── interrupted_connection_recovery.js
│   └── synchronisation_recovery.js
├── backups/
│   ├── backup_availability.js
│   └── restoration_bridge.js
└── diagnostics/
    ├── recovery_evidence.js
    └── recovery_failure.js
```

### 85\. Interrupted financial operation

Financial operation submitted

Browser closes, worker crashes or connection fails

### Restore authoritative operation context

Committed

Display existing result

Not committed

Authorised safe retry

Indeterminate

Reconcile before retry

The browser shall never blindly repeat a financial operation because a JavaScript promise was rejected, a worker terminated or an HTTP response was lost.

### 86\. Failure isolation

| Failure                             | Required isolation                    |
| ----------------------------------- | ------------------------------------- |
| Camera unavailable                  | Camera capture                        |
| Microphone unavailable              | Audio capture                         |
| Notification denied                 | Notifications                         |
| WebGPU unavailable                  | Optional acceleration                 |
| Shared Worker unavailable           | Shared execution profile              |
| WebAssembly unavailable             | Local execution                       |
| Storage unavailable                 | Applicable local financial operations |
| One browser tab fails               | Affected browser context              |
| One Book fails                      | Authoritative Book isolation          |
| Network unavailable                 | Connected operations                  |
| Authentication provider unavailable | Applicable authentication             |
| Remote server unavailable           | Dependent remote operations           |
| Browser update incompatibility      | Affected compatibility profile        |

### PART XXXI — APPLICATION UPDATES

### 87\. Update architecture

```text
updates/
├── update_coordinator.js
├── update_state.js
├── installed_version.js
├── discovery/
│   ├── release_discovery.js
│   └── release_manifest_loader.js
├── staging/
│   ├── application_artifact_staging.js
│   ├── wasm_artifact_staging.js
│   └── staged_release_validation.js
├── compatibility/
│   ├── application_compatibility.js
│   ├── engine_compatibility.js
│   ├── contract_compatibility.js
│   └── data_compatibility_bridge.js
├── activation/
│   ├── update_activation.js
│   ├── tab_update_coordination.js
│   └── worker_update_coordination.js
├── integrity/
│   ├── release_signature_verification.js
│   └── artifact_integrity_verification.js
└── recovery/
    ├── interrupted_update.js
    ├── previous_release_restoration.js
    └── rollback_eligibility.js
```

### 88\. Coordinated update lifecycle

Discover compatible release

Download into isolated staging

Verify release artifacts

Verify Flutter and WebAssembly compatibility

Coordinate active tabs and workers

Resolve applicable pending operations

Activate compatible release

Verify authoritative storage compatibility

Retire obsolete reconstructable assets

The application shall not forcibly reload every active tab while financial operations are in progress.

An older cached application must not be allowed to write to an incompatible newer financial database.

### PART XXXII — DIAGNOSTICS AND OBSERVABILITY

### 89\. Diagnostics

```text
diagnostics/
├── diagnostics_coordinator.js
├── diagnostic_event.js
├── logging/
│   ├── browser_logger.js
│   ├── log_redaction.js
│   └── diagnostic_category.js
├── metrics/
│   ├── performance_observer_bridge.js
│   ├── resource_metrics.js
│   └── worker_metrics.js
├── failures/
│   ├── browser_failure_report.js
│   ├── unhandled_rejection_bridge.js
│   ├── wasm_failure_bridge.js
│   └── worker_failure_bridge.js
├── health/
│   ├── application_health.js
│   ├── engine_health_bridge.js
│   └── storage_health_bridge.js
└── export/
    ├── diagnostic_export.js
    └── diagnostic_consent.js
```

Browser developer consoles, error reporting systems and telemetry must not expose sensitive financial information, credentials or private keys.

The application shall support local diagnostics without requiring an external analytics provider.

### PART XXXIII — APPLICATION ASSETS

### 90\. Existing and expanded assets

```text
icons/
├── Icon-192.png
├── Icon-512.png
├── Icon-maskable-192.png
├── Icon-maskable-512.png
├── README.md
├── monochrome/
│   └── README.md
└── branding/
    └── README.md

assets/
├── README.md
├── startup/
│   ├── startup.css
│   └── startup_accessibility.css
├── offline/
│   └── offline_fallback.html
├── errors/
│   └── startup_failure.html
├── fonts/
│   └── README.md
└── licences/
    └── README.md
```

The existing icons shall be preserved until controlled branding changes are approved.

Flutter remains the owner of shared application assets.

Browser startup assets shall be kept minimal and independently usable when Flutter initialisation fails.

Production offline operation must not depend on mandatory external font, renderer or asset CDNs.

### PART XXXIV — PERFORMANCE AND SCALABILITY

### 91\. Performance architecture

```text
performance/
├── README.md
├── PERFORMANCE-CONTRACT.md
├── startup/
│   ├── cold_start.md
│   ├── warm_start.md
│   ├── offline_start.md
│   └── wasm_initialisation.md
├── responsiveness/
│   ├── main_thread_responsiveness.md
│   ├── frame_performance.md
│   └── worker_invocation.md
├── resources/
│   ├── memory.md
│   ├── processing.md
│   ├── storage.md
│   └── network.md
├── workloads/
│   ├── local_accounting.md
│   ├── large_book.md
│   ├── document_streaming.md
│   ├── multi_tab.md
│   └── synchronisation.md
└── optimisation/
    ├── lazy_initialisation.md
    ├── artifact_loading.md
    ├── streaming.md
    └── backpressure.md
```

### 92\. Scalability profiles

Low-resource device

Connected execution or verified lightweight local execution

Ordinary computer

Worker-based local execution and browser persistence

High-capacity workstation

Verified parallel execution and optional acceleration

Enterprise infrastructure

Distributed authoritative server execution through browser clients

Conceptual execution profiles, not measured throughput or hardware requirements.

Vimbai Web shall scale by selecting appropriate execution capabilities, not by requiring every browser to process enterprise-scale workloads locally.

### PART XXXV — CONFIGURATION

### 93\. Configuration architecture

```text
configuration/
├── README.md
├── CONFIGURATION-CONTRACT.md
├── application/
│   ├── application_configuration.schema.json
│   └── application_identity.md
├── execution/
│   ├── execution_profile.schema.json
│   └── execution_mode_policy.md
├── endpoints/
│   ├── endpoint_configuration.schema.json
│   └── endpoint_trust_policy.md
├── storage/
│   ├── storage_profile.schema.json
│   └── persistence_policy.md
├── security/
│   ├── browser_security_profile.schema.json
│   └── security_header_policy.md
├── resources/
│   ├── resource_profile.schema.json
│   └── resource_constraint_policy.md
├── deployment/
│   ├── deployment_profile.schema.json
│   └── deployment_configuration.md
└── validation/
    ├── configuration_validation.md
    └── configuration_precedence.md
```

Browser-delivered configuration is visible to the client.

It shall not contain server secrets, private signing keys or privileged database credentials.

### PART XXXVI — BROWSER COMPATIBILITY

### 94\. Compatibility architecture

```text
compatibility/
├── README.md
├── WEB-COMPATIBILITY.md
├── browsers/
│   ├── chromium.md
│   ├── firefox.md
│   ├── safari.md
│   ├── edge.md
│   └── future_browsers.md
├── environments/
│   ├── desktop_browser.md
│   ├── mobile_browser.md
│   ├── tablet_browser.md
│   ├── installed_pwa.md
│   ├── private_browsing.md
│   ├── enterprise_browser.md
│   └── embedded_browser.md
├── capabilities/
│   ├── wasm_compatibility.md
│   ├── worker_compatibility.md
│   ├── storage_compatibility.md
│   ├── security_compatibility.md
│   └── peripheral_compatibility.md
├── flutter/
│   ├── renderer_compatibility.md
│   ├── plugin_compatibility.md
│   └── dart_interop_compatibility.md
└── matrices/
    ├── browser_support.schema.json
    └── capability_matrix.schema.json
```

### 95\. Target browser families

| Browser family                 | Proposed support                                  |
| ------------------------------ | ------------------------------------------------- |
| Chrome                         | Primary compatibility candidate                   |
| Edge                           | Primary compatibility candidate                   |
| Firefox                        | Independent browser-engine verification           |
| Safari                         | Independent browser-engine verification           |
| Chromium-based mobile browsers | Mobile verification                               |
| iOS browsers                   | Platform-specific browser capability verification |
| Embedded WebViews              | Conditional support                               |
| Unsupported legacy browsers    | Explicit capability restriction                   |

Vimbai must not become dependent on a single browser vendor.

Support shall be determined through executable compatibility evidence rather than assumed from browser market share.

### PART XXXVII — DEPLOYMENT

### 96\. Deployment architecture

```text
deployment/
├── README.md
├── DEPLOYMENT-DESIGN.md
├── DEPLOYMENT-CONTRACT.md
├── static/
│   ├── static_hosting.md
│   ├── asset_layout.md
│   └── mime_types.md
├── routing/
│   ├── root_deployment.md
│   ├── subdirectory_deployment.md
│   └── navigation_fallback.md
├── security/
│   ├── security_headers.md
│   ├── cross_origin_isolation.md
│   ├── certificate_requirements.md
│   └── origin_configuration.md
├── caching/
│   ├── cache_control_policy.md
│   ├── immutable_artifacts.md
│   └── bootstrap_cache_policy.md
├── self_hosted/
│   ├── same_origin_deployment.md
│   ├── private_network_deployment.md
│   └── private_ca_deployment.md
├── air_gapped/
│   ├── offline_artifact_bundle.md
│   └── disconnected_installation.md
├── managed/
│   ├── managed_web_deployment.md
│   └── tenant_isolation.md
└── infrastructure/
    ├── existing_infrastructure_integration.md
    ├── reverse_proxy_contract.md
    └── deployment_verification.md
```

Actual Nginx, Caddy, container and Kubernetes deployment implementations shall remain in their appropriate existing infrastructure locations.

The web directory shall define browser-specific deployment requirements.

### 97\. Required HTTP content types

| Artifact     | Content type                                       |
| ------------ | -------------------------------------------------- |
| HTML         | text/html                                          |
| JavaScript   | text/javascript or compatible JavaScript MIME type |
| WebAssembly  | application/wasm                                   |
| JSON         | application/json                                   |
| Web manifest | application/manifest+json                          |
| CSS          | text/css                                           |
| PNG          | image/png                                          |

Deployment routing must not accidentally return `index.html` for missing WebAssembly or JavaScript artifacts.

### PART XXXVIII — DISTRIBUTION AND RELEASES

### 98\. Distribution architecture

```text
distribution/
├── README.md
├── DISTRIBUTION-DESIGN.md
├── DISTRIBUTION-CONTRACT.md
├── browser/
│   ├── direct_web_access.md
│   └── pwa_installation.md
├── self_hosted/
│   ├── self_hosted_bundle.md
│   └── installation_verification.md
├── offline/
│   ├── disconnected_distribution.md
│   └── offline_bundle_verification.md
├── enterprise/
│   ├── managed_browser_distribution.md
│   └── managed_pwa_distribution.md
└── releases/
    ├── release_manifest.schema.json
    ├── release_checklist.md
    └── release_provenance.md
```

### 99\. Proposed release artifact

```text
Vimbai-Web-Release/
├── index.html
├── manifest.json
├── favicon.png
├── flutter_bootstrap.js
├── Generated Flutter application artifacts
├── Generated renderer artifacts
├── icons/
├── assets/
├── wasm/
│   ├── Approved Rust WebAssembly artifacts
│   └── Generated interoperability bindings
├── workers/
│   └── Approved browser worker artifacts
├── licenses/
├── release-manifest.json
├── release-signature
├── SHA256SUMS
└── sbom.json
```

Exact generated filenames shall be derived from the verified Flutter and Rust build outputs.

The browser release should be distributable as one independently verifiable ZIP archive for self-hosting and disconnected deployment.

Release signatures and manifests shall be independently verifiable outside the deployed application. A manifest downloaded from a compromised origin is not sufficient protection against that origin.

### PART XXXIX — BUILD ENGINEERING

### 100\. Build architecture

```text
build/
├── README.md
├── BUILD-DESIGN.md
├── BUILD-CONTRACT.md
├── flutter/
│   ├── flutter_web_build.md
│   ├── javascript_build_profile.md
│   ├── wasm_build_profile.md
│   └── renderer_configuration.md
├── rust/
│   ├── rust_wasm_target.md
│   ├── cargo_integration.md
│   ├── target_dependency_policy.md
│   └── generated_bindings.md
├── javascript/
│   ├── module_integration.md
│   ├── dependency_policy.md
│   └── worker_build_integration.md
├── artifacts/
│   ├── artifact_assembly.md
│   ├── artifact_integrity.md
│   └── artifact_manifest.md
└── verification/
    ├── build_reproducibility.md
    ├── dependency_verification.md
    └── build_provenance.md
```

### 101\. Build profiles

| Profile               | Purpose                                  |
| --------------------- | ---------------------------------------- |
| Development           | Debugging and local development          |
| Browser compatibility | Cross-browser verification               |
| Connected production  | Remote financial execution               |
| Local production      | Verified Rust WebAssembly execution      |
| Threaded production   | Compatible isolated browser environments |
| Self-hosted           | Configurable sovereign deployment        |
| Air-gapped            | Complete local application artifacts     |

Flutter's existing build system shall remain the application build entry point.

A second JavaScript application framework shall not be introduced merely to host the existing Flutter application.

### 102\. Candidate build commands

The following are candidate commands to be verified against the actual repository toolchain:

```bash
flutter build web --release
```

```bash
flutter build web --release --wasm
```

```bash
rustup target add wasm32-unknown-unknown
```

The final Cargo build command must use the verified authoritative Rust package and feature configuration.

No unverified WebAssembly package name is being asserted here.

### PART XL — TESTING

### 103\. Testing architecture

```text
tests/
├── README.md
├── unit/
│   ├── foundation/
│   │   ├── resource_ownership.test.js
│   │   └── message_validation.test.js
│   ├── bootstrap/
│   │   └── bootstrap.test.js
│   ├── lifecycle/
│   │   └── lifecycle.test.js
│   ├── capabilities/
│   │   └── capability_discovery.test.js
│   ├── storage/
│   │   ├── storage_capabilities.test.js
│   │   └── storage_error_mapping.test.js
│   └── security/
│       └── origin_validation.test.js
├── integration/
│   ├── flutter/
│   │   └── flutter_bridge.test.js
│   ├── wasm/
│   │   ├── wasm_loading.test.js
│   │   └── wasm_contract.test.js
│   ├── workers/
│   │   └── worker_lifecycle.test.js
│   ├── storage/
│   │   ├── opfs_integration.test.js
│   │   └── indexeddb_integration.test.js
│   └── authentication/
│       └── session_coordination.test.js
├── concurrency/
│   ├── multi_tab.test.js
│   ├── writer_coordination.test.js
│   ├── session_refresh.test.js
│   └── worker_failure.test.js
├── security/
│   ├── content_security.test.js
│   ├── cross_origin.test.js
│   ├── session_security.test.js
│   ├── cache_privacy.test.js
│   └── malicious_message.test.js
├── resilience/
│   ├── browser_crash.test.js
│   ├── storage_exhaustion.test.js
│   ├── interrupted_operation.test.js
│   ├── offline_startup.test.js
│   └── update_recovery.test.js
├── compatibility/
│   ├── chromium.test.js
│   ├── firefox.test.js
│   └── webkit.test.js
├── accessibility/
│   ├── keyboard_navigation.test.js
│   └── application_accessibility.test.js
├── deployment/
│   ├── base_path.test.js
│   ├── security_headers.test.js
│   └── offline_assets.test.js
└── end_to_end/
    ├── local_financial_execution.test.js
    ├── remote_financial_execution.test.js
    ├── synchronisation.test.js
    └── financial_recovery.test.js
```

The final test framework shall reuse an existing repository-approved browser automation framework where available.

Playwright is a candidate for cross-browser automation, but its WebKit tests alone do not establish complete Safari compatibility on actual Apple devices.

### 104\. Test authority

| Test category                  | Authoritative location        |
| ------------------------------ | ----------------------------- |
| Financial arithmetic           | Common Money                  |
| Ledger correctness             | Ledger Core                   |
| Accounting principles          | Accounting                    |
| Database transaction semantics | Database adapters             |
| Financial synchronisation      | Authoritative synchronisation |
| Runtime scheduling             | Runtime                       |
| Flutter presentation           | Flutter tests                 |
| Browser lifecycle              | Web tests                     |
| WebAssembly hosting            | Web integration tests         |
| Browser storage primitives     | Web storage tests             |
| Cross-tab coordination         | Web concurrency tests         |
| Browser security headers       | Web deployment tests          |
| Complete financial workflow    | Coordinated end-to-end tests  |

### PART XLI — VERIFICATION, EVIDENCE AND BENCHMARKS

### 105\. Verification

```text
verification/
├── README.md
├── VERIFICATION-DESIGN.md
├── build/
│   ├── toolchain_verification.md
│   ├── dependency_verification.md
│   └── reproducibility.md
├── wasm/
│   ├── target_verification.md
│   ├── contract_verification.md
│   └── artifact_verification.md
├── storage/
│   ├── durability_verification.md
│   ├── concurrency_verification.md
│   └── recovery_verification.md
├── security/
│   ├── browser_security_verification.md
│   ├── session_security_verification.md
│   └── supply_chain_verification.md
├── compatibility/
│   ├── browser_verification.md
│   └── capability_verification.md
├── deployment/
│   ├── deployment_verification.md
│   └── offline_distribution_verification.md
└── readiness/
    ├── acceptance_criteria.md
    └── readiness_report.schema.json
```

### 106\. Evidence

```text
evidence/
├── README.md
├── evidence.schema.json
├── build/
│   └── build_evidence.schema.json
├── wasm/
│   └── wasm_evidence.schema.json
├── storage/
│   └── durability_evidence.schema.json
├── tests/
│   └── test_evidence.schema.json
├── security/
│   └── security_evidence.schema.json
├── compatibility/
│   └── compatibility_evidence.schema.json
├── performance/
│   └── performance_evidence.schema.json
└── releases/
    └── release_evidence.schema.json
```

### 107\. Benchmarks

```text
benchmarks/
├── README.md
├── methodology.md
├── workloads/
│   ├── cold_start.md
│   ├── warm_start.md
│   ├── offline_start.md
│   ├── wasm_initialisation.md
│   ├── transaction_entry.md
│   ├── statement_availability.md
│   ├── large_document_streaming.md
│   ├── multi_tab_execution.md
│   └── synchronisation.md
├── profiles/
│   ├── low_memory_mobile.md
│   ├── ordinary_laptop.md
│   ├── high_capacity_workstation.md
│   └── enterprise_browser.md
└── results/
    └── benchmark_result.schema.json
```

### 108\. Fixtures

```text
fixtures/
├── README.md
├── synthetic_financial_records/
├── browser_messages/
├── wasm_responses/
├── lifecycle_events/
├── worker_events/
├── storage_scenarios/
├── security_profiles/
├── session_scenarios/
├── synthetic_documents/
├── recovery_scenarios/
└── deployment_profiles/
```

Fixtures shall contain synthetic data and test-only credentials.

### PART XLII — TOOLING AND DOCUMENTATION

### 109\. Tooling

```text
tooling/
├── README.md
├── build/
│   ├── flutter_build.md
│   ├── wasm_build.md
│   └── artifact_assembly.md
├── inspection/
│   ├── wasm_inspection.md
│   ├── dependency_inspection.md
│   └── browser_artifact_inspection.md
├── verification/
│   ├── browser_verification.md
│   ├── security_verification.md
│   └── release_verification.md
└── integration/
    ├── xtask_integration.md
    └── ci_integration.md
```

### 110\. Documentation

```text
docs/
├── README.md
├── architecture/
│   ├── overview.md
│   ├── browser_host.md
│   ├── flutter_boundary.md
│   ├── wasm_boundary.md
│   └── authority_boundaries.md
├── development/
│   ├── environment_setup.md
│   ├── browser_development.md
│   ├── worker_development.md
│   ├── wasm_integration.md
│   └── adding_browser_capabilities.md
├── security/
│   ├── browser_security.md
│   ├── session_security.md
│   ├── webauthn.md
│   ├── cross_origin_isolation.md
│   └── release_security.md
├── storage/
│   ├── browser_persistence.md
│   ├── storage_limitations.md
│   └── backup_and_recovery.md
├── deployment/
│   ├── web_hosting.md
│   ├── self_hosting.md
│   ├── air_gapped_deployment.md
│   └── enterprise_deployment.md
├── operations/
│   ├── offline_operation.md
│   ├── updates.md
│   ├── recovery.md
│   └── diagnostics.md
└── troubleshooting/
    ├── startup_failure.md
    ├── wasm_failure.md
    ├── storage_failure.md
    ├── browser_compatibility.md
    └── deployment_failure.md
```

### PART XLIII — REQUIRED RECONCILIATION OUTSIDE THE WEB DIRECTORY

### 111\. Existing Flutter components requiring expansion

These are existing paths identified during repository inspection.

| Existing file                       | Required reconciliation                                  |
| ----------------------------------- | -------------------------------------------------------- |
| lib/main.dart                       | Browser startup and lifecycle                            |
| core/api/api_client.dart            | Conditional native/browser transport                     |
| core/api/amount.dart                | Exact browser monetary conformance                       |
| core/api/session_token.dart         | Browser credential policy                                |
| core/local_db/database_helper.dart  | Platform-neutral persistence integration                 |
| core/local_db/local_database.dart   | Remove production dependence on mock persistence         |
| core/local_db/user_local_data.dart  | Browser storage and privacy                              |
| core/offline/sync_service.dart      | Multi-tab coordination and authoritative synchronisation |
| core/realtime/realtime_service.dart | Browser real-time transport                              |
| pubspec.yaml                        | Browser-compatible dependency resolution                 |

Some of these files were inventoried but not fully read. Their exact implementation changes require further inspection.

### 112\. Proposed shared Flutter platform abstraction

Subject to reconciliation with existing shared abstractions:

```text
apps/flutter/lib/core/
└── platform/
    ├── platform_capabilities.dart
    ├── platform_context.dart
    ├── execution/
    │   ├── execution_interface.dart
    │   ├── native_execution.dart
    │   └── web_execution.dart
    ├── transport/
    │   ├── transport_interface.dart
    │   ├── native_transport.dart
    │   └── web_transport.dart
    ├── storage/
    │   ├── storage_interface.dart
    │   ├── native_storage.dart
    │   └── web_storage.dart
    └── interoperability/
        ├── engine_interface.dart
        ├── native_engine_bridge.dart
        └── web_engine_bridge.dart
```

These proposed shared abstractions shall not become a second financial runtime.

### 113\. Rust workspace reconciliation

| Existing component                  | Required work                                          |
| ----------------------------------- | ------------------------------------------------------ |
| rust/crates/kernel/ledger-core/     | Verify target compatibility without duplicating ledger |
| rust/crates/kernel/ledger-services/ | Verify compatible invocation                           |
| rust/crates/adapters/database/      | Establish approved browser persistence backend         |
| rust/crates/adapters/wire/          | Reuse canonical interoperability                       |
| rust/crates/common/                 | Verify exact financial primitives                      |
| rust/crates/application/            | Reconcile local orchestration                          |
| rust/crates/platform/offline-sync/  | Reconcile browser synchronisation                      |
| rust/apps/api-server/               | Verify browser transport and deployment                |

No separate Web Ledger Core shall be created.

### PART XLIV — END-TO-END FINANCIAL EXECUTION

### 114\. Financial processing flow

User enters transaction

Flutter Web presentation

Validate application request

Existing application orchestration

Select authorised execution context

Local WebAssembly or remote API

Evaluate identity and security

Authoritative security architecture

Apply accounting and financial rules

Existing financial domains

Commit financial records

Ledger Core and approved database adapter

Update financial projections

Accounting and reporting

Return authoritative operation outcome

Runtime and wire contracts

Display current financial position

Flutter Web presentation

Users shall be able to access applicable financial statements and reports at any supported point in time without arbitrary month-end or year-end closure.

The browser shall display authoritative results and report freshness.

It shall not independently invent financial statement balances.

### 115\. Fundamental financial guarantees

| Guarantee      | Web integration obligation                     |
| -------------- | ---------------------------------------------- |
| Atomicity      | Preserve authoritative transaction boundaries  |
| Consistency    | Preserve financial validation                  |
| Isolation      | Preserve Book and organisation contexts        |
| Durability     | Use verified persistence guarantees            |
| Immutability   | Never directly modify committed ledger records |
| Determinism    | Preserve canonical representations             |
| Idempotency    | Preserve operation identity                    |
| Traceability   | Propagate approved correlation references      |
| Recoverability | Resolve interrupted operations                 |

### 116\. Monetary interoperability

The following representation is compatible with the documented monetary boundary:

```json
{
  "amount": "123456789012345678901234567890.550000"
}
```

The following representation is unsafe for authoritative browser monetary processing:

```json
{
  "amount": 123456789012345678901234567890.55
}
```

The browser must preserve the exact decimal representation through parsing, transmission, storage and invocation.

### PART XLV — MANDATORY ARCHITECTURAL INVARIANTS

### 117\. Normative requirements

| ID      | Invariant                                                          |
| ------- | ------------------------------------------------------------------ |
| WEB-001 | Preserve the existing Flutter web shell                            |
| WEB-002 | Preserve configurable base-path deployment                         |
| WEB-003 | Preserve Flutter bootstrap ownership                               |
| WEB-004 | Preserve existing application icons until approved migration       |
| WEB-005 | Do not create a second ledger                                      |
| WEB-006 | Do not create a second accounting engine                           |
| WEB-007 | Do not create independent monetary arithmetic                      |
| WEB-008 | Preserve exact monetary representations                            |
| WEB-009 | Do not silently convert invalid financial values into zero         |
| WEB-010 | Preserve authoritative operation identities                        |
| WEB-011 | Reuse existing wire contracts                                      |
| WEB-012 | Reuse existing API server                                          |
| WEB-013 | Reconcile existing Flutter HTTP transport                          |
| WEB-014 | Reconcile existing Flutter authentication                          |
| WEB-015 | Reconcile existing Flutter persistence                             |
| WEB-016 | Reconcile existing Flutter synchronisation                         |
| WEB-017 | Mock persistence shall not own financial truth                     |
| WEB-018 | Browser storage guarantees shall be explicitly verified            |
| WEB-019 | Browser storage eviction shall be recoverable where backups exist  |
| WEB-020 | Storage exhaustion shall not corrupt financial records             |
| WEB-021 | Cache Storage shall not become a ledger                            |
| WEB-022 | Local Storage shall not become a financial database                |
| WEB-023 | Long-lived sensitive tokens shall receive approved protection      |
| WEB-024 | WebCrypto shall not become a separate key authority                |
| WEB-025 | WebAuthn shall provide evidence rather than financial authority    |
| WEB-026 | Offline authorisation shall remain policy-governed                 |
| WEB-027 | Browser identity shall not replace Vimbai identity                 |
| WEB-028 | Browser capability claims shall be verified                        |
| WEB-029 | Unsupported capabilities shall degrade safely                      |
| WEB-030 | Production deployments shall use secure transport                  |
| WEB-031 | Certificate verification shall not be bypassed                     |
| WEB-032 | Cross-origin communication shall be restricted                     |
| WEB-033 | Content Security Policy shall be verified                          |
| WEB-034 | Sensitive resources shall not be cached indiscriminately           |
| WEB-035 | Browser messages shall be validated                                |
| WEB-036 | Worker messages shall preserve authorised context                  |
| WEB-037 | Multi-tab financial concurrency shall be verified                  |
| WEB-038 | Multi-tab session refresh shall be coordinated                     |
| WEB-039 | Logout shall propagate across applicable contexts                  |
| WEB-040 | Browser locks shall not replace database isolation                 |
| WEB-041 | Worker failure shall not cause duplicate posting                   |
| WEB-042 | Page reload shall not imply financial failure                      |
| WEB-043 | Browser termination shall not be required for financial durability |
| WEB-044 | Financial commitment shall not depend on unload callbacks          |
| WEB-045 | Service Workers shall not be treated as permanent processes        |
| WEB-046 | Service Worker ownership shall be coordinated                      |
| WEB-047 | Application updates shall preserve financial records               |
| WEB-048 | Incompatible cached versions shall not corrupt data                |
| WEB-049 | Incompatible downgrades shall be restricted                        |
| WEB-050 | WebAssembly artifacts shall be independently verifiable            |
| WEB-051 | WebAssembly interfaces shall be versioned                          |
| WEB-052 | Native dependency compatibility shall be verified                  |
| WEB-053 | WebAssembly memory shall be resource-aware                         |
| WEB-054 | Shared-memory execution shall require verified capabilities        |
| WEB-055 | Single-threaded execution shall remain available where supported   |
| WEB-056 | Main-thread blocking shall be minimised                            |
| WEB-057 | Large documents shall support bounded streaming                    |
| WEB-058 | Capture permissions shall be minimised                             |
| WEB-059 | Peripheral failure shall not disable unrelated functionality       |
| WEB-060 | Browser notifications shall not own financial events               |
| WEB-061 | External links shall be treated as untrusted                       |
| WEB-062 | External documents shall be treated as untrusted                   |
| WEB-063 | Browser diagnostics shall be redacted                              |
| WEB-064 | Browser fingerprinting shall be minimised                          |
| WEB-065 | External analytics shall not be mandatory                          |
| WEB-066 | External CDNs shall not be mandatory for offline operation         |
| WEB-067 | Self-hosting shall remain supported                                |
| WEB-068 | Air-gapped deployment shall be supported where verified            |
| WEB-069 | Managed services shall remain optional                             |
| WEB-070 | Browser installation shall remain optional                         |
| WEB-071 | New Books shall not require wholesale browser rewrites             |
| WEB-072 | New browsers shall not require financial engine rewrites           |
| WEB-073 | Browser locale shall not alter financial truth                     |
| WEB-074 | Browser time shall not override authoritative ordering             |
| WEB-075 | Resource constraints shall be explicit                             |
| WEB-076 | No arbitrary universal financial capacity limits                   |
| WEB-077 | Do not duplicate OCR interpretation                                |
| WEB-078 | Do not duplicate reporting engines                                 |
| WEB-079 | Do not duplicate database schemas                                  |
| WEB-080 | Do not duplicate synchronisation algorithms                        |
| WEB-081 | Do not duplicate security policy engines                           |
| WEB-082 | Do not duplicate commercial entitlement authority                  |
| WEB-083 | Every authored component shall be documented                       |
| WEB-084 | Generated artifacts shall remain generated                         |
| WEB-085 | Release provenance shall be verifiable                             |
| WEB-086 | Browser compatibility shall require executable evidence            |
| WEB-087 | Financial operation outcomes shall be explicit                     |
| WEB-088 | Local and remote authority shall not be confused                   |
| WEB-089 | Placeholder implementations shall not count as complete            |
| WEB-090 | D4 readiness shall require repository-governed evidence            |

### PART XLVI — IMPLEMENTATION ROADMAP

### 118\. Ordered implementation phases

| Phase | Required work                                            |
| ----- | -------------------------------------------------------- |
| 1     | Complete repository governance discovery                 |
| 2     | Inspect applicable architectural decisions               |
| 3     | Inspect Flutter dependency resolution                    |
| 4     | Inspect existing browser-related Flutter implementations |
| 5     | Inspect authentication and credential consumers          |
| 6     | Inspect SQLite and local database consumers              |
| 7     | Inspect existing synchronisation implementation          |
| 8     | Inspect existing Rust runtime                            |
| 9     | Inspect existing Rust interoperability boundary          |
| 10    | Establish WebAssembly dependency compatibility           |
| 11    | Establish browser authority boundaries                   |
| 12    | Establish master web design documentation                |
| 13    | Establish browser support matrix                         |
| 14    | Correct application metadata                             |
| 15    | Reconcile manifest identity                              |
| 16    | Establish responsive installation configuration          |
| 17    | Preserve configurable base-path deployment               |
| 18    | Establish browser bootstrap                              |
| 19    | Establish browser capability discovery                   |
| 20    | Reconcile dart:io dependencies                           |
| 21    | Establish browser-compatible API transport               |
| 22    | Verify exact monetary interoperability                   |
| 23    | Correct misleading monetary parse fallbacks              |
| 24    | Establish secure session policy                          |
| 25    | Establish cross-tab session coordination                 |
| 26    | Establish browser security headers                       |
| 27    | Establish secure deployment profiles                     |
| 28    | Verify connected web execution                           |
| 29    | Establish Rust WebAssembly build                         |
| 30    | Establish browser-compatible database adapter            |
| 31    | Establish generated interoperability bindings            |
| 32    | Establish WebAssembly artifact loading                   |
| 33    | Establish dedicated engine Worker                        |
| 34    | Establish browser execution profiles                     |
| 35    | Establish Worker lifecycle management                    |
| 36    | Establish browser message contracts                      |
| 37    | Establish browser storage capabilities                   |
| 38    | Establish OPFS integration                               |
| 39    | Establish applicable IndexedDB integration               |
| 40    | Establish persistence and quota management               |
| 41    | Establish browser storage recovery                       |
| 42    | Establish multi-tab writer coordination                  |
| 43    | Establish authoritative local execution                  |
| 44    | Establish local financial durability verification        |
| 45    | Establish Service Worker ownership                       |
| 46    | Establish offline application shell                      |
| 47    | Establish offline startup                                |
| 48    | Establish offline authentication integration             |
| 49    | Establish interrupted-operation recovery                 |
| 50    | Reconcile synchronisation scheduling                     |
| 51    | Establish synchronisation recovery                       |
| 52    | Establish self-hosted connectivity                       |
| 53    | Establish federation transport integration               |
| 54    | Establish WebCrypto provider integration                 |
| 55    | Establish WebAuthn evidence integration                  |
| 56    | Establish notification integration                       |
| 57    | Establish camera integration                             |
| 58    | Establish microphone integration                         |
| 59    | Establish document streaming                             |
| 60    | Establish browser printing                               |
| 61    | Establish applicable peripheral integration              |
| 62    | Establish secure external activation                     |
| 63    | Establish accessibility integration                      |
| 64    | Establish localisation integration                       |
| 65    | Establish adaptive resource management                   |
| 66    | Establish enterprise deployment integration              |
| 67    | Establish privacy-preserving diagnostics                 |
| 68    | Establish coordinated application updates                |
| 69    | Establish release artifact integrity                     |
| 70    | Establish self-hosted distribution                       |
| 71    | Establish air-gapped distribution                        |
| 72    | Establish browser unit tests                             |
| 73    | Establish browser integration tests                      |
| 74    | Establish concurrency tests                              |
| 75    | Establish browser security tests                         |
| 76    | Establish storage durability tests                       |
| 77    | Establish resilience tests                               |
| 78    | Establish end-to-end financial tests                     |
| 79    | Establish cross-browser compatibility testing            |
| 80    | Establish performance benchmarks                         |
| 81    | Establish release provenance                             |
| 82    | Complete per-file documentation                          |
| 83    | Complete independent verification                        |
| 84    | Assess formal D4 readiness                               |

### PART XLVII — D4 READINESS ASSESSMENT

### 119\. Proposed verification gates

Web verification checklist

### 0 / 44

### 0%

Repository governance reconciled

Applicable architectural decisions reconciled

Flutter dependencies reconciled

Browser-compatible API transport verified

Exact monetary interoperability verified

Authentication consumers reconciled

Browser credential protection verified

Existing local persistence reconciled

Existing synchronisation reconciled

Browser security headers verified

Application identity verified

Base-path deployment verified

Flutter build verified

Rust WebAssembly target verified

WebAssembly interoperability verified

Browser database adapter verified

Worker lifecycle verified

Multi-tab concurrency verified

Session refresh coordination verified

Browser storage durability verified

Storage eviction recovery verified

Quota exhaustion recovery verified

Service Worker lifecycle verified

Offline application startup verified

Authoritative offline execution verified

Financial operation recovery verified

Idempotency integration verified

Local and remote authority verified

Synchronisation conformance verified

Self-hosted deployment verified

Air-gapped deployment verified

WebAuthn integration verified where applicable

Cryptographic provider integration verified

Application update compatibility verified

Accessibility verified

Resource-constrained execution verified

Cross-browser compatibility verified

End-to-end financial execution verified

Security verification complete

Performance benchmarks complete

Release integrity verified

Independent evidence available

Per-file documentation complete

Formal repository D4 criteria satisfied

Reset assessment

This is a proposed verification checklist, not an actual measured readiness score.

The repository's formal D4 definition remains authoritative.

### PART XLVIII — ACCEPTANCE SCENARIOS

### 120\. Mandatory verification scenarios

| Scenario                                 | Expected outcome                               |
| ---------------------------------------- | ---------------------------------------------- |
| Open Vimbai without installation         | Supported connected operation                  |
| Install PWA                              | Compatible standalone operation                |
| Launch installed application offline     | Verified offline capabilities                  |
| Launch without external CDN access       | Locally available application assets           |
| Enter transaction offline                | Authoritative local processing where supported |
| Browser crashes during posting           | Resolve authoritative outcome                  |
| Worker terminates during posting         | No blind duplicate posting                     |
| Page refreshes during processing         | Recover operation reference                    |
| Multiple tabs submit transactions        | Authoritative concurrency preserved            |
| Multiple tabs refresh authentication     | Coordinated session lifecycle                  |
| User logs out in one tab                 | Applicable sessions invalidated                |
| Browser restores cached page             | Sensitive context revalidated                  |
| Browser storage becomes full             | Safe write restriction                         |
| Browser storage is evicted               | Explicit loss detection and available recovery |
| Private browsing used                    | Appropriate persistence restrictions           |
| Browser profile deleted                  | Restore from approved independent backup       |
| WebAssembly unavailable                  | Approved alternative execution mode            |
| Shared Worker unavailable                | Compatible coordination profile                |
| Shared memory unavailable                | Single-threaded profile                        |
| WebGPU unavailable                       | CPU execution                                  |
| Camera permission denied                 | Unrelated functionality remains available      |
| Microphone disconnected                  | Capture safely interrupted                     |
| Large document imported                  | Bounded streaming                              |
| Malicious document imported              | Safe staging and validation                    |
| Malicious browser message received       | Safely rejected                                |
| Cross-origin request unauthorised        | Rejected                                       |
| Session expires                          | Approved reauthentication                      |
| Network fails after financial submission | Resolve operation outcome                      |
| Self-hosted endpoint configured          | Secure authorised connection                   |
| Private certificate authority used       | Browser trust requirements preserved           |
| Application deployed under subdirectory  | Correct routing and asset resolution           |
| Browser update occurs                    | Compatibility verified                         |
| Application updates during active work   | Coordinated safe activation                    |
| Older cached version opens               | Compatibility restriction where necessary      |
| Release artifact tampered with           | Verification fails                             |
| Device locale changes                    | Financial values remain unchanged              |
| Device time changes                      | Authoritative ordering preserved               |
| New Book type introduced                 | Browser host remains reusable                  |
| One organisation fails                   | Other authorised contexts remain isolated      |
| Managed infrastructure unavailable       | Unrelated local capabilities remain available  |

### PART XLIX — PER-FILE DOCUMENTATION STANDARD

### 121\. Mandatory documentation fields

Every authored JavaScript module, HTML file, manifest, CSS file, configuration, worker, test and deployment specification shall document applicable responsibilities.

| Documentation field | Requirement                           |
| ------------------- | ------------------------------------- |
| Purpose             | Why the file exists                   |
| Authority           | What it owns                          |
| Boundaries          | What it must not implement            |
| Dependencies        | Approved dependencies                 |
| Inputs              | Accepted information                  |
| Outputs             | Produced results                      |
| Lifecycle           | Initialisation and termination        |
| Ownership           | Browser resource ownership            |
| Concurrency         | Tab, Worker and execution constraints |
| Security            | Trust boundaries                      |
| Privacy             | Information handling                  |
| Permissions         | Browser permissions                   |
| Compatibility       | Required browser capabilities         |
| Failure             | Expected failure conditions           |
| Recovery            | Restoration behaviour                 |
| Performance         | Resource requirements                 |
| Verification        | Associated executable tests           |
| Provenance          | Design and implementation references  |

Generated files shall remain generated and reference their authoritative source documentation.

### PART L — CROSS-PLATFORM PARITY

### 122\. Unified Vimbai architecture

| Capability          | Native platforms            | Web                             |
| ------------------- | --------------------------- | ------------------------------- |
| Presentation        | Flutter                     | Flutter Web                     |
| Financial engine    | Rust native                 | Rust WebAssembly or remote Rust |
| Financial authority | Ledger Core                 | Same Ledger Core                |
| Local storage       | Native database adapters    | Approved browser adapter        |
| Concurrency         | Native runtime              | Browser Workers and runtime     |
| Authentication      | Native providers            | WebAuthn and approved providers |
| Cryptography        | Approved native providers   | WebCrypto integration           |
| Offline operation   | Verified native persistence | Verified browser persistence    |
| Synchronisation     | Authoritative architecture  | Same architecture               |
| Hardware access     | Native APIs                 | Browser capabilities            |
| Distribution        | Native packages             | Web and PWA                     |
| Self-hosting        | Supported architecture      | Supported architecture          |

Android

iOS

Windows

macOS

Linux

Web

### One shared Flutter application architecture

Native Rust execution

Rust WebAssembly execution

### One authoritative financial architecture

Identical financial semantics across supported execution targets

### PART LI — EXPECTED FINAL SYSTEM CHARACTERISTICS

### 123\. Target capabilities

Universal browser access

Access Vimbai without mandatory native application installation.

Offline-first

Verified local execution without mandatory internet connectivity.

WebAssembly-powered

Reuse the authoritative Rust architecture inside compatible browsers.

Zero-trust security

Authoritative security decisions combined with browser security controls.

Modern authentication

Passkeys and compatible authentication evidence.

Browser-local persistence

Verified storage integration with explicit durability limitations.

Resilient

Recovery from interrupted operations, browser crashes and Worker failures.

Concurrent

Coordinated browser tabs and execution contexts.

Self-hostable

Organisation-controlled deployments and financial infrastructure.

Federated

Integration with authoritative federation and synchronisation.

Privacy-first

Minimal permissions and controlled information disclosure.

Resource-aware

Adaptive operation across resource-constrained and high-capacity devices.

Multimodal

Camera, audio, document capture and streaming integration.

Accessible

Responsive interfaces and compatible browser accessibility services.

Independently verifiable

Artifact integrity, release provenance and executable conformance evidence.

Extensible

Additional Books, browsers and hardware without wholesale financial redesign.

### PART LII — REPOSITORY VERIFICATION STATUS

### 124\. Actual inspection results

| Item                                    | Status                |
| --------------------------------------- | --------------------- |
| Repository access                       | Successful            |
| Commit pinned                           | Yes                   |
| Complete web directory inventory        | Verified              |
| index.html                              | Fully read            |
| manifest.json                           | Fully read            |
| Favicon                                 | Inventoried           |
| Four application icons                  | Inventoried           |
| Flutter pubspec.yaml                    | Fully read            |
| Flutter main.dart                       | Fully read            |
| Flutter core directory                  | Inventoried           |
| Flutter amount.dart                     | Partially read        |
| Flutter api_client.dart                 | Partially read        |
| Flutter local_database.dart             | Partially read        |
| Flutter sync_service.dart               | Partially read        |
| Rust application directory              | Inventoried           |
| Rust adapter directory                  | Inventoried           |
| Database adapter Cargo.toml             | Fully read            |
| Wire adapter Cargo.toml                 | Fully read            |
| API server Cargo.toml                   | Partially read        |
| rust/MONEY.md                           | Fully read            |
| Root AGENTS.md                          | Opening sections read |
| Complete governance discovery           | Pending               |
| Complete dependency graph audit         | Pending               |
| Complete local runtime audit            | Pending               |
| Complete browser storage reconciliation | Pending               |
| Rust WebAssembly compilation            | Not executed          |
| Flutter Web compilation                 | Not executed          |
| Browser compatibility tests             | Not executed          |
| Financial conformance tests             | Not executed          |
| Security tests                          | Not executed          |
| Proposed architecture                   | Designed              |
| Proposed files                          | Not implemented       |
| Repository modifications                | None                  |
| D4 certification                        | Pending               |

### 125\. Important limitations and architectural decisions

The proposed WebAssembly target, browser storage backend, Worker architecture, PWA capabilities, deployment profiles and expanded directory structures are design decisions, not claims of existing functionality.

The complete repository governance discovery required by `AGENTS.md` remains unfinished. Consequently, this document should be treated as a comprehensive proposed design pending formal architectural reconciliation.

The largest unresolved technical dependency is establishing that Vimbai's existing authoritative Rust financial architecture can execute inside browsers with equivalent financial correctness and explicitly verified persistence guarantees.

### PART LIII — IMMEDIATE IMPLEMENTATION PRIORITIES

### 126\. What should be implemented first

Based on the actual repository inspection, I recommend the following order:

| Priority | Work                                                |
| -------- | --------------------------------------------------- |
| P0       | Complete repository and architectural discovery     |
| P0       | Correct browser-incompatible Flutter dependencies   |
| P0       | Verify exact monetary representations               |
| P0       | Establish secure connected browser execution        |
| P0       | Reconcile existing local database authority         |
| P0       | Verify Rust WebAssembly dependency compatibility    |
| P0       | Establish authoritative browser persistence         |
| P0       | Establish interrupted-operation recovery            |
| P1       | Establish WebAssembly Worker integration            |
| P1       | Establish multi-tab coordination                    |
| P1       | Establish offline application startup               |
| P1       | Establish synchronisation integration               |
| P1       | Establish self-hosted and air-gapped deployment     |
| P1       | Establish browser security and session verification |
| P2       | Establish advanced multimodal integration           |
| P2       | Establish optional peripheral integration           |
| P2       | Establish parallel and accelerated execution        |
| P2       | Establish advanced enterprise integration           |

Connected Web can be verified before full local WebAssembly execution is completed. However, Vimbai must not describe that initial connected implementation as a complete offline financial application.

### PART LIV — PERMANENT ARCHITECTURAL PRINCIPLE

### 127\. Responsibility separation

```text
Web
    Hosts Vimbai inside browsers.

Android
    Hosts Vimbai on Android.

iOS
    Hosts Vimbai on iOS.

Windows
    Hosts Vimbai on Windows.

macOS
    Hosts Vimbai on macOS.

Linux
    Hosts Vimbai on Linux.

Flutter
    Provides shared presentation and user workflows.

WebAssembly
    Provides a compatible execution target.

Runtime
    Coordinates authoritative execution.

Common
    Defines shared financial primitives.

Domains
    Implement financial and business behaviour.

Ledger Core
    Preserves authoritative financial truth.

Database adapters
    Provide verified financial persistence.

Security
    Establishes authoritative security decisions.

Contracts
    Defines interoperable communication.

XTASK
    Verifies repository-wide correctness.
```

### 128\. Final architectural objective

Vimbai Web shall become a complete browser-native financial application capable of operating across connected, disconnected, self-hosted, managed and federated environments.

It shall accommodate individuals using inexpensive mobile devices, accountants using ordinary laptops, companies using managed workstations and international organisations operating independently controlled infrastructure.

It shall remain extensible without requiring a separate financial engine for each browser, operating system, Book type or deployment environment.

Six platforms. One shared application architecture. One authoritative Rust financial engine. One financial truth.

The browser provides the operating environment. WebAssembly provides an execution target. Neither replaces Ledger Core or the existing authoritative financial architecture.
