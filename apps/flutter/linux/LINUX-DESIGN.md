Worked for 59s

### VIMBAI LINUX — COMPREHENSIVE SYSTEM DESIGN

### Native Linux desktop application host, platform integration, security, scalability, offline execution, resilience and distribution

| Attribute                    | Specification                                                      |
| ---------------------------- | ------------------------------------------------------------------ |
| Repository                   | Benwellonedge28/Vimbai                                             |
| Target directory             | Vimbai/apps/flutter/linux/                                         |
| Master design document       | LINUX-DESIGN.md                                                    |
| Normative specification      | LINUX-CONTRACT.md                                                  |
| Architectural classification | Native Linux platform host for Flutter                             |
| Target readiness             | D4                                                                 |
| Development strategy         | Expand the existing implementation                                 |
| Native build system          | CMake                                                              |
| Financial engine             | Existing authoritative safe-Rust components                        |
| Operating model              | Offline-first, privacy-first, self-hosted, connected and federated |
| Inspected commit             | c006b62ddb3601084c0237ea63edb10f29c8c283                           |

### PART I — EXISTING REPOSITORY INSPECTION

### 1\. Verified repository baseline

I accessed the actual Vimbai repository through the Repository Manager and retrieved the complete recursive directory inventory of [`apps/flutter/linux/`](https://github.com/Benwellonedge28/Vimbai/tree/c006b62ddb3601084c0237ea63edb10f29c8c283/apps/flutter/linux?utm_source=chatgpt.com).

The existing directory contains 10 files and two subdirectories, including the native application runner, CMake build configuration and generated Flutter plugin integration.

### 1.1 Existing directory structure

```text
Vimbai/apps/flutter/linux/
├── .gitignore
├── CMakeLists.txt
├── flutter/
│   ├── CMakeLists.txt
│   ├── generated_plugin_registrant.cc
│   ├── generated_plugin_registrant.h
│   └── generated_plugins.cmake
└── runner/
    ├── CMakeLists.txt
    ├── main.cc
    ├── my_application.cc
    └── my_application.h
```

### 1.2 Architectural classification

The existing Linux directory is not a Rust crate. It is the native Linux desktop host of Vimbai's Flutter application.

Its expansion shall provide Linux-specific capabilities without introducing a separate financial engine, accounting implementation, ledger, security authority or financial database.

The existing native C++ runner shall remain a thin platform integration layer. Financial and business processing shall continue to reside in the authoritative Rust architecture.

### 2\. Existing implementation — complete source inspection

I have now read all ten files in the existing Linux directory at the pinned commit.

### 2.1 Existing build configuration

The root `CMakeLists.txt` establishes the following:

| Configuration                 | Verified repository value       |
| ----------------------------- | ------------------------------- |
| Minimum root CMake version    | 3.13                            |
| Project language              | C++                             |
| C++ language standard         | C++14                           |
| Executable name               | vimbai_mobile_client            |
| Application identifier        | com.vimbai.vimbai_mobile_client |
| Native desktop toolkit        | GTK 3                           |
| Supporting libraries          | GLib and GIO                    |
| Build configurations          | Debug, Profile, Release         |
| Compiler warnings             | -Wall -Werror                   |
| Non-debug optimisation        | -O3                             |
| Installed library search path | $ORIGIN/lib                     |
| Cross-compilation             | Flutter-provided target sysroot |
| Default installation          | Relocatable application bundle  |
| Native assets                 | Flutter package build hooks     |
| Flutter engine library        | libflutter_linux_gtk.so         |
| AOT application library       | libapp.so                       |

The existing build architecture already supports packaging native libraries and Flutter assets. This foundation shall be expanded rather than replaced.

### 2.2 Existing application entry point

The current `runner/main.cc` contains:

```cpp
#include "my_application.h"

int main(int argc, char** argv) {
  g_autoptr(MyApplication) app = my_application_new();
  return g_application_run(G_APPLICATION(app), argc, argv);
}
```

This is an appropriate minimal application entry point.

It shall remain small and delegate platform responsibilities to specialised components.

### 2.3 Existing application host

The existing `runner/my_application.cc` implements:

* GTK application activation.

* Native window creation.

* Flutter Dart project initialisation.

* Command-line argument forwarding.

* Flutter view creation.

* First-frame window presentation.

* Generated Flutter plugin registration.

* Keyboard focus.

* Application startup and shutdown callbacks.

* GObject resource disposal.

The existing window defaults are:

```cpp
gtk_window_set_default_size(window, 1280, 720);
gtk_window_set_title(window, "vimbai_mobile_client");
```

The Flutter view background is currently configured as black.

These are presentation defaults, not financial or application capacity restrictions.

The expanded architecture should support adaptive window sizing, user preferences and production branding.

### 2.4 Existing multiple-instance behaviour

An important finding is the following existing application configuration:

```cpp
return MY_APPLICATION(g_object_new(
    my_application_get_type(),
    "application-id", APPLICATION_ID,
    "flags", G_APPLICATION_NON_UNIQUE,
    nullptr));
```

Vimbai currently uses `G_APPLICATION_NON_UNIQUE`.

Consequently, the application does not enforce the normal unique GApplication instance behaviour.

This does not prove that concurrent financial database access is unsafe. However, the relationship between multiple application processes and the authoritative Rust runtime must be verified before production deployment.

The architecture must support safe concurrency without assuming that only one Vimbai process will ever exist.

### 2.5 Existing Flutter plugins

The generated plugin registrant contains two native plugins.

| Existing plugin     | Responsibility         |
| ------------------- | ---------------------- |
| file_selector_linux | Native file selection  |
| record_linux        | Native audio recording |

The generated CMake configuration additionally declares:

```cmake
list(APPEND FLUTTER_FFI_PLUGIN_LIST
  jni
)
```

This is an existing FFI plugin dependency. Its presence does not establish that the Vimbai Rust financial engine is integrated.

The Linux expansion must reuse the existing file selection and audio recording integrations rather than create unnecessary competing implementations.

### 2.6 Existing Flutter build integration

The existing `flutter/CMakeLists.txt`:

* Imports generated Flutter configuration.

* Links GTK, GLib and GIO.

* Exposes Flutter Linux headers.

* Links the Flutter engine library.

* Runs Flutter's `tool_backend.sh`.

* Establishes the `flutter_assemble` target.

* Supplies ICU data and AOT library locations.

The file explicitly identifies itself as Flutter-managed build configuration.

It shall not become a manually maintained Vimbai-specific build subsystem.

### 2.7 Existing installation mechanism

The root CMake configuration packages the application into a relocatable bundle resembling:

```text
bundle/
├── vimbai_mobile_client
├── lib/
│   ├── libflutter_linux_gtk.so
│   ├── libapp.so
│   ├── Plugin libraries
│   └── Native assets
└── data/
    ├── icudtl.dat
    └── flutter_assets/
```

The build currently removes the previous build bundle and replaces Flutter assets during installation.

The expanded design must preserve clean build staging while preventing installation or cleanup operations from deleting user financial data or unintended directories.

### 3\. Repository findings

| ID         | Verified finding                                                           | Priority  |
| ---------- | -------------------------------------------------------------------------- | --------- |
| LINUX-F001 | Existing GTK 3 Flutter application host                                    | Preserve  |
| LINUX-F002 | Minimal native C++ entry point                                             | Preserve  |
| LINUX-F003 | C++14 compilation baseline                                                 | Review    |
| LINUX-F004 | Non-unique application instance configuration                              | Critical  |
| LINUX-F005 | No custom Rust financial engine integration in the inspected native runner | Critical  |
| LINUX-F006 | Existing native asset packaging mechanism                                  | Preserve  |
| LINUX-F007 | Existing file selection plugin                                             | Reuse     |
| LINUX-F008 | Existing audio recording plugin                                            | Reuse     |
| LINUX-F009 | Existing jni FFI plugin declaration                                        | Reconcile |
| LINUX-F010 | Startup callback contains no custom startup coordination                   | High      |
| LINUX-F011 | Shutdown callback contains no custom shutdown coordination                 | High      |
| LINUX-F012 | No dedicated native testing directory                                      | High      |
| LINUX-F013 | No dedicated Linux security integration                                    | High      |
| LINUX-F014 | No dedicated Secret Service integration in this directory                  | High      |
| LINUX-F015 | No dedicated Linux session recovery integration                            | High      |
| LINUX-F016 | No dedicated Linux resource management                                     | High      |
| LINUX-F017 | No dedicated Linux power management                                        | Medium    |
| LINUX-F018 | No dedicated desktop portal integration                                    | High      |
| LINUX-F019 | No dedicated desktop entry file                                            | High      |
| LINUX-F020 | No dedicated Linux application metadata file                               | High      |
| LINUX-F021 | No dedicated distribution package definitions                              | High      |
| LINUX-F022 | No dedicated Linux application sandbox policy                              | High      |
| LINUX-F023 | No dedicated Linux release verification                                    | High      |
| LINUX-F024 | No dedicated Linux performance benchmarks                                  | High      |
| LINUX-F025 | No dedicated Linux architecture documentation                              | High      |
| LINUX-F026 | Fixed initial window dimensions                                            | Medium    |
| LINUX-F027 | Mobile-oriented executable and window naming                               | Review    |
| LINUX-F028 | Generated Flutter configuration must remain authoritative                  | Preserve  |
| LINUX-F029 | Installation cleanup boundaries require verification                       | High      |
| LINUX-F030 | Complete runtime and Flutter dependency reconciliation required            | Critical  |

These findings describe the inspected Linux directory. Equivalent functionality may already exist elsewhere in the repository.

### PART II — PURPOSE AND ARCHITECTURAL BOUNDARIES

### 4\. Fundamental purpose

The Linux application host shall provide a secure, resilient, scalable, resource-efficient and interoperable desktop execution environment for Vimbai.

It shall support the following target environments:

* Personal computers and laptops.

* Low-resource Linux devices.

* ARM-based computers.

* Enterprise workstations.

* Government and institutional workstations.

* Shared computers with isolated user sessions.

* Offline financial environments.

* Self-hosted installations.

* Distributed organisations.

* Federated financial environments.

* Virtual machines and supported virtual desktops.

* Touch-enabled Linux computers.

* Multi-monitor workstations.

The Linux host shall remain independent of any particular Book type, organisation size, financial jurisdiction or accounting standard.

### 5\. Target architecture

### Vimbai Flutter application

User interface, navigation and application workflows

### Linux native application host

GTK application hosting

Wayland and X11

Desktop portals

Secret Service

Process lifecycle

Native library integration

Protected storage

Device integration

D-Bus integration

Resource management

Desktop notifications

Application distribution

### Existing Rust interoperability boundary

Versioned commands, queries, responses and events

Local Runtime

Ledger Core

Accounting and domains

Security and identity

Database adapters

Synchronisation and events

### 6\. Responsibility and non-duplication matrix

| Component                | Authoritative responsibility         | Linux host responsibility                 |
| ------------------------ | ------------------------------------ | ----------------------------------------- |
| Flutter lib/             | Application presentation             | Native desktop integration                |
| ledger_core              | Authoritative financial recording    | Invoke approved interfaces                |
| Ledger Services          | Ledger operations                    | Transport requests and results            |
| Accounting               | Accounting principles and processing | Present authoritative results             |
| Common Money             | Exact monetary arithmetic            | Preserve exact representations            |
| Common Currency          | Currency definitions                 | Regional presentation integration         |
| Common Calendar          | Financial calendar semantics         | Supply operating-system information       |
| Runtime                  | Execution coordination               | Supply process and resource signals       |
| Local Runtime            | Local financial execution            | Native engine hosting                     |
| Database adapters        | Durable persistence                  | Supply approved storage locations         |
| Security                 | Security policies                    | Linux-specific security capabilities      |
| Identity                 | Identity authority                   | Native authentication evidence            |
| RBAC                     | Role-based authorisation             | Consume decisions                         |
| ABAC                     | Attribute-based authorisation        | Supply permitted evidence                 |
| Cryptographic components | Cryptographic policy and operations  | Linux hardware and credential integration |
| Synchronisation          | Replication and reconciliation       | Connectivity and scheduling integration   |
| Events                   | Authoritative event processing       | Native event delivery                     |
| Multimodal               | Recognition and interpretation       | Native capture and device access          |
| Documents                | Document processing                  | Native file access                        |
| Intelligence             | Financial intelligence               | Device capability integration             |
| Notifications            | Notification policies                | Desktop notification delivery             |
| Monetization             | Commercial policies and entitlements | Applicable distribution integration       |
| Contracts                | Interoperable interfaces             | Implement platform-facing contracts       |
| Catalog                  | Capability discovery                 | Consume capability metadata               |
| Infrastructure           | Server deployment                    | Desktop application packaging             |
| XTASK                    | Repository-wide verification         | Linux conformance integration             |

### PART III — COMPLETE EXPANDED DIRECTORY STRUCTURE

### 7\. Master Linux directory

```text
Vimbai/apps/flutter/linux/
├── .gitignore
├── CMakeLists.txt
├── README.md
├── AGENTS.md
├── LINUX-DESIGN.md
├── LINUX-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── AUTHORITY-MATRIX.md
├── SECURITY.md
├── PRIVACY.md
├── COMPATIBILITY.md
├── BUILD.md
├── RELEASE.md
├── VERIFICATION.md
├── CHANGELOG.md
├── IMPLEMENTATION-STATUS.md
│
├── flutter/
├── runner/
├── cmake/
├── native/
├── configuration/
├── resources/
├── desktop/
├── packaging/
├── distribution/
├── compatibility/
├── security/
├── privacy/
├── performance/
├── verification/
├── evidence/
├── tests/
├── benchmarks/
├── fixtures/
├── tooling/
└── docs/
```

All existing source files shall be preserved or migrated through an explicitly verified refactoring process.

New directories shall be introduced according to actual responsibilities, not simply to increase the number of files.

### 8\. Expanded native runner

```text
runner/
├── CMakeLists.txt
├── main.cc
├── my_application.cc
├── my_application.h
├── README.md
├── RUNNER-DESIGN.md
├── RUNNER-CONTRACT.md
│
├── foundation/
├── bootstrap/
├── lifecycle/
├── process/
├── sessions/
├── windows/
├── display/
├── engine/
├── bridge/
├── execution/
├── background/
├── ipc/
├── portals/
├── security/
├── identity/
├── privacy/
├── permissions/
├── storage/
├── connectivity/
├── offline/
├── synchronisation/
├── notifications/
├── capture/
├── documents/
├── sharing/
├── printing/
├── links/
├── accessibility/
├── localisation/
├── input/
├── devices/
├── peripherals/
├── power/
├── resources/
├── enterprise/
├── recovery/
├── updates/
├── diagnostics/
└── compatibility/
```

The native runner shall remain thin. Where an existing Flutter plugin or Rust component already satisfies a requirement, the corresponding native directory may contain only the necessary integration or documentation.

### PART IV — FOUNDATION AND BOOTSTRAP

### 9\. Platform foundation

The following source structures are relative to `runner/` unless otherwise specified.

```text
foundation/
├── CMakeLists.txt
├── platform_context.h
├── platform_result.h
├── platform_error.h
├── platform_capabilities.h
├── platform_configuration.h
├── platform_clock.cc
├── platform_clock.h
├── identifiers/
│   ├── installation_reference.h
│   ├── process_reference.h
│   └── invocation_reference.h
├── memory/
│   ├── gobject_reference.h
│   ├── resource_handle.h
│   └── scoped_cleanup.h
├── contracts/
│   ├── platform_contract_version.h
│   └── capability_contract.h
└── validation/
    ├── platform_boundary_validation.cc
    └── platform_boundary_validation.h
```

### Responsibilities

The foundation shall provide Linux-specific integration primitives, native resource ownership and platform error handling.

It shall not introduce competing definitions of Money, currency, Book identity, financial instruments, transactions or accounting periods.

### 10\. Bootstrap

```text
bootstrap/
├── bootstrap_coordinator.cc
├── bootstrap_coordinator.h
├── bootstrap_state.h
├── bootstrap_result.h
├── configuration/
│   ├── configuration_loader.cc
│   └── configuration_loader.h
├── environment/
│   ├── environment_discovery.cc
│   ├── environment_discovery.h
│   ├── desktop_environment.h
│   └── runtime_environment.h
├── engine/
│   ├── engine_bootstrap.cc
│   └── engine_bootstrap.h
└── recovery/
    ├── interrupted_bootstrap.cc
    └── interrupted_bootstrap.h
```

### 10.1 Startup sequence

Linux application starts

Validate launch environment

Discover desktop and platform capabilities

Establish protected storage locations

Load compatible native engine

Restore authoritative runtime state

Initialise GTK and Flutter integration

Restore authorised application session

Application ready

The startup sequence shall not require an internet connection for capabilities authorised to operate offline.

Unavailable optional desktop services shall result in graceful capability degradation rather than unnecessary application failure.

### PART V — APPLICATION LIFECYCLE AND PROCESS MANAGEMENT

### 11\. Lifecycle

```text
lifecycle/
├── application_lifecycle.cc
├── application_lifecycle.h
├── lifecycle_coordinator.cc
├── lifecycle_coordinator.h
├── lifecycle_state.h
├── startup/
│   ├── startup_handler.cc
│   └── startup_handler.h
├── shutdown/
│   ├── shutdown_handler.cc
│   ├── shutdown_handler.h
│   └── shutdown_result.h
├── suspend/
│   ├── suspend_handler.cc
│   └── suspend_handler.h
└── restoration/
    ├── application_restoration.cc
    └── application_restoration.h
```

The existing `my_application.cc` shall delegate startup, activation, shutdown and disposal responsibilities to specialised components.

The existing GTK and Flutter lifecycle ordering must be preserved.

Financial durability shall not depend on a successful shutdown callback.

### 12\. Process management

```text
process/
├── process_coordinator.cc
├── process_coordinator.h
├── process_context.h
├── process_capabilities.h
├── instances/
│   ├── instance_registry.cc
│   ├── instance_registry.h
│   ├── instance_identity.h
│   ├── instance_policy.h
│   └── instance_activation.cc
├── signals/
│   ├── signal_bridge.cc
│   ├── signal_bridge.h
│   └── termination_signal.h
├── isolation/
│   ├── process_isolation.cc
│   ├── process_isolation.h
│   └── user_context.h
└── recovery/
    ├── abandoned_instance.cc
    └── abandoned_instance.h
```

### 13\. Multiple-instance architecture

The existing `G_APPLICATION_NON_UNIQUE` behaviour must be explicitly reconciled.

Three supported execution models should be considered:

| Model                       | Description                                                                              |
| --------------------------- | ---------------------------------------------------------------------------------------- |
| Single application instance | One desktop process handles application activation                                       |
| Multiple windows            | Multiple windows share a coordinated application runtime                                 |
| Multiple processes          | Separate processes access authoritative services through approved concurrency boundaries |

Window A

Window B

Window C

### Coordinated runtime access

Authorisation, isolation and concurrency

### Authoritative financial persistence

The Linux host must not implement financial locking algorithms that compete with the database adapters or runtime.

An application-instance lock is not a substitute for database transaction isolation.

### 14\. Desktop sessions

```text
sessions/
├── session_coordinator.cc
├── session_coordinator.h
├── session_context.h
├── session_capabilities.h
├── login/
│   ├── login_session_bridge.cc
│   └── login_session_bridge.h
├── lock/
│   ├── session_lock_observer.cc
│   └── session_lock_observer.h
├── logout/
│   ├── session_logout_handler.cc
│   └── session_logout_handler.h
└── restoration/
    ├── session_restoration.cc
    └── session_restoration.h
```

Linux operating-system users and Vimbai identities are separate security concepts.

Being logged into a Linux desktop must not automatically grant access to every Vimbai Book.

### PART VI — WINDOWS, WAYLAND AND X11

### 15\. Window management

```text
windows/
├── window_coordinator.cc
├── window_coordinator.h
├── window_registry.cc
├── window_registry.h
├── window_context.h
├── creation/
│   ├── window_factory.cc
│   └── window_factory.h
├── state/
│   ├── window_state.h
│   ├── window_preferences.cc
│   └── window_restoration.cc
├── multi_window/
│   ├── multi_window_coordinator.cc
│   ├── multi_window_coordinator.h
│   └── window_isolation.h
├── presentation/
│   ├── window_title.cc
│   ├── window_decoration.cc
│   └── sensitive_window_policy.h
└── recovery/
    └── window_recovery.cc
```

Users should be able to work with multiple authorised Books, reports and documents without compromising Book isolation.

The current default window size of 1280 × 720 shall become a configurable initial preference rather than a universal desktop requirement.

### 16\. Display integration

```text
display/
├── display_coordinator.cc
├── display_coordinator.h
├── display_capabilities.h
├── backends/
│   ├── display_backend.h
│   ├── wayland/
│   │   ├── wayland_capabilities.cc
│   │   └── wayland_capabilities.h
│   └── x11/
│       ├── x11_capabilities.cc
│       └── x11_capabilities.h
├── monitors/
│   ├── monitor_discovery.cc
│   ├── monitor_configuration.h
│   └── monitor_change_observer.cc
├── scaling/
│   ├── display_scale.cc
│   ├── fractional_scaling.cc
│   └── high_dpi_capabilities.h
└── appearance/
    ├── system_theme.cc
    ├── system_theme.h
    └── contrast_preferences.cc
```

### 16.1 Display compatibility

| Environment        | Target support                                        |
| ------------------ | ----------------------------------------------------- |
| Wayland            | Native supported Flutter/GTK operation                |
| X11                | Compatible fallback and existing desktop environments |
| Multiple monitors  | Adaptive window placement                             |
| High-DPI monitors  | Correct scaling                                       |
| Fractional scaling | Where supported by the compositor and toolkit         |
| Touch displays     | Applicable input integration                          |
| Remote desktops    | Capability-dependent operation                        |
| Virtual machines   | Supported rendering fallback                          |

The Linux host shall use GTK/GDK abstractions wherever possible rather than implement independent Wayland and X11 window systems.

### 16.2 GTK evolution

GTK 3 is the verified existing toolkit.

A migration to GTK 4 shall only occur when supported by the Flutter Linux embedding architecture and justified by compatibility or maintenance requirements.

### PART VII — NATIVE RUST ENGINE INTEGRATION

### 17\. Engine hosting

```text
engine/
├── native_engine_host.cc
├── native_engine_host.h
├── native_engine_state.h
├── native_engine_capabilities.h
├── loading/
│   ├── native_library_loader.cc
│   ├── native_library_loader.h
│   ├── library_location.cc
│   └── library_integrity.cc
├── lifecycle/
│   ├── engine_initialisation.cc
│   ├── engine_attachment.cc
│   ├── engine_detachment.cc
│   └── engine_shutdown.cc
├── compatibility/
│   ├── engine_version.h
│   ├── abi_compatibility.cc
│   └── contract_compatibility.cc
├── invocation/
│   ├── engine_invocation.cc
│   ├── engine_invocation.h
│   ├── engine_response.h
│   └── invocation_reference.h
└── recovery/
    ├── engine_failure.h
    └── engine_recovery.cc
```

The Linux host shall integrate the existing Rust local runtime through the repository's approved FFI architecture.

The actual Rust crate, exported symbols and native library names must be verified before implementing this integration.

If Dart already invokes the authoritative Rust engine directly, the native runner should not introduce a redundant C++ invocation layer.

### 18\. Native packaging

```text
native/
├── README.md
├── NATIVE-INTEGRATION-DESIGN.md
├── NATIVE-INTEGRATION-CONTRACT.md
├── engine-reference.md
├── abi/
│   ├── supported-targets.toml
│   ├── exported-symbols.md
│   ├── memory-ownership.md
│   └── compatibility.md
├── build/
│   ├── cargo-integration.md
│   ├── cross-compilation.md
│   └── toolchain-reference.md
├── headers/
│   └── README.md
├── libraries/
│   └── README.md
├── packaging/
│   ├── shared-library-packaging.md
│   ├── static-linking.md
│   ├── native-artifact.schema.json
│   └── library-integrity.md
└── verification/
    ├── abi-conformance.md
    ├── symbol-verification.md
    └── dependency-verification.md
```

### 18.1 Target processor architectures

| Architecture        | Proposed Rust target                              | Support status     |
| ------------------- | ------------------------------------------------- | ------------------ |
| x86-64              | x86_64-unknown-linux-gnu                          | Primary candidate  |
| ARM64               | aarch64-unknown-linux-gnu                         | Primary candidate  |
| ARM32               | armv7-unknown-linux-gnueabihf                     | Conditional        |
| RISC-V 64           | riscv64gc-unknown-linux-gnu                       | Future conditional |
| Other architectures | Compatible target discovered through build matrix | Conditional        |

Rust target availability alone does not establish that the complete Flutter desktop application supports an architecture.

Flutter engine availability, native plugin compatibility, system libraries and physical-device verification shall determine supported releases.

### 19\. Native interoperability safety

The approved native boundary shall establish explicit memory ownership, compatible data layouts, thread-safety requirements, error propagation, cancellation semantics, callback lifetimes and panic containment.

No Rust panic or C++ exception shall unwind across an incompatible language boundary.

Financial values shall never be converted to binary floating-point merely to cross the native interface.

The authoritative monetary representation shall be preserved.

### PART VIII — FLUTTER PLATFORM BRIDGE

### 20\. Bridge architecture

```text
bridge/
├── bridge_coordinator.cc
├── bridge_coordinator.h
├── bridge_registration.cc
├── bridge_capabilities.h
├── channels/
│   ├── channel_registry.cc
│   ├── method_channel_handler.cc
│   ├── event_channel_handler.cc
│   └── channel_lifecycle.h
├── requests/
│   ├── request_decoder.cc
│   ├── request_validation.cc
│   └── request_dispatch.cc
├── responses/
│   ├── response_encoder.cc
│   ├── response_delivery.cc
│   └── error_mapping.cc
├── events/
│   ├── native_event_bridge.cc
│   └── event_subscription.cc
└── compatibility/
    ├── bridge_version.h
    └── bridge_negotiation.cc
```

The existing generated plugin registration shall remain authoritative.

Custom platform channels should primarily expose Linux-specific capabilities not already supplied by existing plugins.

### 21\. Flutter-managed files

```text
flutter/
├── CMakeLists.txt
├── generated_plugin_registrant.cc
├── generated_plugin_registrant.h
├── generated_plugins.cmake
└── README.md
```

The generated files shall continue to be produced by Flutter tooling.

Vimbai-specific financial processing shall not be added to generated registrants or Flutter-managed CMake files.

### PART IX — CONCURRENCY AND EXECUTION

### 22\. Execution architecture

```text
execution/
├── platform_execution_coordinator.cc
├── platform_execution_coordinator.h
├── execution_context.h
├── dispatch/
│   ├── main_context_dispatcher.cc
│   ├── main_context_dispatcher.h
│   └── native_callback_dispatcher.cc
├── concurrency/
│   ├── thread_affinity.h
│   ├── task_ownership.h
│   └── concurrent_invocation_bridge.cc
├── cancellation/
│   ├── cancellation_bridge.cc
│   └── cancellation_result.h
└── isolation/
    ├── invocation_isolation.h
    └── window_context_isolation.h
```

| Execution category     | Responsibility                     |
| ---------------------- | ---------------------------------- |
| GTK interaction        | GTK main context                   |
| Flutter presentation   | Flutter engine                     |
| Native callbacks       | Approved platform dispatcher       |
| Financial processing   | Rust runtime                       |
| Database concurrency   | Database adapters                  |
| Document streaming     | Approved asynchronous execution    |
| Background work        | Runtime and platform integration   |
| Organisation isolation | Authoritative security and runtime |

The Linux host shall not create a competing distributed scheduler or financial task execution engine.

### 23\. Background execution

```text
background/
├── background_coordinator.cc
├── background_coordinator.h
├── background_capabilities.h
├── scheduling/
│   ├── background_execution_bridge.cc
│   ├── deferred_work_signal.cc
│   └── background_cancellation.cc
├── services/
│   ├── user_service_capabilities.cc
│   ├── systemd_user_bridge.cc
│   └── service_lifecycle.h
├── inhibitors/
│   ├── suspend_inhibitor.cc
│   └── shutdown_inhibitor.cc
└── recovery/
    ├── interrupted_background_work.cc
    └── background_work_restoration.cc
```

Linux may permit longer-running background operations than mobile operating systems.

However, the application shall not assume that a desktop session, user service or process will remain continuously available.

Optional systemd user services may be supported when explicitly enabled. Systemd shall not become a mandatory dependency for all Linux installations.

### PART X — IPC AND DESKTOP PORTALS

### 24\. Inter-process communication

```text
ipc/
├── ipc_coordinator.cc
├── ipc_coordinator.h
├── ipc_capabilities.h
├── dbus/
│   ├── dbus_connection.cc
│   ├── dbus_connection.h
│   ├── dbus_service_discovery.cc
│   ├── dbus_request.cc
│   └── dbus_response.h
├── unix/
│   ├── unix_socket_capabilities.h
│   ├── peer_identity.cc
│   └── local_connection_context.h
├── activation/
│   ├── application_activation.cc
│   └── activation_request.h
└── security/
    ├── ipc_request_validation.cc
    ├── peer_authorisation_bridge.cc
    └── ipc_resource_policy.h
```

The Linux host may integrate with D-Bus and approved local runtime interfaces.

It shall not expose an unauthenticated financial command service over the desktop session bus.

Unix peer credentials may provide security evidence but shall not independently establish Vimbai financial authorisation.

### 25\. Desktop portals

```text
portals/
├── portal_coordinator.cc
├── portal_coordinator.h
├── portal_capabilities.h
├── discovery/
│   ├── portal_discovery.cc
│   └── portal_version.cc
├── files/
│   ├── file_chooser_bridge.cc
│   └── document_portal_bridge.cc
├── notifications/
│   └── notification_portal_bridge.cc
├── settings/
│   └── settings_portal_bridge.cc
├── printing/
│   └── print_portal_bridge.cc
├── capture/
│   ├── camera_portal_bridge.cc
│   └── screencast_portal_bridge.cc
├── background/
│   └── background_portal_bridge.cc
└── recovery/
    ├── portal_unavailable.cc
    └── portal_request_cancelled.cc
```

XDG Desktop Portal integration shall be preferred where appropriate, especially for sandboxed Linux installations.

Existing Flutter plugins shall be reused when they already provide suitable portal integration.

### PART XI — SECURITY AND ZERO TRUST

### 26\. Linux security architecture

```text
security/
├── linux_security_coordinator.cc
├── linux_security_coordinator.h
├── security_capabilities.h
├── security_status.h
├── credentials/
│   ├── credential_provider.h
│   ├── protected_credential_store.cc
│   ├── credential_reference.h
│   └── credential_invalidation.cc
├── secret_service/
│   ├── secret_service_provider.cc
│   ├── secret_service_provider.h
│   ├── secret_collection.cc
│   ├── secret_item_reference.h
│   └── secret_service_availability.cc
├── hardware/
│   ├── hardware_security_capabilities.h
│   ├── tpm/
│   │   ├── tpm_provider_bridge.cc
│   │   └── tpm_key_reference.h
│   ├── fido/
│   │   ├── fido_provider_bridge.cc
│   │   └── authentication_evidence.h
│   └── pkcs11/
│       ├── token_provider_bridge.cc
│       └── token_reference.h
├── authentication/
│   ├── native_authentication_bridge.cc
│   ├── authentication_result.h
│   └── authentication_availability.cc
├── filesystem/
│   ├── file_permission_policy.cc
│   ├── secure_file_creation.cc
│   └── filesystem_security_status.h
├── isolation/
│   ├── sandbox_capabilities.cc
│   ├── process_security_context.h
│   └── privilege_boundary.cc
├── integrity/
│   ├── application_integrity.cc
│   ├── native_library_integrity.cc
│   └── installation_evidence.h
├── transport/
│   ├── certificate_trust_bridge.cc
│   ├── transport_security_status.h
│   └── trust_configuration.cc
└── verification/
    ├── security_self_check.cc
    └── security_diagnostics.cc
```

### 27\. Credential storage

Linux does not provide a single universally available hardware-backed credential store across every distribution.

The host shall discover supported credential providers and use approved alternatives according to authoritative policy.

| Provider                               | Intended responsibility                    |
| -------------------------------------- | ------------------------------------------ |
| Secret Service                         | Protected desktop credential storage       |
| GNOME Keyring                          | Compatible Secret Service provider         |
| KWallet                                | Compatible integration where supported     |
| TPM 2.0                                | Approved hardware-protected key operations |
| FIDO2 security keys                    | Supported authentication evidence          |
| PKCS#11 devices                        | Approved cryptographic token integration   |
| Existing encrypted credential provider | Policy-approved fallback                   |

A missing desktop keyring must not result in plaintext credential storage.

The host shall enter a restricted state or use an approved secure fallback.

### 28\. Linux hardware security

The architecture shall support optional hardware-protected key operations where compatible with the authoritative security system.

TPM-backed keys, hardware security tokens and platform authentication capabilities shall not be mandatory for all devices.

Cryptographic algorithms, key lifecycle policy and financial signature authority shall remain in the approved security and cryptographic components.

### 29\. Privilege management

Vimbai shall operate as an ordinary Linux user.

The desktop application must not require root privileges for routine financial operations.

Installation through a system package manager may require administrative authorisation, but that shall not elevate the running financial application.

The application shall not install setuid executables or privileged background services without a separately justified security design.

### 30\. Application sandboxing

```text
security/sandbox/
├── sandbox_policy.h
├── sandbox_detection.cc
├── flatpak_context.cc
├── snap_context.cc
├── restricted_filesystem_context.cc
└── sandbox_capability_bridge.cc
```

Sandboxed and non-sandboxed distributions shall preserve the same authoritative financial guarantees.

Optional Linux isolation mechanisms may include Flatpak sandboxing, AppArmor, SELinux, seccomp and Landlock where supported and justified.

The architecture shall not promise universal protection from a compromised kernel or privileged operating-system administrator.

### PART XII — IDENTITY, PRIVACY AND PERMISSIONS

### 31\. Identity

```text
identity/
├── device_identity_bridge.cc
├── installation_identity_bridge.cc
├── identity_evidence_bridge.cc
├── authentication/
│   ├── authentication_request.h
│   ├── authentication_response.h
│   └── authentication_session_bridge.cc
├── sessions/
│   ├── session_lifecycle_bridge.cc
│   ├── session_invalidation.cc
│   └── desktop_lock_signal.cc
└── recovery/
    ├── device_reenrolment.cc
    └── identity_recovery_bridge.cc
```

Linux account identifiers, machine identifiers and desktop session identifiers must not be treated as globally authoritative financial identities.

### 32\. Privacy

```text
privacy/
├── privacy_coordinator.cc
├── privacy_coordinator.h
├── data_disclosure_policy.h
├── presentation/
│   ├── sensitive_window_protection.cc
│   ├── clipboard_policy.cc
│   └── notification_redaction.cc
├── consent/
│   ├── consent_reference.h
│   └── permission_disclosure.cc
├── diagnostics/
│   ├── diagnostic_redaction.cc
│   └── diagnostic_consent.cc
└── deletion/
    ├── local_data_deletion_bridge.cc
    └── temporary_data_cleanup.cc
```

Linux desktop environments differ in their ability to protect application windows from screenshots, recording and other applications.

Wayland generally provides stronger client isolation than traditional X11, but neither shall be represented as an absolute confidentiality guarantee.

### 33\. Permission management

```text
permissions/
├── permission_coordinator.cc
├── permission_registry.h
├── permission_request.h
├── permission_result.h
├── capabilities/
│   ├── camera_permission.cc
│   ├── microphone_permission.cc
│   ├── filesystem_permission.cc
│   ├── notification_permission.cc
│   └── peripheral_permission.cc
└── recovery/
    ├── permission_denied.cc
    └── permission_revoked.cc
```

Permissions shall reflect the actual distribution, desktop portal and operating-system capabilities.

Vimbai shall not request unrestricted filesystem, microphone, camera or peripheral access merely because a platform permits it.

### PART XIII — STORAGE AND FILESYSTEM INTEGRATION

### 34\. Storage architecture

```text
storage/
├── linux_storage_coordinator.cc
├── linux_storage_coordinator.h
├── storage_capabilities.h
├── storage_status.h
├── paths/
│   ├── xdg_paths.cc
│   ├── xdg_paths.h
│   ├── application_data_paths.cc
│   ├── configuration_paths.cc
│   ├── cache_paths.cc
│   ├── state_paths.cc
│   └── runtime_paths.cc
├── filesystem/
│   ├── filesystem_capabilities.cc
│   ├── filesystem_identity.h
│   ├── filesystem_permissions.cc
│   └── filesystem_constraints.cc
├── protection/
│   ├── protected_storage_bridge.cc
│   ├── secure_directory_creation.cc
│   ├── symlink_policy.cc
│   └── file_access_validation.cc
├── capacity/
│   ├── available_storage.cc
│   ├── storage_pressure.cc
│   └── storage_constraint_bridge.cc
├── removable/
│   ├── removable_storage_discovery.cc
│   ├── removable_storage_policy.h
│   └── storage_disconnect_signal.cc
├── backup/
│   ├── backup_location_bridge.cc
│   ├── backup_eligibility.h
│   └── restore_detection.cc
├── cleanup/
│   ├── temporary_file_cleanup.cc
│   └── reconstructable_cache_cleanup.cc
└── recovery/
    ├── storage_unavailable.cc
    ├── interrupted_file_operation.cc
    └── storage_recovery_bridge.cc
```

### 35\. XDG Base Directory integration

The application shall respect the Linux XDG Base Directory conventions.

| Location        | Responsibility                                 |
| --------------- | ---------------------------------------------- |
| XDG_DATA_HOME   | Approved persistent application data           |
| XDG_CONFIG_HOME | User-specific configuration                    |
| XDG_CACHE_HOME  | Reconstructable caches                         |
| XDG_STATE_HOME  | Persistent non-authoritative application state |
| XDG_RUNTIME_DIR | Temporary session-scoped runtime resources     |

The existing authoritative storage configuration shall determine the actual financial database locations.

Paths shall not be hardcoded to a particular Linux username, home directory or distribution.

### 36\. Filesystem compatibility

| Filesystem            | Target consideration                                  |
| --------------------- | ----------------------------------------------------- |
| ext4                  | Standard local storage                                |
| XFS                   | Standard local storage                                |
| Btrfs                 | Local storage with applicable snapshot considerations |
| F2FS                  | Compatible flash-oriented storage                     |
| ZFS                   | Conditional verified storage                          |
| Network filesystems   | Require explicit database compatibility verification  |
| Removable storage     | Controlled use and disconnect recovery                |
| Read-only filesystems | Explicit restricted capability handling               |

Filesystem availability does not establish database durability.

The authoritative database adapters must determine whether a storage environment satisfies locking, atomicity and durability requirements.

### 37\. Storage authority

The Linux host shall not directly modify authoritative financial database records.

It shall provide approved storage locations, filesystem capability evidence, access protection and operating-system resource signals.

Encryption of financial data, database migrations, financial backup consistency and authoritative restoration remain outside this host.

### PART XIV — CONNECTIVITY, OFFLINE AND SELF-HOSTING

### 38\. Connectivity

```text
connectivity/
├── connectivity_bridge.cc
├── connectivity_bridge.h
├── network_state.h
├── network_capabilities.h
├── discovery/
│   ├── gio_network_monitor.cc
│   ├── network_manager_bridge.cc
│   └── network_change_observer.cc
├── constraints/
│   ├── metered_connection.cc
│   ├── constrained_network.cc
│   └── network_availability.cc
├── local_network/
│   ├── local_network_capabilities.h
│   └── service_discovery_bridge.cc
├── trust/
│   ├── system_trust_store.cc
│   ├── private_ca_configuration.cc
│   └── connection_security_context.h
└── recovery/
    ├── connectivity_loss.cc
    └── connectivity_restoration.cc
```

NetworkManager integration shall be optional. Linux distributions using other network management systems must remain supported where compatible.

### 39\. Self-hosting

The Linux host shall support authorised connections to self-hosted Vimbai installations without requiring a centrally operated Vimbai server.

| Connection environment        | Required behaviour                    |
| ----------------------------- | ------------------------------------- |
| Completely offline            | Authorised local execution            |
| Local network                 | Approved secure connectivity          |
| Public internet               | Certificate-verified connections      |
| Private certificate authority | Explicit scoped trust                 |
| Enterprise VPN                | Compatible authorised connectivity    |
| Intermittent connectivity     | Safe interruption and recovery        |
| Metered network               | Configurable resource-aware transfers |

Certificate verification must not be disabled simply to make self-hosting easier.

### 40\. Offline integration

```text
offline/
├── offline_environment.h
├── offline_capability_bridge.cc
├── offline_availability.cc
├── local_execution_bridge.cc
├── deferred/
│   ├── deferred_execution_signal.cc
│   └── deferred_execution_status.h
└── restoration/
    ├── offline_startup.cc
    └── offline_recovery.cc
```

### 41\. Synchronisation integration

```text
synchronisation/
├── synchronisation_bridge.cc
├── synchronisation_scheduler.cc
├── synchronisation_status.h
├── triggers/
│   ├── connectivity_trigger.cc
│   ├── startup_trigger.cc
│   ├── background_trigger.cc
│   └── user_initiated_trigger.cc
├── constraints/
│   ├── network_constraints.h
│   ├── power_constraints.h
│   └── storage_constraints.h
└── recovery/
    ├── interrupted_synchronisation.cc
    └── synchronisation_resumption.cc
```

Replication, conflict resolution, financial reconciliation and distributed consistency shall remain the responsibility of the authoritative synchronisation architecture.

### PART XV — DESKTOP NOTIFICATIONS

### 42\. Notification integration

```text
notifications/
├── notification_coordinator.cc
├── notification_coordinator.h
├── notification_capabilities.h
├── providers/
│   ├── gio_notification_provider.cc
│   ├── freedesktop_notification_provider.cc
│   └── portal_notification_provider.cc
├── delivery/
│   ├── notification_delivery.cc
│   ├── notification_update.cc
│   └── notification_cancellation.cc
├── actions/
│   ├── notification_action_handler.cc
│   └── notification_action_validation.cc
├── privacy/
│   ├── notification_content_redaction.cc
│   └── notification_visibility_policy.h
└── recovery/
    └── notification_provider_unavailable.cc
```

Desktop notifications shall remain optional.

Sensitive financial information shall not be disclosed through notifications by default.

Notification actions shall not bypass authoritative financial authorisation.

### PART XVI — MULTIMODAL CAPTURE AND STREAMING

### 43\. Native capture

```text
capture/
├── capture_coordinator.cc
├── capture_coordinator.h
├── capture_capabilities.h
├── capture_result.h
├── camera/
│   ├── camera_provider_bridge.cc
│   ├── camera_discovery.cc
│   ├── camera_session.h
│   └── camera_interruption.cc
├── audio/
│   ├── recording_plugin_integration.md
│   ├── audio_capabilities.cc
│   ├── audio_device_observer.cc
│   └── audio_interruption.cc
├── video/
│   ├── video_capture_bridge.cc
│   └── video_stream_access.cc
├── scanner/
│   ├── scanner_provider_bridge.cc
│   ├── scanner_discovery.cc
│   └── scanned_document_access.cc
├── streams/
│   ├── capture_stream_reference.h
│   ├── capture_stream_bridge.cc
│   └── capture_stream_cancellation.cc
└── temporary/
    ├── capture_temporary_storage.cc
    └── capture_cleanup.cc
```

### 43.1 Linux capture technologies

| Technology                   | Potential integration               |
| ---------------------------- | ----------------------------------- |
| Existing record_linux plugin | Audio recording                     |
| PipeWire                     | Supported audio and video streams   |
| PulseAudio                   | Compatible audio environments       |
| ALSA                         | Supported lower-level audio devices |
| V4L2                         | Compatible camera devices           |
| SANE                         | Compatible document scanners        |
| XDG Desktop Portal           | Permission-mediated capture         |

These technologies are proposed integration candidates, not verified existing Vimbai dependencies.

### 44\. Multimodal authority

Camera

Audio

Scanner

### Linux capture integration

Device access, permissions and streaming

### Authoritative multimodal components

OCR, extraction, recognition and interpretation

### User review and financial processing

The Linux host shall not implement an independent OCR engine, accounting classification engine or financial intelligence system.

### PART XVII — DOCUMENTS, SHARING AND PRINTING

### 45\. Documents

```text
documents/
├── document_coordinator.cc
├── document_coordinator.h
├── document_metadata.h
├── selection/
│   ├── file_selector_integration.md
│   ├── document_selection_bridge.cc
│   └── document_access_reference.h
├── access/
│   ├── document_portal_access.cc
│   ├── document_permission.cc
│   └── document_access_validation.cc
├── streaming/
│   ├── document_input_stream.cc
│   ├── document_output_stream.cc
│   └── document_stream_cancellation.cc
├── drag_drop/
│   ├── document_drop_handler.cc
│   └── dropped_content_validation.cc
└── recovery/
    ├── document_unavailable.cc
    └── interrupted_document_access.cc
```

The existing `file_selector_linux` plugin shall be the first integration considered for document selection.

Large documents shall support streaming without requiring the entire file to be loaded into memory.

### 46\. Sharing

```text
sharing/
├── sharing_coordinator.cc
├── sharing_request.h
├── sharing_result.h
├── outgoing/
│   ├── export_document_bridge.cc
│   └── external_application_bridge.cc
├── incoming/
│   ├── incoming_document_handler.cc
│   └── incoming_content_validation.cc
└── cleanup/
    └── shared_content_cleanup.cc
```

Receiving or opening an external financial document must not automatically post transactions.

### 47\. Printing

```text
printing/
├── print_coordinator.cc
├── print_coordinator.h
├── print_request.h
├── print_result.h
├── providers/
│   ├── gtk_print_bridge.cc
│   ├── cups_bridge.cc
│   └── print_portal_bridge.cc
├── devices/
│   ├── printer_discovery.cc
│   └── printer_capabilities.h
└── recovery/
    ├── print_failure.cc
    └── interrupted_print.cc
```

The Linux host shall support approved printing facilities, including CUPS and desktop print portals where appropriate.

Financial reports and invoices shall be generated by their authoritative domains.

### PART XVIII — LINKS AND APPLICATION ACTIVATION

### 48\. External links

```text
links/
├── link_coordinator.cc
├── link_coordinator.h
├── link_validation.cc
├── uri_scheme_bridge.cc
├── activation/
│   ├── command_line_activation.cc
│   ├── desktop_activation.cc
│   └── document_activation.cc
├── routing/
│   ├── link_routing_bridge.cc
│   └── authentication_routing.cc
└── security/
    ├── untrusted_link_handling.cc
    └── link_scope_validation.cc
```

The current application forwards command-line arguments to Dart.

This mechanism shall be preserved but reconciled with secure input validation.

External URLs, command-line arguments, dropped files and desktop activation requests shall be treated as untrusted input.

Credentials must not be passed through command-line arguments.

### PART XIX — ACCESSIBILITY, LOCALISATION AND INPUT

### 49\. Accessibility

```text
accessibility/
├── accessibility_capabilities.h
├── accessibility_settings_bridge.cc
├── atspi_bridge.cc
├── screen_reader_capabilities.cc
├── reduced_motion_bridge.cc
├── contrast_settings_bridge.cc
├── keyboard_accessibility.cc
└── accessibility_diagnostics.cc
```

Vimbai shall integrate with applicable Linux accessibility technologies, including AT-SPI.

Flutter remains responsible for accessible application semantics.

### 50\. Localisation

```text
localisation/
├── locale_bridge.cc
├── locale_change_observer.cc
├── timezone_bridge.cc
├── regional_settings_bridge.cc
├── calendar_settings_bridge.cc
└── layout_direction_bridge.cc
```

Device localisation shall affect presentation, not authoritative financial truth.

A Linux system locale must not automatically determine a Book's currency, jurisdiction, financial calendar or accounting standard.

### 51\. Input

```text
input/
├── input_capabilities.h
├── keyboard/
│   ├── keyboard_bridge.cc
│   ├── keyboard_shortcuts.cc
│   └── keyboard_layout.cc
├── pointer/
│   ├── pointer_bridge.cc
│   └── pointer_capabilities.h
├── touch/
│   ├── touch_capabilities.cc
│   └── touch_input_bridge.cc
├── text/
│   ├── input_method_bridge.cc
│   ├── ibus_capabilities.cc
│   └── fcitx_capabilities.cc
└── clipboard/
    ├── clipboard_bridge.cc
    └── sensitive_clipboard_policy.cc
```

The application shall support keyboard-oriented workflows, international input methods, pointer interaction and compatible touch input.

### PART XX — DEVICES AND PERIPHERALS

### 52\. Device capabilities

```text
devices/
├── device_capabilities.h
├── device_profile.h
├── hardware_discovery.cc
├── operating_system_discovery.cc
├── architecture/
│   ├── architecture_detection.cc
│   └── native_library_compatibility.cc
├── graphics/
│   ├── graphics_capabilities.cc
│   ├── rendering_environment.cc
│   └── rendering_fallback.cc
└── configuration/
    ├── device_configuration.cc
    └── configuration_change_observer.cc
```

### 53\. Peripheral integration

```text
peripherals/
├── peripheral_coordinator.cc
├── peripheral_coordinator.h
├── peripheral_capabilities.h
├── discovery/
│   ├── peripheral_discovery.cc
│   ├── udev_bridge.cc
│   └── device_change_observer.cc
├── barcode/
│   ├── barcode_scanner_bridge.cc
│   └── barcode_input_reference.h
├── weighing/
│   ├── weighing_device_bridge.cc
│   └── measurement_evidence.h
├── serial/
│   ├── serial_device_bridge.cc
│   └── serial_device_capabilities.h
├── printing/
│   ├── receipt_printer_bridge.cc
│   └── label_printer_bridge.cc
├── security_tokens/
│   ├── security_token_discovery.cc
│   └── token_connection_signal.cc
└── recovery/
    ├── peripheral_disconnected.cc
    └── peripheral_reconnection.cc
```

### 53.1 Potential peripheral capabilities

| Peripheral                | Intended application                   |
| ------------------------- | -------------------------------------- |
| Barcode scanner           | Product and document identification    |
| Receipt printer           | Authorised receipt printing            |
| Label printer             | Catalogue and inventory labels         |
| Document scanner          | Financial document capture             |
| Electronic weighing scale | Measurement evidence                   |
| Smart card reader         | Approved identity integration          |
| Hardware security key     | Authentication evidence                |
| External camera           | Multimodal capture                     |
| External storage          | Authorised import and export           |
| Serial device             | Approved industry-specific integration |

Peripheral drivers and device protocols shall be reused from existing system libraries or approved integration components.

The Linux host shall not implement independent inventory valuation, measurement conversion or financial transaction rules.

### PART XXI — POWER, PERFORMANCE AND RESOURCE MANAGEMENT

### 54\. Power management

```text
power/
├── power_coordinator.cc
├── power_coordinator.h
├── power_state.h
├── battery/
│   ├── battery_state.cc
│   ├── charging_state.cc
│   └── upower_bridge.cc
├── thermal/
│   ├── thermal_capabilities.cc
│   └── thermal_state.cc
├── suspend/
│   ├── suspend_observer.cc
│   ├── resume_observer.cc
│   └── logind_bridge.cc
├── scheduling/
│   ├── power_aware_work.cc
│   └── power_constraint_bridge.cc
└── recovery/
    └── power_restoration_signal.cc
```

### 55\. Resource management

```text
resources/
├── resource_coordinator.cc
├── resource_coordinator.h
├── resource_profile.h
├── memory/
│   ├── memory_capacity.cc
│   ├── memory_pressure_observer.cc
│   └── memory_constraint_bridge.cc
├── processing/
│   ├── processor_capacity.cc
│   ├── processor_constraints.cc
│   └── runtime_processing_signal.cc
├── storage/
│   ├── storage_pressure_observer.cc
│   └── storage_constraint_bridge.cc
├── graphics/
│   ├── graphics_resource_profile.cc
│   └── rendering_constraint_bridge.cc
├── containers/
│   ├── cgroup_capabilities.cc
│   └── resource_limit_discovery.cc
└── adaptation/
    ├── resource_profile_discovery.cc
    └── runtime_resource_signal.cc
```

### 55.1 Adaptive resource behaviour

| Condition                         | Required behaviour                                         |
| --------------------------------- | ---------------------------------------------------------- |
| Limited RAM                       | Reduce reconstructable caches                              |
| Low battery                       | Prioritise essential operations                            |
| Intermittent electricity          | Maintain interruption-safe execution                       |
| High thermal pressure             | Reduce optional intensive workloads                        |
| Storage exhaustion                | Refuse unsafe writes                                       |
| Metered connectivity              | Reduce discretionary transfers                             |
| Limited CPU                       | Adjust optional workload concurrency                       |
| Unavailable graphics acceleration | Use supported rendering alternatives                       |
| High-capacity workstation         | Allow authoritative runtime to utilise available resources |

Vimbai should scale according to actual available hardware rather than arbitrary fixed application limits.

The Linux host must not impose universal maximums on transactions, Books, organisations, users or accounts.

### PART XXII — ENTERPRISE AND SHARED WORKSTATIONS

### 56\. Enterprise integration

```text
enterprise/
├── enterprise_capabilities.h
├── managed_configuration_bridge.cc
├── managed_installation_context.h
├── configuration/
│   ├── enterprise_endpoint_configuration.cc
│   ├── enterprise_trust_configuration.cc
│   └── managed_restrictions.h
├── identity/
│   ├── enterprise_identity_evidence.cc
│   └── authentication_provider_bridge.cc
├── security/
│   ├── managed_credential_bridge.cc
│   ├── enterprise_policy_evidence.h
│   └── managed_data_boundary.h
└── workstations/
    ├── shared_workstation_policy.h
    ├── workstation_session_bridge.cc
    └── restricted_session_cleanup.cc
```

The architecture may integrate with approved enterprise identity environments, including LDAP or Kerberos-backed systems through the authoritative identity architecture.

It shall not become an independent directory service, identity provider or workstation management platform.

Enterprise administrators must not automatically receive financial access to unrelated personal Books.

### PART XXIII — RESILIENCE AND RECOVERY

### 57\. Recovery

```text
recovery/
├── linux_recovery_coordinator.cc
├── linux_recovery_coordinator.h
├── recovery_state.h
├── recovery_result.h
├── process/
│   ├── process_termination_recovery.cc
│   ├── interrupted_session_recovery.cc
│   └── abnormal_exit_detection.cc
├── engine/
│   ├── native_engine_recovery.cc
│   └── engine_availability_recovery.cc
├── storage/
│   ├── storage_recovery_bridge.cc
│   └── storage_availability_recovery.cc
├── operations/
│   ├── pending_operation_reference.h
│   ├── operation_outcome_resolution.cc
│   └── interrupted_operation_recovery.cc
├── power/
│   ├── unexpected_power_loss.cc
│   └── resume_recovery.cc
└── diagnostics/
    ├── recovery_evidence.h
    └── recovery_failure.h
```

### 58\. Financial operation recovery

User submits financial operation

Power failure, process crash or forced termination

Restore authoritative runtime

### Resolve authoritative operation outcome

Committed

Display existing result

Not committed

Authorised safe retry

Indeterminate

Reconcile outcome

A lost application response does not prove that a financial operation failed.

Only the authoritative engine determines whether the operation committed.

The host must preserve operation references and use the authoritative idempotency and recovery mechanisms.

### 59\. Failure isolation

| Failure                      | Required isolation                              |
| ---------------------------- | ----------------------------------------------- |
| Printer failure              | Printing capability                             |
| Audio device failure         | Audio capture                                   |
| Desktop portal failure       | Affected portal capability                      |
| Notification service failure | Notifications                                   |
| Optional keyring unavailable | Affected protected credentials                  |
| One window fails             | Affected presentation context where recoverable |
| One Book encounters an error | Authoritative Book-specific isolation           |
| Network connection fails     | Affected connected operations                   |
| Native engine fails          | Safe financial operation restriction            |
| Storage corruption detected  | Authoritative recovery procedures               |

Failure in one optional platform integration must not unnecessarily disable unrelated Vimbai functionality.

### PART XXIV — UPDATES AND DIAGNOSTICS

### 60\. Updates

```text
updates/
├── update_coordinator.cc
├── update_coordinator.h
├── installed_version.h
├── distribution/
│   ├── package_manager_context.cc
│   ├── flatpak_update_context.cc
│   ├── snap_update_context.cc
│   └── standalone_update_context.cc
├── compatibility/
│   ├── engine_update_compatibility.cc
│   ├── contract_update_compatibility.cc
│   └── data_compatibility_bridge.cc
├── installation/
│   ├── update_preparation.cc
│   └── update_completion.cc
└── recovery/
    ├── interrupted_update.cc
    └── rollback_eligibility.cc
```

Application updates shall respect the installation channel.

A package-manager-controlled installation must not be overwritten by an independent application updater.

Database migrations shall remain under the authoritative persistence architecture.

### 61\. Diagnostics

```text
diagnostics/
├── linux_diagnostics.cc
├── linux_diagnostics.h
├── diagnostic_event.h
├── logging/
│   ├── platform_logger.cc
│   ├── glib_log_bridge.cc
│   ├── journal_log_bridge.cc
│   └── log_redaction.cc
├── metrics/
│   ├── platform_metrics.cc
│   ├── resource_metrics.cc
│   └── performance_metrics.cc
├── failures/
│   ├── native_failure_report.cc
│   ├── crash_report_bridge.cc
│   └── engine_failure_bridge.cc
├── health/
│   ├── platform_health.cc
│   ├── engine_health_bridge.cc
│   └── storage_health_bridge.cc
└── export/
    ├── diagnostic_export.cc
    └── diagnostic_consent.cc
```

The application may integrate with GLib logging, systemd journal facilities and approved local crash diagnostics.

Financial records, credentials, private keys and unredacted document contents shall not appear in production logs.

Crash dumps require particular attention because process memory may contain sensitive information.

### PART XXV — LINUX DESKTOP INTEGRATION

### 62\. Desktop resources

```text
desktop/
├── README.md
├── DESKTOP-DESIGN.md
├── DESKTOP-CONTRACT.md
├── entries/
│   └── com.vimbai.vimbai_mobile_client.desktop.in
├── metadata/
│   └── com.vimbai.vimbai_mobile_client.metainfo.xml.in
├── mime/
│   ├── mime-associations.xml.in
│   └── mime-association-policy.md
├── activation/
│   ├── application-activation.md
│   └── dbus-activation.md
├── services/
│   ├── user-service-policy.md
│   └── optional-user-service.service.in
└── integration/
    ├── application-menu.md
    ├── desktop-launcher.md
    ├── file-associations.md
    └── system-tray.md
```

The existing application identifier shall be preserved until an approved branding and identity migration is established.

### 63\. Native application resources

```text
resources/
├── README.md
├── icons/
│   ├── hicolor/
│   │   ├── scalable/
│   │   │   └── apps/
│   │   ├── 48x48/
│   │   │   └── apps/
│   │   ├── 128x128/
│   │   │   └── apps/
│   │   └── 256x256/
│   │       └── apps/
│   └── symbolic/
├── localisation/
│   ├── README.md
│   └── native-strings/
├── licences/
│   └── README.md
└── metadata/
    └── resource-manifest.schema.json
```

Flutter shall remain the primary owner of application assets.

Linux-specific resources shall contain only assets required by native desktop integration and distribution.

### PART XXVI — CMAKE AND BUILD ENGINEERING

### 64\. Expanded CMake architecture

```text
cmake/
├── README.md
├── VimbaiPlatform.cmake
├── VimbaiCompiler.cmake
├── VimbaiDependencies.cmake
├── VimbaiNativeEngine.cmake
├── VimbaiInstall.cmake
├── VimbaiSecurity.cmake
├── VimbaiTesting.cmake
├── VimbaiPackaging.cmake
├── toolchains/
│   ├── README.md
│   ├── linux-x86_64.cmake
│   ├── linux-aarch64.cmake
│   └── cross-compilation.cmake
├── modules/
│   ├── FindOptionalSecretService.cmake
│   ├── FindOptionalPipeWire.cmake
│   ├── FindOptionalCUPS.cmake
│   └── FindOptionalSANE.cmake
└── verification/
    ├── VerifyNativeABI.cmake
    ├── VerifyInstallPaths.cmake
    └── VerifyBuildConfiguration.cmake
```

Standard CMake package discovery and pkg-config should be reused instead of creating unnecessary custom dependency discovery modules.

### 65\. Root CMakeLists.txt responsibilities

The existing root `CMakeLists.txt` shall continue to coordinate:

* Application identity and executable configuration.

* Flutter-managed build integration.

* System dependency discovery.

* Native runner compilation.

* Existing generated plugin integration.

* Approved Rust native library integration.

* Build configuration.

* Installation and packaging.

* Testing and verification.

Existing `flutter_assemble` dependencies must not be removed.

### 66\. C++ language standard

The verified baseline is C++14.

A controlled migration to a newer C++ standard may be justified by resource ownership, safer native integration and maintainability.

The migration must not globally alter Flutter plugin compilation settings without compatibility verification.

The existing CMake function explicitly warns that plugins also use its standard settings.

### 67\. Build security

| Control                         | Proposed requirement                            |
| ------------------------------- | ----------------------------------------------- |
| Compiler warnings               | Preserve and expand target-specific diagnostics |
| Stack protection                | Enable where supported                          |
| Position-independent executable | Verify release configuration                    |
| RELRO                           | Enable where supported                          |
| Immediate symbol binding        | Evaluate compatible release hardening           |
| Fortification                   | Enable compatible compiler/libc protections     |
| Symbol visibility               | Minimise unnecessary exports                    |
| AddressSanitizer                | Native development and testing                  |
| UndefinedBehaviorSanitizer      | Native development and testing                  |
| ThreadSanitizer                 | Compatible concurrency tests                    |
| Dependency verification         | Mandatory                                       |
| Native library provenance       | Mandatory                                       |

C++ shall remain restricted to the necessary native platform boundary.

Financial processing shall continue to use the existing safe-Rust architecture.

### 68\. Installation hardening

The existing `$ORIGIN/lib` library search arrangement shall be reviewed to ensure that bundled libraries cannot be replaced through unintended writable locations.

The existing recursive cleanup operations shall be restricted to validated build staging directories.

Package installation and uninstallation must not remove authoritative user financial data.

### PART XXVII — LINUX DISTRIBUTION AND PACKAGING

### 69\. Packaging architecture

```text
packaging/
├── README.md
├── PACKAGING-DESIGN.md
├── PACKAGING-CONTRACT.md
├── common/
│   ├── package-metadata.toml
│   ├── dependency-policy.md
│   ├── installation-layout.md
│   ├── package-manifest.schema.json
│   └── uninstall-policy.md
├── deb/
│   ├── control.in
│   ├── rules
│   ├── install
│   ├── copyright
│   └── changelog
├── rpm/
│   ├── vimbai.spec.in
│   └── dependency-mapping.md
├── flatpak/
│   ├── com.vimbai.vimbai_mobile_client.yml
│   ├── sandbox-policy.md
│   ├── portal-requirements.md
│   └── offline-build.md
├── appimage/
│   ├── AppRun
│   ├── AppDir-layout.md
│   ├── build-configuration.md
│   └── runtime-compatibility.md
├── snap/
│   ├── snapcraft.yaml
│   ├── confinement-policy.md
│   └── interface-requirements.md
├── arch/
│   ├── PKGBUILD
│   └── dependency-mapping.md
├── portable/
│   ├── bundle-layout.md
│   ├── portable-installation.md
│   └── portable-data-policy.md
└── verification/
    ├── package-content-verification.md
    ├── package-installation-tests.md
    └── package-removal-tests.md
```

These package formats are proposed distribution targets. None was present in the inspected Linux directory.

### 70\. Distribution formats

DEB

Debian, Ubuntu and compatible distributions.

RPM

Fedora, enterprise Linux and compatible distributions.

Flatpak

Cross-distribution desktop distribution with sandbox integration.

AppImage

Portable application distribution where runtime compatibility permits.

Snap

Optional distribution with confinement and interface policies.

Arch package

Compatible Arch-based package distribution.

Portable bundle

Direct distribution and authorised offline installation.

### 71\. Distribution infrastructure

```text
distribution/
├── README.md
├── DISTRIBUTION-DESIGN.md
├── DISTRIBUTION-CONTRACT.md
├── repositories/
│   ├── apt-repository.md
│   ├── rpm-repository.md
│   └── repository-signing.md
├── stores/
│   ├── flathub.md
│   └── snap-store.md
├── direct/
│   ├── direct-download.md
│   ├── offline-distribution.md
│   └── artifact-verification.md
├── enterprise/
│   ├── managed-deployment.md
│   ├── internal-repositories.md
│   └── air-gapped-installation.md
└── releases/
    ├── release-manifest.schema.json
    ├── release-checklist.md
    └── release-provenance.md
```

The application shall support independently verifiable distribution through authorised channels.

A centrally operated application store shall not become a mandatory dependency for Linux operation.

### 72\. Release artifacts

| Artifact           | Purpose                           |
| ------------------ | --------------------------------- |
| .deb               | Debian-compatible distribution    |
| .rpm               | RPM-compatible distribution       |
| .AppImage          | Portable application              |
| Flatpak artifact   | Sandboxed distribution            |
| .snap              | Snap distribution                 |
| .pkg.tar.zst       | Arch-compatible distribution      |
| Portable archive   | Direct installation               |
| Debug symbols      | Controlled diagnostics            |
| SBOM               | Dependency inventory              |
| SHA-256 manifest   | Artifact integrity                |
| Detached signature | Authenticity verification         |
| Build provenance   | Source and toolchain traceability |

Release artifacts shall be produced from the same verified source revision.

Different distribution formats shall not introduce different financial behaviour.

### PART XXVIII — DISTRIBUTION AND HARDWARE COMPATIBILITY

### 73\. Compatibility specifications

```text
compatibility/
├── README.md
├── LINUX-COMPATIBILITY.md
├── distributions/
│   ├── debian-family.md
│   ├── rpm-family.md
│   ├── arch-family.md
│   ├── opensuse-family.md
│   ├── immutable-distributions.md
│   └── other-distributions.md
├── desktops/
│   ├── gnome.md
│   ├── kde-plasma.md
│   ├── xfce.md
│   ├── cinnamon.md
│   ├── mate.md
│   └── minimal-desktops.md
├── display/
│   ├── wayland.md
│   ├── x11.md
│   └── graphics-compatibility.md
├── hardware/
│   ├── supported-architectures.md
│   ├── low-resource-devices.md
│   └── peripheral-compatibility.md
├── libraries/
│   ├── glibc-compatibility.md
│   ├── musl-assessment.md
│   ├── gtk-compatibility.md
│   └── native-library-compatibility.md
└── toolchains/
    ├── flutter-cmake-matrix.md
    ├── rust-linux-matrix.md
    └── compiler-compatibility.md
```

### 73.1 Proposed distribution coverage

| Distribution family | Target classification                                            |
| ------------------- | ---------------------------------------------------------------- |
| Debian              | Primary candidate                                                |
| Ubuntu              | Primary candidate                                                |
| Fedora              | Primary candidate                                                |
| Linux Mint          | Compatibility candidate                                          |
| Arch Linux          | Compatibility candidate                                          |
| openSUSE            | Compatibility candidate                                          |
| Rocky Linux         | Enterprise candidate                                             |
| AlmaLinux           | Enterprise candidate                                             |
| Alpine Linux        | Conditional; libc and Flutter compatibility require assessment   |
| NixOS               | Conditional; native dependency and packaging assessment required |
| Other distributions | Evidence-based support                                           |

No distribution shall be advertised as officially supported until its build, installation and execution requirements have been verified.

### PART XXIX — CONFIGURATION GOVERNANCE

### 74\. Configuration

```text
configuration/
├── README.md
├── CONFIGURATION-CONTRACT.md
├── platform/
│   ├── platform-capabilities.schema.json
│   └── platform-configuration.schema.json
├── build/
│   ├── development.md
│   ├── profile.md
│   └── release.md
├── runtime/
│   ├── runtime-integration.md
│   ├── resource-profile.schema.json
│   └── instance-policy.schema.json
├── security/
│   ├── credential-provider-policy.md
│   ├── filesystem-protection-policy.md
│   └── sandbox-policy.md
├── distribution/
│   ├── package-profile.schema.json
│   └── distribution-capabilities.md
└── validation/
    ├── configuration-validation.md
    └── configuration-precedence.md
```

Configuration shall not become a competing source of authoritative financial, security or commercial policies.

Platform configuration shall describe operating-system integration and capabilities.

### PART XXX — SECURITY AND PRIVACY SPECIFICATIONS

### 75\. Security documentation

```text
security/
├── README.md
├── LINUX-SECURITY-CONTRACT.md
├── threat_model/
│   ├── trust-boundaries.md
│   ├── malicious-local-processes.md
│   ├── shared-workstations.md
│   ├── credential-theft.md
│   ├── malicious-native-libraries.md
│   ├── compromised-desktop-session.md
│   ├── filesystem-attacks.md
│   └── supply-chain.md
├── controls/
│   ├── secret-service.md
│   ├── hardware-protected-keys.md
│   ├── file-permissions.md
│   ├── process-isolation.md
│   ├── sandboxing.md
│   ├── transport-security.md
│   └── package-signing.md
└── verification/
    ├── credential-verification.md
    ├── library-integrity-verification.md
    ├── sandbox-verification.md
    └── release-signature-verification.md
```

### 76\. Privacy documentation

```text
privacy/
├── README.md
├── LINUX-PRIVACY-CONTRACT.md
├── data-inventory.md
├── permission-minimisation.md
├── desktop-session-privacy.md
├── clipboard-privacy.md
├── notification-privacy.md
├── diagnostic-disclosure.md
├── crash-dump-policy.md
├── temporary-data-policy.md
├── backup-privacy.md
└── distribution-disclosures.md
```

The Linux host shall not introduce advertising tracking, unnecessary telemetry or persistent hardware fingerprinting.

### PART XXXI — PERFORMANCE SPECIFICATIONS

### 77\. Performance

```text
performance/
├── README.md
├── PERFORMANCE-CONTRACT.md
├── startup/
│   ├── cold-start.md
│   ├── warm-start.md
│   └── native-engine-initialisation.md
├── responsiveness/
│   ├── main-context-responsiveness.md
│   ├── frame-performance.md
│   └── native-invocation.md
├── resources/
│   ├── memory.md
│   ├── processor.md
│   ├── graphics.md
│   ├── storage.md
│   ├── battery.md
│   └── thermal.md
└── workloads/
    ├── offline-accounting.md
    ├── large-book.md
    ├── multi-window.md
    ├── document-streaming.md
    └── synchronisation.md
```

Performance targets shall be established through reproducible measurements rather than invented universal throughput figures.

Vimbai should remain usable on resource-constrained computers while taking advantage of powerful workstations.

### PART XXXII — TESTING ARCHITECTURE

### 78\. Native tests

```text
tests/
├── CMakeLists.txt
├── README.md
├── unit/
│   ├── foundation/
│   │   └── platform_result_test.cc
│   ├── bootstrap/
│   │   └── bootstrap_coordinator_test.cc
│   ├── lifecycle/
│   │   └── lifecycle_coordinator_test.cc
│   ├── process/
│   │   └── instance_policy_test.cc
│   ├── bridge/
│   │   └── request_validation_test.cc
│   ├── storage/
│   │   └── storage_path_test.cc
│   ├── security/
│   │   └── file_permission_policy_test.cc
│   └── privacy/
│       └── diagnostic_redaction_test.cc
├── integration/
│   ├── gtk/
│   │   └── application_host_test.cc
│   ├── engine/
│   │   └── native_engine_integration_test.cc
│   ├── portals/
│   │   └── portal_integration_test.cc
│   ├── credentials/
│   │   └── credential_provider_test.cc
│   ├── ipc/
│   │   └── ipc_authorisation_test.cc
│   ├── devices/
│   │   └── peripheral_integration_test.cc
│   └── storage/
│       └── protected_storage_test.cc
├── end_to_end/
│   ├── offline_startup/
│   ├── transaction_execution/
│   ├── statement_availability/
│   ├── multi_instance/
│   ├── interrupted_operation/
│   └── self_hosted_connection/
├── security/
│   ├── malicious_links/
│   ├── library_loading/
│   ├── filesystem_isolation/
│   ├── ipc_isolation/
│   └── credential_disclosure/
├── resilience/
│   ├── process_termination/
│   ├── power_interruption/
│   ├── storage_exhaustion/
│   ├── connectivity_loss/
│   └── desktop_service_failure/
├── packaging/
│   ├── installation/
│   ├── upgrade/
│   ├── removal/
│   └── signature_verification/
└── compatibility/
    ├── distributions/
    ├── desktop_environments/
    ├── display_backends/
    └── architectures/
```

### 79\. Test authority

| Test category               | Authoritative location       |
| --------------------------- | ---------------------------- |
| Financial arithmetic        | Common Money                 |
| Ledger correctness          | Ledger Core                  |
| Accounting principles       | Accounting                   |
| Financial durability        | Database adapters            |
| Runtime concurrency         | Runtime                      |
| Distributed consistency     | Synchronisation architecture |
| Flutter widgets             | Flutter tests                |
| GTK lifecycle               | Linux native tests           |
| Native library loading      | Linux integration tests      |
| Secret Service              | Linux integration tests      |
| Package installation        | Linux packaging tests        |
| Linux permissions           | Linux security tests         |
| Complete financial workflow | Coordinated end-to-end tests |

The Linux host shall reuse authoritative financial conformance fixtures rather than maintain a separate financial correctness specification.

### PART XXXIII — VERIFICATION, EVIDENCE AND BENCHMARKS

### 80\. Verification

```text
verification/
├── README.md
├── VERIFICATION-DESIGN.md
├── build/
│   ├── toolchain-verification.md
│   ├── dependency-verification.md
│   └── reproducible-builds.md
├── native/
│   ├── abi-verification.md
│   ├── native-library-verification.md
│   └── engine-compatibility.md
├── security/
│   ├── credential-verification.md
│   ├── sandbox-verification.md
│   └── filesystem-protection.md
├── distribution/
│   ├── package-verification.md
│   ├── signature-verification.md
│   └── installation-verification.md
└── readiness/
    ├── acceptance-criteria.md
    └── readiness-report.schema.json
```

### 81\. Evidence

```text
evidence/
├── README.md
├── evidence.schema.json
├── build/
│   └── build-evidence.schema.json
├── tests/
│   └── test-evidence.schema.json
├── compatibility/
│   └── compatibility-evidence.schema.json
├── security/
│   └── security-evidence.schema.json
├── performance/
│   └── performance-evidence.schema.json
└── releases/
    └── release-evidence.schema.json
```

### 82\. Benchmarks

```text
benchmarks/
├── README.md
├── methodology.md
├── workloads/
│   ├── cold-start.md
│   ├── native-engine-loading.md
│   ├── transaction-entry.md
│   ├── statement-generation.md
│   ├── document-streaming.md
│   ├── multi-window.md
│   └── synchronisation.md
├── device_profiles/
│   ├── low-resource-laptop.md
│   ├── standard-desktop.md
│   ├── arm64-computer.md
│   ├── enterprise-workstation.md
│   └── high-capacity-workstation.md
└── results/
    └── benchmark-result.schema.json
```

### 83\. Fixtures

```text
fixtures/
├── README.md
├── platform_messages/
├── engine_responses/
├── synthetic_documents/
├── desktop_events/
├── lifecycle_events/
├── ipc_requests/
├── permission_scenarios/
├── recovery_scenarios/
├── package_metadata/
└── compatibility/
```

Fixtures shall contain synthetic data and test-only credentials.

### PART XXXIV — TOOLING AND DOCUMENTATION

### 84\. Tooling

```text
tooling/
├── README.md
├── build/
│   ├── linux-build.md
│   ├── native-build.md
│   ├── cross-compilation.md
│   └── offline-build.md
├── inspection/
│   ├── executable-inspection.md
│   ├── shared-library-inspection.md
│   └── package-inspection.md
├── verification/
│   ├── dependency-verification.md
│   ├── signature-verification.md
│   └── release-verification.md
└── integration/
    ├── xtask-integration.md
    └── ci-integration.md
```

Existing Flutter, CMake, Cargo and repository-wide XTASK tooling shall be reused.

### 85\. Documentation

```text
docs/
├── README.md
├── architecture/
│   ├── overview.md
│   ├── native-host.md
│   ├── flutter-boundary.md
│   ├── rust-boundary.md
│   └── authority-boundaries.md
├── development/
│   ├── environment-setup.md
│   ├── native-development.md
│   ├── cross-compilation.md
│   └── adding-platform-capabilities.md
├── security/
│   ├── credential-protection.md
│   ├── hardware-security.md
│   ├── sandbox-integration.md
│   └── release-security.md
├── deployment/
│   ├── desktop-installation.md
│   ├── offline-installation.md
│   ├── enterprise-deployment.md
│   └── self-hosted-connection.md
├── operations/
│   ├── updates.md
│   ├── recovery.md
│   ├── resource-management.md
│   └── diagnostics.md
└── troubleshooting/
    ├── build-failure.md
    ├── native-library-failure.md
    ├── desktop-portal-failure.md
    ├── credential-provider-failure.md
    ├── graphics-failure.md
    └── application-startup-failure.md
```

### PART XXXV — END-TO-END FINANCIAL OPERATION

### 86\. Local financial execution

User enters a transaction

Flutter presentation

Validate application request

Application orchestration

Invoke authoritative local engine

Approved native interoperability boundary

Verify identity and authority

Security and identity

Apply financial rules

Accounting and applicable domains

Commit financial records

Ledger Core and database adapters

Update financial projections

Accounting and reporting

Return authoritative outcome

Runtime

Display updated financial position

Flutter presentation

The Linux application shall allow users to access applicable financial statements and reports at any supported point in time without requiring arbitrary month-end or year-end closure.

The authoritative accounting and reporting components shall determine the availability, completeness and freshness of financial projections.

### 87\. Financial guarantees

| Guarantee      | Linux integration obligation                               |
| -------------- | ---------------------------------------------------------- |
| Atomicity      | Preserve authoritative transaction boundaries              |
| Consistency    | Preserve authoritative validation                          |
| Isolation      | Maintain authorised Book and organisation contexts         |
| Durability     | Never rely on desktop process memory for committed records |
| Immutability   | Never directly alter committed ledger records              |
| Determinism    | Preserve canonical financial representations               |
| Idempotency    | Preserve authoritative operation identities                |
| Traceability   | Propagate approved correlation references                  |
| Recoverability | Resolve interrupted operation outcomes                     |

The Linux host does not independently establish these guarantees. It must preserve the guarantees supplied by the authoritative components.

### 88\. Book independence

The Linux host shall remain reusable across Personal, Household, Community, Sole Trader, Company and future Book types.

Adding a Book type shall not require rewriting the Linux application host.

Only genuinely new operating-system capabilities should require native host expansion.

### PART XXXVI — MANDATORY ARCHITECTURAL INVARIANTS

### 89\. Normative requirements

| ID        | Invariant                                                           |
| --------- | ------------------------------------------------------------------- |
| LINUX-001 | Preserve existing Flutter application hosting                       |
| LINUX-002 | Preserve generated plugin registration                              |
| LINUX-003 | Preserve Flutter-managed build configuration                        |
| LINUX-004 | Preserve application identity unless migration is approved          |
| LINUX-005 | Do not implement a second ledger                                    |
| LINUX-006 | Do not implement a second accounting engine                         |
| LINUX-007 | Do not implement independent financial arithmetic                   |
| LINUX-008 | Preserve exact monetary representations                             |
| LINUX-009 | Native engine interfaces shall be versioned                         |
| LINUX-010 | Native libraries shall have verifiable provenance                   |
| LINUX-011 | Native ABI compatibility shall be verified                          |
| LINUX-012 | Existing file selection integration shall be reused where suitable  |
| LINUX-013 | Existing audio recording integration shall be reused where suitable |
| LINUX-014 | Authorised offline startup shall be supported                       |
| LINUX-015 | Financial integrity shall not depend on connectivity                |
| LINUX-016 | Financial integrity shall not depend on process survival            |
| LINUX-017 | Interrupted operations shall be recoverable                         |
| LINUX-018 | Process termination shall not cause duplicate posting               |
| LINUX-019 | Request acceptance shall not imply financial commitment             |
| LINUX-020 | Authoritative authorisation shall not be bypassed                   |
| LINUX-021 | Linux account identity shall not replace financial identity         |
| LINUX-022 | Credentials shall not be stored in plaintext                        |
| LINUX-023 | Hardware security capabilities shall be accurately represented      |
| LINUX-024 | Production credentials shall not appear in logs                     |
| LINUX-025 | Production credentials shall not appear in source control           |
| LINUX-026 | Production artifacts shall be independently verifiable              |
| LINUX-027 | Routine execution shall not require root privileges                 |
| LINUX-028 | Permissions shall be minimised                                      |
| LINUX-029 | Permission denial shall not disable unrelated capabilities          |
| LINUX-030 | Sensitive data shall receive appropriate filesystem protection      |
| LINUX-031 | Temporary sensitive data shall be controlled                        |
| LINUX-032 | Sensitive desktop notifications shall be protected                  |
| LINUX-033 | External links shall be treated as untrusted                        |
| LINUX-034 | Command-line arguments shall be treated as untrusted                |
| LINUX-035 | Certificate verification shall not be globally disabled             |
| LINUX-036 | Self-hosting shall preserve secure trust boundaries                 |
| LINUX-037 | Background execution shall respect operating-system constraints     |
| LINUX-038 | Desktop session termination shall be recoverable                    |
| LINUX-039 | GTK main-context blocking shall be minimised                        |
| LINUX-040 | Large documents shall support streaming                             |
| LINUX-041 | Existing database authority shall be preserved                      |
| LINUX-042 | Book isolation shall be preserved                                   |
| LINUX-043 | Organisation isolation shall be preserved                           |
| LINUX-044 | Multiple-instance behaviour shall be explicitly verified            |
| LINUX-045 | Device locale shall not change financial truth                      |
| LINUX-046 | Device time shall not override authoritative transaction ordering   |
| LINUX-047 | Low battery shall not compromise financial integrity                |
| LINUX-048 | Thermal pressure shall not compromise financial integrity           |
| LINUX-049 | Memory pressure shall not cause financial record loss               |
| LINUX-050 | Storage exhaustion shall be handled safely                          |
| LINUX-051 | Updates shall preserve authoritative financial records              |
| LINUX-052 | Incompatible downgrades shall not corrupt data                      |
| LINUX-053 | Diagnostic information shall be appropriately redacted              |
| LINUX-054 | Device discovery shall minimise data collection                     |
| LINUX-055 | Resource profiles shall be configurable                             |
| LINUX-056 | Build dependencies shall be verifiable                              |
| LINUX-057 | Package installation shall not overwrite user data                  |
| LINUX-058 | Package removal shall preserve user data by default                 |
| LINUX-059 | New Books shall not require wholesale native rewrites               |
| LINUX-060 | Peripheral integrations shall not own financial truth               |
| LINUX-061 | Do not duplicate synchronisation algorithms                         |
| LINUX-062 | Do not duplicate OCR interpretation                                 |
| LINUX-063 | Do not duplicate reporting engines                                  |
| LINUX-064 | Do not duplicate database adapters                                  |
| LINUX-065 | Do not duplicate runtime scheduling authority                       |
| LINUX-066 | Do not duplicate commercial entitlement authority                   |
| LINUX-067 | Optional desktop services shall support graceful degradation        |
| LINUX-068 | Distribution support shall require executable evidence              |
| LINUX-069 | Build cleanup shall remain within validated staging locations       |
| LINUX-070 | Native library search paths shall be controlled                     |
| LINUX-071 | Sandboxed installations shall preserve financial correctness        |
| LINUX-072 | IPC shall preserve authoritative authorisation                      |
| LINUX-073 | Systemd shall not be universally mandatory                          |
| LINUX-074 | Wayland and X11 limitations shall be accurately represented         |
| LINUX-075 | Distribution packages shall preserve equivalent financial behaviour |
| LINUX-076 | No arbitrary universal financial capacity limits                    |
| LINUX-077 | No unnecessary privileged services                                  |
| LINUX-078 | No unsupported production-readiness claims                          |
| LINUX-079 | Every authored component shall be documented                        |
| LINUX-080 | No placeholder implementation shall be represented as complete      |

### PART XXXVII — IMPLEMENTATION ROADMAP

### 90\. Ordered implementation phases

| Phase | Required work                                    |
| ----- | ------------------------------------------------ |
| 1     | Reconcile repository governance                  |
| 2     | Inspect Flutter dependency declarations          |
| 3     | Inspect existing Flutter platform abstractions   |
| 4     | Inspect Rust local runtime                       |
| 5     | Inspect existing Rust FFI architecture           |
| 6     | Reconcile native asset packaging                 |
| 7     | Reconcile existing jni dependency                |
| 8     | Establish Linux master design documents          |
| 9     | Establish responsibility boundaries              |
| 10    | Reconcile application identity                   |
| 11    | Verify existing GTK 3 integration                |
| 12    | Verify CMake configuration                       |
| 13    | Verify Flutter build integration                 |
| 14    | Verify existing native plugins                   |
| 15    | Establish dependency verification                |
| 16    | Establish build hardening                        |
| 17    | Establish native library packaging               |
| 18    | Establish ABI verification                       |
| 19    | Establish application bootstrap                  |
| 20    | Establish application lifecycle coordination     |
| 21    | Reconcile multiple-instance behaviour            |
| 22    | Establish desktop session integration            |
| 23    | Establish native engine integration              |
| 24    | Establish Flutter-native bridge                  |
| 25    | Establish concurrency boundaries                 |
| 26    | Establish XDG storage integration                |
| 27    | Establish filesystem protection                  |
| 28    | Establish credential provider integration        |
| 29    | Establish optional hardware security integration |
| 30    | Establish identity evidence integration          |
| 31    | Establish secure IPC integration                 |
| 32    | Establish desktop portal integration             |
| 33    | Establish permission governance                  |
| 34    | Establish transport security                     |
| 35    | Establish offline startup                        |
| 36    | Establish interrupted-operation recovery         |
| 37    | Establish process termination recovery           |
| 38    | Establish background execution integration       |
| 39    | Establish synchronisation scheduling             |
| 40    | Establish connectivity integration               |
| 41    | Establish self-hosted connectivity               |
| 42    | Establish window management                      |
| 43    | Assess multiple-window support                   |
| 44    | Establish Wayland compatibility                  |
| 45    | Establish X11 compatibility                      |
| 46    | Establish multi-monitor integration              |
| 47    | Establish accessibility integration              |
| 48    | Establish localisation integration               |
| 49    | Establish input method integration               |
| 50    | Reconcile file selection integration             |
| 51    | Reconcile audio recording integration            |
| 52    | Establish applicable camera integration          |
| 53    | Establish document scanning integration          |
| 54    | Establish document streaming                     |
| 55    | Establish printing integration                   |
| 56    | Establish peripheral capability integration      |
| 57    | Establish desktop notifications                  |
| 58    | Establish secure external link handling          |
| 59    | Establish power management                       |
| 60    | Establish resource pressure handling             |
| 61    | Establish enterprise configuration               |
| 62    | Establish native diagnostics                     |
| 63    | Establish update compatibility                   |
| 64    | Establish desktop entry and application metadata |
| 65    | Establish relocatable bundle verification        |
| 66    | Establish DEB packaging                          |
| 67    | Establish RPM packaging                          |
| 68    | Establish Flatpak packaging                      |
| 69    | Assess additional distribution formats           |
| 70    | Establish package signing                        |
| 71    | Establish offline installation verification      |
| 72    | Establish native unit tests                      |
| 73    | Establish native integration tests               |
| 74    | Establish security tests                         |
| 75    | Establish resilience tests                       |
| 76    | Establish end-to-end financial tests             |
| 77    | Establish distribution compatibility testing     |
| 78    | Establish performance benchmarks                 |
| 79    | Establish release provenance                     |
| 80    | Complete per-file documentation                  |
| 81    | Assess D4 readiness                              |

Optional platform capabilities shall be implemented only when justified by actual requirements and existing repository boundaries.

### PART XXXVIII — D4 READINESS ASSESSMENT

### 91\. Proposed Linux-specific readiness gates

Linux readiness assessment

### 0 / 41

### 0%

Repository governance reconciled

Flutter dependencies inventoried

Existing plugins reconciled

Application identity verified

GTK integration verified

CMake integration verified

Native engine integration verified

Native ABI compatibility verified

Native asset packaging verified

Multiple-instance safety verified

Process lifecycle verified

Desktop session isolation verified

Credential protection verified

Filesystem protection verified

Native library integrity verified

IPC authorisation verified

Desktop portal integration verified

Permission minimisation verified

Transport security verified

Offline startup verified

Financial operation recovery verified

Idempotency integration verified

Background execution verified

Synchronisation integration verified

Wayland compatibility verified

X11 compatibility verified

Document streaming verified

Accessibility verified

Resource-constrained execution verified

Power interruption recovery verified

Package installation verified

Package removal safety verified

Application update safety verified

Distribution compatibility verified

End-to-end financial execution verified

Security verification complete

Performance benchmarks complete

Release signatures verified

Independent evidence available

Per-file documentation complete

Repository-wide D4 criteria satisfied

Reset assessment

This checklist is a proposed verification instrument. It does not represent a measured implementation-readiness score.

### PART XXXIX — ACCEPTANCE SCENARIOS

### 92\. Mandatory verification scenarios

| Scenario                           | Expected outcome                               |
| ---------------------------------- | ---------------------------------------------- |
| Launch without internet            | Authorised local capabilities remain available |
| Record transaction offline         | Authoritative local engine processes it        |
| Sudden electricity failure         | Committed financial records remain recoverable |
| Process killed during posting      | No duplicate financial posting                 |
| Multiple Vimbai processes launched | Safe runtime and database coordination         |
| Multiple windows access same Book  | Authoritative concurrency preserved            |
| Desktop session locked             | Applicable security policy enforced            |
| Desktop session terminated         | Safe process recovery                          |
| Secret Service unavailable         | Approved fallback or restricted operation      |
| Hardware security token removed    | Applicable authentication policy enforced      |
| Malicious local IPC request        | Rejected or safely authorised                  |
| Malicious command-line argument    | Safely validated                               |
| Malicious external document        | Staged and validated                           |
| Camera permission denied           | Unrelated accounting remains available         |
| Microphone disconnected            | Audio capture safely interrupted               |
| Printer unavailable                | Financial records unaffected                   |
| Storage exhausted                  | No financial record corruption                 |
| Removable storage disconnected     | Safe interruption handling                     |
| Memory pressure occurs             | Reconstructable resources released             |
| Laptop battery becomes low         | Discretionary workloads reduced                |
| Computer suspends                  | Runtime interruption handled                   |
| Computer resumes                   | Authorised operations safely restored          |
| Wayland session used               | Compatible desktop operation                   |
| X11 session used                   | Compatible desktop operation                   |
| Graphics acceleration unavailable  | Supported fallback or explicit failure         |
| Locale changes                     | Financial values remain unchanged              |
| Time zone changes                  | Historical financial semantics preserved       |
| Self-hosted server configured      | Approved secure connection                     |
| Connectivity lost                  | Authoritative synchronisation recovery         |
| Large document imported            | Streamed processing                            |
| New Book type added                | Linux host remains reusable                    |
| Application upgraded               | Authoritative financial records preserved      |
| Application uninstalled            | User financial data preserved by default       |
| Package tampered with              | Verification fails                             |
| Native library incompatible        | Explicit compatibility failure                 |
| Native library integrity failure   | Unsafe loading prevented                       |
| One optional integration fails     | Unrelated capabilities remain available        |

### PART XL — PER-FILE DOCUMENTATION STANDARD

### 93\. Mandatory documentation

Every authored source file, CMake module, package definition, security configuration and test shall document its applicable responsibilities.

| Documentation field | Requirement                          |
| ------------------- | ------------------------------------ |
| Purpose             | Why the file exists                  |
| Authority           | What the file owns                   |
| Boundaries          | What the file must not implement     |
| Dependencies        | Approved dependencies                |
| Inputs              | Accepted information                 |
| Outputs             | Produced results                     |
| Lifecycle           | Initialisation and termination       |
| Concurrency         | Threading and resource ownership     |
| Security            | Trust boundaries                     |
| Privacy             | Data handling restrictions           |
| Failure             | Expected failure conditions          |
| Recovery            | Restoration behaviour                |
| Compatibility       | Supported environments               |
| Performance         | Applicable resource requirements     |
| Verification        | Associated executable tests          |
| Provenance          | Design and implementation references |

Generated Flutter files shall remain generated and may reference shared authoritative documentation.

### PART XLI — CROSS-PLATFORM ARCHITECTURAL PARITY

### 94\. Android, iOS and Linux

| Capability              | Android                      | iOS                          | Linux                                      |
| ----------------------- | ---------------------------- | ---------------------------- | ------------------------------------------ |
| Native host language    | Kotlin                       | Swift                        | C++                                        |
| Native application host | Flutter activity             | Flutter application delegate | GTK application                            |
| Window management       | Activities                   | Scenes                       | GTK windows                                |
| Credential protection   | Android Keystore integration | Keychain                     | Secret Service or approved provider        |
| Hardware security       | Hardware-backed Keystore     | Secure Enclave               | TPM or security tokens                     |
| Authentication          | Biometric integration        | Local Authentication         | Approved Linux providers                   |
| Background integration  | WorkManager                  | BackgroundTasks              | Desktop process and optional user services |
| File selection          | Storage Access Framework     | Document picker              | Existing file selector and portals         |
| Native printing         | Android printing             | AirPrint                     | GTK/CUPS/portals                           |
| Native library format   | Shared libraries             | Framework or static library  | ELF shared library                         |
| Distribution            | APK/AAB                      | IPA/archive                  | Linux packages and bundles                 |
| Financial engine        | Existing Rust engine         | Same Rust engine             | Same Rust engine                           |
| Financial truth         | Ledger Core                  | Ledger Core                  | Ledger Core                                |

Platform-specific capabilities shall be exposed through common contracts where practical.

The same financial correctness requirements must apply across all supported operating systems.

### PART XLII — EXPECTED FINAL SYSTEM CHARACTERISTICS

### 95\. Target Linux capabilities

Secure

Protected credentials, verified native libraries, controlled IPC and application isolation.

Offline-first

Authorised local financial execution without mandatory internet access.

Power efficient

Adaptive workloads for computers with limited charging opportunities.

Resilient

Recovery from power failure, process termination and interrupted operations.

Desktop-native

GTK, Wayland, X11, desktop portals and compatible Linux services.

Modular

Independent platform integrations without duplicate financial engines.

Scalable

Resource-aware operation across low-capacity computers and powerful workstations.

Privacy-first

Minimal permissions, controlled disclosures and protected financial information.

Sovereign

Support for offline, self-hosted and independently operated installations.

Independently verifiable

Signed distribution packages, dependency inventories and build provenance.

Interoperable

Approved document, scanner, printer and peripheral integration.

Accessible

Integration with supported desktop accessibility technologies.

Extensible

Additional Books and native capabilities without rewriting the application host.

### PART XLIII — PERMANENT ARCHITECTURAL PRINCIPLE

### 96\. Responsibility separation

```text
Linux
    Hosts Vimbai and integrates with Linux operating systems.

Android
    Hosts Vimbai and integrates with Android.

iOS
    Hosts Vimbai and integrates with Apple operating systems.

Flutter
    Presents Vimbai and manages user interaction.

Runtime
    Coordinates authoritative execution.

Common
    Defines shared financial primitives.

Domains
    Implement financial and business behaviour.

Ledger Core
    Preserves authoritative financial truth.

Database adapters
    Provide durable persistence.

Security
    Establishes and enforces security decisions.

Contracts
    Defines interoperable communication.

Catalog
    Identifies capabilities and ownership.

XTASK
    Verifies repository-wide correctness.
```

Vimbai shall have one authoritative financial architecture, not separate financial engines for Linux, Windows, Android, iOS or other operating systems.

### PART XLIV — REPOSITORY VERIFICATION STATUS

### 97\. Inspection results and limitations

| Item                                 | Status          |
| ------------------------------------ | --------------- |
| Repository access                    | Successful      |
| Commit pinned                        | Yes             |
| Complete Linux directory inventory   | Verified        |
| Root CMakeLists.txt                  | Read in full    |
| Runner CMakeLists.txt                | Read in full    |
| main.cc                              | Read in full    |
| my_application.cc                    | Read in full    |
| my_application.h                     | Read in full    |
| Flutter CMakeLists.txt               | Read in full    |
| Generated plugin registrant source   | Read in full    |
| Generated plugin registrant header   | Read in full    |
| Generated plugin CMake configuration | Read in full    |
| Linux .gitignore                     | Read in full    |
| Existing Linux files inspected       | 10 of 10        |
| Complete Flutter dependency audit    | Pending         |
| Complete Rust FFI audit              | Pending         |
| Complete local runtime audit         | Pending         |
| Complete repository governance audit | Pending         |
| Linux distribution build matrix      | Not executed    |
| Native security tests                | Not executed    |
| End-to-end financial tests           | Not executed    |
| Proposed expanded architecture       | Designed        |
| Proposed source files                | Not implemented |
| Repository modifications             | None            |
| D4 certification                     | Pending         |

The proposed directories, native integration modules, package formats, hardware integrations and implementation phases are architectural design decisions, not claims that these capabilities already exist.

The existing GTK 3 host, CMake configuration, Flutter-generated plugins and native asset packaging mechanisms have been deliberately preserved.

The immediate priorities are to reconcile the existing non-unique application instance behaviour, establish the authoritative Rust engine integration, protect local financial data, and verify end-to-end offline financial operation under sudden power loss and process termination. Optional desktop capabilities and additional distribution formats should follow that verified foundation.
