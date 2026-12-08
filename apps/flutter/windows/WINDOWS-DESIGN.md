Worked for 1m 21s

### VIMBAI WINDOWS — COMPREHENSIVE SYSTEM DESIGN

### Native Windows desktop host, platform integration, security, concurrency, scalability, offline execution, resilience and distribution

| Attribute                    | Specification                                           |
| ---------------------------- | ------------------------------------------------------- |
| Repository                   | Benwellonedge28/Vimbai                                  |
| Target directory             | Vimbai/apps/flutter/windows/                            |
| Master design document       | WINDOWS-DESIGN.md                                       |
| Normative specification      | WINDOWS-CONTRACT.md                                     |
| Architectural classification | Native Windows application host                         |
| Existing native language     | C++                                                     |
| Build architecture           | CMake and Flutter                                       |
| Financial engine             | Existing authoritative Rust architecture                |
| Target design readiness      | D4                                                      |
| Development strategy         | Expand the existing implementation                      |
| Operating model              | Offline-first, privacy-first, self-hosted and federated |
| Inspected commit             | c3c54010d8cbbd92bf9b09f984353e931e54f77a                |

### PART I — EXISTING REPOSITORY INSPECTION

### 1\. Verified repository baseline

I accessed the actual Vimbai repository through the Repository Manager and retrieved the complete recursive directory inventory of [`apps/flutter/windows/`](https://github.com/Benwellonedge28/Vimbai/tree/c3c54010d8cbbd92bf9b09f984353e931e54f77a/apps/flutter/windows?utm_source=chatgpt.com).

The directory currently contains 21 repository entries: 18 files and three subdirectories.

The Windows directory is not itself a Rust crate. It is the native Windows application host for Vimbai's Flutter client.

The existing C++, Win32 and CMake architecture shall be expanded rather than unnecessarily replaced.

### 2\. Existing directory structure

```text
Vimbai/apps/flutter/windows/
├── .gitignore
├── CMakeLists.txt
├── flutter/
│   ├── CMakeLists.txt
│   ├── generated_plugin_registrant.cc
│   ├── generated_plugin_registrant.h
│   └── generated_plugins.cmake
└── runner/
    ├── CMakeLists.txt
    ├── Runner.rc
    ├── flutter_window.cpp
    ├── flutter_window.h
    ├── main.cpp
    ├── resource.h
    ├── runner.exe.manifest
    ├── utils.cpp
    ├── utils.h
    ├── win32_window.cpp
    ├── win32_window.h
    └── resources/
        └── app_icon.ico
```

This existing structure establishes the foundation for native application hosting, Windows message processing, Flutter plugin integration, executable resources and application packaging.

### 3\. Verified application entry point

The existing `runner/main.cpp` implements the Windows application entry point using `wWinMain`.

Its current responsibilities are:

* Attaching to an existing console or creating one when debugging.

* Initialising COM using `COINIT_APARTMENTTHREADED`.

* Creating the Flutter Dart project using the `data` directory.

* Forwarding command-line arguments to Flutter.

* Creating the main application window.

* Processing Windows messages.

* Uninitialising COM before normal application termination.

The existing initial window configuration is:

```cpp
FlutterWindow window(project);
Win32Window::Point origin(10, 10);
Win32Window::Size size(1280, 720);

if (!window.Create(L"vimbai_mobile_client", origin, size)) {
  return EXIT_FAILURE;
}

window.SetQuitOnClose(true);
```

These window dimensions are presentation defaults, not financial capacity limits.

The expanded implementation shall support configurable window restoration, multiple displays, controlled application termination and safe native resource ownership.

### 3.1 Existing lifecycle weaknesses

The inspected entry point contains several areas requiring improvement.

| Existing behaviour                                | Required improvement                                            |
| ------------------------------------------------- | --------------------------------------------------------------- |
| COM initialisation result is not checked          | Handle success, failure and incompatible apartment state        |
| Early window creation failure returns immediately | Guarantee cleanup through RAII                                  |
| GetMessage used directly as loop condition        | Distinguish successful message retrieval, termination and error |
| Window closes application                         | Establish coordinated termination policy                        |
| Command-line arguments forwarded to Flutter       | Validate external activation requests                           |
| Relative data path                                | Verify resolution independently of the working directory        |
| No explicit native recovery coordinator           | Integrate authoritative runtime recovery                        |

### 4\. Verified Flutter window implementation

The existing `runner/flutter_window.cpp` already implements:

* Creation of `FlutterViewController`.

* Flutter engine and view availability checks.

* Generated plugin registration.

* Native child-window attachment.

* First-frame callback.

* Forced redraw to ensure the application window becomes visible.

* Flutter engine message forwarding.

* System font reloading.

* Flutter controller destruction.

The existing controller is managed using:

```cpp
std::unique_ptr<flutter::FlutterViewController>
    flutter_controller_;
```

This resource-ownership approach shall be retained.

However, the first-frame callback captures the window context, and the `WM_FONTCHANGE` handler dereferences the controller without a separate availability check.

These paths require lifecycle and callback-safety verification.

### 5\. Verified Win32 implementation

The existing `runner/win32_window.cpp` and `runner/win32_window.h` implement a native window abstraction.

| Existing capability           | Implementation                  |
| ----------------------------- | ------------------------------- |
| Native window creation        | CreateWindow                    |
| Window class registration     | WindowClassRegistrar            |
| Window instance association   | GWLP_USERDATA                   |
| Display discovery             | MonitorFromPoint                |
| DPI discovery                 | FlutterDesktopGetDpiForMonitor  |
| DPI adaptation                | WM_DPICHANGED                   |
| Window resizing               | WM_SIZE                         |
| Window activation             | WM_ACTIVATE                     |
| Window termination            | WM_DESTROY                      |
| Native child-window hosting   | SetParent                       |
| Dark window decorations       | DwmSetWindowAttribute           |
| System theme preference       | Windows Registry                |
| Dynamic Windows API discovery | LoadLibraryA and GetProcAddress |

These capabilities shall be expanded rather than reimplemented in a competing window framework.

### 5.1 Native window improvements

The existing implementation requires verification and strengthening in the following areas:

* Window class registration error handling.

* Thread confinement of window registration and global window counters.

* Idempotent window destruction.

* Child-window handle invalidation.

* Correct `WM_NCDESTROY` cleanup.

* Safe handling of asynchronous Flutter callbacks.

* Negative display coordinates for monitors positioned above or left of the primary display.

* Secure system-library loading.

* Multiple-window lifecycle management.

* Accurate distinction between window visibility and operation success.

The existing unsigned window-coordinate representation should be reconciled with Windows' signed virtual desktop coordinates.

### 6\. Verified Flutter plugins

The actual generated plugin registrant establishes three ordinary Windows plugins.

| Plugin                | Existing integration  |
| --------------------- | --------------------- |
| connectivity_plus     | Network connectivity  |
| file_selector_windows | Native file selection |
| record_windows        | Audio recording       |

The generated CMake configuration additionally lists:

```cmake
list(APPEND FLUTTER_FFI_PLUGIN_LIST
  jni
)
```

The presence of `jni` is verified. Its transitive dependency origin and Windows runtime requirements must be inspected before deciding whether it should remain.

Unlike the previously inspected macOS registrant, this Windows registrant does not list a native SQLite plugin.

That does not prove that Windows has no SQLite integration: Dart FFI, native assets or other dependencies may provide it.

### 7\. Verified CMake architecture

The existing root `CMakeLists.txt` establishes:

| Configuration                            | Existing value           |
| ---------------------------------------- | ------------------------ |
| Minimum CMake version                    | 3.14                     |
| CMake policy range                       | 3.14–3.25                |
| Project name                             | vimbai_mobile_client     |
| Executable name                          | vimbai_mobile_client.exe |
| Native language                          | C++                      |
| C++ standard                             | C++17                    |
| Build configurations                     | Debug, Profile, Release  |
| Unicode                                  | Enabled                  |
| Compiler warning level                   | /W4                      |
| Warnings as errors                       | /WX                      |
| Suppressed warning                       | /wd4100                  |
| Exception compilation option             | /EHsc                    |
| Standard-library exception configuration | _HAS_EXCEPTIONS=0        |
| Flutter engine                           | flutter_windows.dll      |
| Flutter native wrapper                   | flutter_wrapper_app      |
| Native Windows dependency                | dwmapi.lib               |
| Default Flutter platform fallback        | windows-x64              |

The existing build already supports copying Flutter assets, plugin libraries, native assets and release AOT artifacts into the application distribution directory.

The expansion shall integrate with this existing build system.

It shall not introduce a second independent Windows build pipeline.

### 8\. Verified executable manifest

The existing `runner/runner.exe.manifest` declares:

```xml
<dpiAwareness
    xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">
    PerMonitorV2
</dpiAwareness>
```

It also declares the Windows compatibility identifier used for Windows 10 and Windows 11.

The inspected manifest does not explicitly declare a requested execution level or long-path awareness.

These settings shall be assessed against actual application requirements.

A compatibility declaration alone does not establish that every supported Windows version has been successfully tested.

### 9\. Verified application identity

The existing `Runner.rc` contains:

| Property          | Existing value                |
| ----------------- | ----------------------------- |
| Company name      | com.vimbai                    |
| File description  | vimbai_mobile_client          |
| Internal name     | vimbai_mobile_client          |
| Original filename | vimbai_mobile_client.exe      |
| Product name      | vimbai_mobile_client          |
| Copyright         | Copyright (C) 2026 com.vimbai |
| Application icon  | resources/app_icon.ico        |
| Version source    | Flutter build definitions     |

Production branding and Windows package identity shall be established through a controlled release process.

### 10\. Verified repository findings

| ID       | Finding                                                     | Required action                           |
| -------- | ----------------------------------------------------------- | ----------------------------------------- |
| WIN-F001 | Existing Win32 desktop host                                 | Preserve and expand                       |
| WIN-F002 | Existing Flutter window controller                          | Preserve                                  |
| WIN-F003 | Existing CMake architecture                                 | Preserve                                  |
| WIN-F004 | Existing Unicode support                                    | Preserve                                  |
| WIN-F005 | Existing C++17 configuration                                | Preserve pending compatibility assessment |
| WIN-F006 | Existing warnings-as-errors configuration                   | Preserve                                  |
| WIN-F007 | Existing DPI awareness                                      | Strengthen and verify                     |
| WIN-F008 | Existing system theme integration                           | Expand                                    |
| WIN-F009 | Existing connectivity plugin                                | Reuse                                     |
| WIN-F010 | Existing file selection plugin                              | Reuse                                     |
| WIN-F011 | Existing recording plugin                                   | Reuse                                     |
| WIN-F012 | Existing JNI FFI dependency                                 | Investigate                               |
| WIN-F013 | Unchecked COM initialisation                                | Correct                                   |
| WIN-F014 | Message-loop error handling incomplete                      | Correct                                   |
| WIN-F015 | Potential callback lifetime issues                          | Verify and correct                        |
| WIN-F016 | Window destruction requires stronger ownership guarantees   | Correct                                   |
| WIN-F017 | Unsigned display coordinates                                | Reconcile                                 |
| WIN-F018 | No dedicated native Windows testing directory               | Establish                                 |
| WIN-F019 | No dedicated credential protection module in this directory | Establish or reuse                        |
| WIN-F020 | No dedicated Rust engine host in this directory             | Reconcile existing FFI                    |
| WIN-F021 | No dedicated Windows installer configuration                | Establish                                 |
| WIN-F022 | No dedicated Windows signing configuration                  | Establish                                 |
| WIN-F023 | No dedicated native recovery architecture                   | Establish                                 |
| WIN-F024 | No dedicated resource-pressure management                   | Establish                                 |
| WIN-F025 | No dedicated enterprise deployment architecture             | Establish                                 |
| WIN-F026 | No dedicated Windows design documentation                   | Establish                                 |

These findings describe the inspected Windows directory. They do not establish the absence of equivalent functionality elsewhere in Vimbai.

### 11\. Additional cross-platform repository findings

I also inspected the actual `apps/flutter/pubspec.yaml`, `apps/flutter/lib/main.dart`, the complete Windows `utils.cpp`, and the opening governance sections of the repository's `AGENTS.md` at the same pinned commit.

The Flutter application currently declares dependencies for HTTP communication, authentication-related preferences, SQLite persistence, decimal arithmetic, cryptography, connectivity, document selection and audio recording.

These dependencies require reconciliation with the authoritative Rust architecture before expanding Windows-specific functionality.

The existing `utils.cpp` already includes bounded UTF-16 to UTF-8 conversion. This protection shall be retained and strengthened rather than replaced with an unbounded string conversion.

The console redirection implementation also requires correction: its `freopen_s` success conditions and standard-error descriptor handling should be reviewed.

### 11.1 Repository governance

The inspected `AGENTS.md` establishes mandatory requirements including:

* Financial correctness.

* Explicit ownership of responsibilities.

* Offline-first operation.

* Database neutrality.

* Security and privacy by design.

* Resource awareness.

* Reproducibility.

* Backward compatibility.

* Internationalisation.

* Operational resilience.

* Long-term technological independence.

The proposed Windows architecture shall preserve these principles. Final normative approval requires completion of the remaining repository governance and architectural discovery.

### PART II — PURPOSE AND ARCHITECTURAL BOUNDARIES

### 12\. Fundamental purpose

The Windows application host shall provide a secure, resilient, scalable, accessible and resource-efficient native desktop environment for Vimbai.

It shall support the project's long-term objective of serving individuals, households, communities, enterprises, governments and international organisations across different computing environments.

The native host shall accommodate:

* Windows desktop computers and laptops.

* Compatible Windows tablets.

* ARM64 and x86-64 hardware.

* Resource-constrained computers.

* High-performance workstations.

* Shared and managed workstations.

* Enterprise environments.

* Offline and air-gapped installations.

* Self-hosted and federated environments.

* Multiple monitors and application windows.

* Financial document capture and processing.

* Industry-specific peripheral devices.

* Hardware-assisted security.

These are target capabilities, not assertions of current implementation.

### 13\. Target architecture

### Vimbai Flutter application

Presentation, navigation and user workflows

### Windows native application host

Win32 window hosting

Application lifecycle

Windows Hello

DPAPI and CNG

TPM integration

Native document access

Windows notifications

Peripheral integration

Native library hosting

Power management

Desktop accessibility

Signed distribution

### Existing authoritative interoperability boundary

Versioned commands, queries, responses and events

Local Runtime

Ledger Core

Accounting and domains

Security and identity

Database adapters

Synchronisation and events

### 14\. Responsibility and non-duplication matrix

| Component         | Authoritative responsibility         | Windows responsibility                 |
| ----------------- | ------------------------------------ | -------------------------------------- |
| Flutter lib/      | Application presentation             | Native desktop hosting                 |
| Ledger Core       | Financial recording                  | Invoke approved interfaces             |
| Ledger Services   | Ledger operations                    | Preserve operation references          |
| Accounting        | Accounting principles and processing | Present authoritative results          |
| Common Money      | Exact monetary arithmetic            | Preserve canonical representations     |
| Common Currency   | Currency definitions                 | Regional presentation integration      |
| Common Calendar   | Financial calendar semantics         | Supply system calendar information     |
| Runtime           | Execution coordination               | Native execution capabilities          |
| Local Runtime     | Local financial processing           | Native engine integration              |
| Database adapters | Financial persistence                | Protected filesystem access            |
| Security          | Security policy and decisions        | Windows security integration           |
| Identity          | Identity authority                   | Native authentication evidence         |
| RBAC              | Role-based authorisation             | Consume authoritative decisions        |
| ABAC              | Attribute-based authorisation        | Supply permitted device evidence       |
| Cryptography      | Cryptographic policy                 | Windows cryptographic providers        |
| Synchronisation   | Replication and reconciliation       | Connectivity and scheduling signals    |
| Events            | Authoritative event processing       | Native event delivery                  |
| Multimodal        | Recognition and interpretation       | Native capture devices                 |
| Documents         | Document processing                  | Native file access                     |
| Intelligence      | Financial intelligence               | Device capability integration          |
| Notifications     | Notification policy                  | Windows notification delivery          |
| Monetization      | Commercial entitlement authority     | Applicable distribution integration    |
| Contracts         | Interoperable interfaces             | Native contract implementation         |
| Catalog           | Capability discovery                 | Consume capability metadata            |
| Infrastructure    | Server deployment                    | Windows desktop deployment integration |
| XTASK             | Repository-wide verification         | Windows conformance integration        |

### PART III — COMPLETE EXPANDED DIRECTORY STRUCTURE

### 15\. Master Windows directory

```text
Vimbai/apps/flutter/windows/
├── .gitignore
├── CMakeLists.txt
├── README.md
├── AGENTS.md
├── WINDOWS-DESIGN.md
├── WINDOWS-CONTRACT.md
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
├── native/
├── cmake/
├── configuration/
├── build/
├── signing/
├── packaging/
├── distribution/
├── compatibility/
├── security/
├── privacy/
├── performance/
├── tests/
├── verification/
├── evidence/
├── benchmarks/
├── fixtures/
├── tooling/
└── docs/
```

The proposed structure preserves the existing lowercase Windows directory naming convention.

Every proposed directory shall have a justified responsibility. Empty directories and placeholder implementations shall not count as completed components.

### 16\. Expanded runner directory

```text
runner/
├── CMakeLists.txt
├── README.md
├── RUNNER-DESIGN.md
├── RUNNER-CONTRACT.md
├── main.cpp
├── flutter_window.cpp
├── flutter_window.h
├── win32_window.cpp
├── win32_window.h
├── utils.cpp
├── utils.h
├── Runner.rc
├── resource.h
├── runner.exe.manifest
│
├── resources/
├── foundation/
├── bootstrap/
├── lifecycle/
├── process/
├── sessions/
├── windows/
├── desktop/
├── display/
├── engine/
├── bridge/
├── execution/
├── background/
├── ipc/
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
├── resources_management/
├── enterprise/
├── recovery/
├── updates/
├── diagnostics/
└── compatibility/
```

In the following directory specifications, paired names such as `platform_context.{h,cpp}` mean two files: `platform_context.h` and `platform_context.cpp`.

Small related components may be consolidated where that improves maintainability without weakening responsibility boundaries.

### PART IV — FOUNDATION AND BOOTSTRAP

### 17\. Native foundation

All native source structures in the following sections are relative to `runner/` unless otherwise specified.

```text
foundation/
├── platform_context.{h,cpp}
├── platform_result.h
├── platform_error.{h,cpp}
├── platform_capabilities.{h,cpp}
├── platform_configuration.{h,cpp}
├── ownership/
│   ├── unique_handle.h
│   ├── unique_module.h
│   ├── unique_local_memory.h
│   ├── com_apartment.{h,cpp}
│   ├── com_resource.h
│   └── scoped_resource.h
├── strings/
│   ├── unicode_conversion.{h,cpp}
│   ├── string_validation.{h,cpp}
│   └── native_string_view.h
├── clock/
│   ├── system_clock.{h,cpp}
│   ├── monotonic_clock.{h,cpp}
│   └── clock_change_observer.{h,cpp}
├── identifiers/
│   ├── installation_reference.h
│   ├── process_reference.h
│   └── invocation_reference.h
├── errors/
│   ├── win32_error.{h,cpp}
│   ├── hresult_error.{h,cpp}
│   └── error_mapping.{h,cpp}
└── contracts/
    ├── platform_contract_version.h
    └── capability_contract.h
```

### 17.1 Responsibilities

The foundation shall establish:

* Resource Acquisition Is Initialisation (RAII).

* Explicit native resource ownership.

* Correct Windows handle cleanup.

* COM apartment lifetime management.

* Bounded Unicode conversion.

* Structured native error propagation.

* Platform capability discovery.

* Safe interaction with Windows APIs.

Different Windows resources require different release mechanisms. A generic resource wrapper must not incorrectly assume that every native resource can be released using `CloseHandle`.

Existing `utils.cpp` functionality shall migrate into specialised components only where necessary. Existing consumers must remain compatible during migration.

### 18\. Bootstrap

```text
bootstrap/
├── bootstrap_coordinator.{h,cpp}
├── bootstrap_state.h
├── bootstrap_result.h
├── configuration/
│   ├── configuration_loader.{h,cpp}
│   └── launch_configuration.h
├── environment/
│   ├── environment_discovery.{h,cpp}
│   ├── installation_environment.{h,cpp}
│   ├── packaged_environment.{h,cpp}
│   └── execution_environment.{h,cpp}
├── engine/
│   ├── engine_bootstrap.{h,cpp}
│   └── engine_bootstrap_result.h
└── recovery/
    ├── interrupted_bootstrap.{h,cpp}
    └── startup_recovery.{h,cpp}
```

### 18.1 Startup sequence

Windows application launches

Establish native resource ownership

Validate launch configuration and installation

Discover operating-system and hardware capabilities

Establish protected storage locations

Initialise approved native engine integration

Restore authoritative runtime state

Initialise Flutter and existing plugins

Restore authorised application session

Application ready

Authorised offline startup shall not require a Microsoft Account, internet access, Microsoft cloud services or a centrally operated Vimbai server.

### PART V — APPLICATION LIFECYCLE

### 19\. Lifecycle architecture

```text
lifecycle/
├── application_lifecycle.{h,cpp}
├── lifecycle_coordinator.{h,cpp}
├── lifecycle_state.h
├── launch/
│   ├── application_launch.{h,cpp}
│   └── launch_completion.{h,cpp}
├── activation/
│   ├── application_activation.{h,cpp}
│   └── application_deactivation.{h,cpp}
├── termination/
│   ├── termination_coordinator.{h,cpp}
│   ├── termination_request.h
│   └── termination_result.h
├── suspension/
│   ├── system_suspend.{h,cpp}
│   └── system_resume.{h,cpp}
├── messages/
│   ├── message_loop.{h,cpp}
│   ├── message_dispatcher.{h,cpp}
│   └── message_loop_error.h
└── restoration/
    ├── application_restoration.{h,cpp}
    └── restoration_validation.{h,cpp}
```

The existing `main.cpp` shall remain the native entry point.

It shall delegate specialised lifecycle responsibilities instead of accumulating unrelated platform logic.

### 20\. Windows message processing

| Message              | Required responsibility                 |
| -------------------- | --------------------------------------- |
| WM_CLOSE             | Coordinated window closure              |
| WM_DESTROY           | Native resource destruction             |
| WM_NCDESTROY         | Final native window association cleanup |
| WM_QUERYENDSESSION   | Bounded shutdown preparation            |
| WM_ENDSESSION        | System session termination              |
| WM_POWERBROADCAST    | Power and suspension signals            |
| WM_WTSSESSION_CHANGE | Desktop session changes                 |
| WM_DPICHANGED        | Display scaling                         |
| WM_DISPLAYCHANGE     | Display configuration changes           |
| WM_DEVICECHANGE      | Device availability changes             |
| WM_SETTINGCHANGE     | Applicable system preferences           |
| WM_FONTCHANGE        | Font configuration changes              |

The implementation shall preserve Flutter's existing message-handling opportunity.

Windows messages shall not independently authorise financial operations.

### 21\. Termination policy

Financial durability must not depend on the operating system granting sufficient time to finish shutdown callbacks.

| Condition                       | Required behaviour                     |
| ------------------------------- | -------------------------------------- |
| User closes window              | Follow approved window lifecycle       |
| User exits application          | Coordinate bounded termination         |
| Windows shuts down              | Request safe runtime shutdown          |
| Task Manager terminates process | Recover authoritative durable state    |
| Computer loses power            | Recover committed financial records    |
| Application crashes             | Resolve interrupted operation outcomes |
| System restarts                 | Restore authorised state               |

### PART VI — PROCESS AND SESSION MANAGEMENT

### 22\. Process management

```text
process/
├── process_coordinator.{h,cpp}
├── process_context.h
├── process_capabilities.{h,cpp}
├── instances/
│   ├── application_instance_policy.{h,cpp}
│   ├── instance_reference.h
│   ├── instance_activation.{h,cpp}
│   └── named_mutex_bridge.{h,cpp}
├── isolation/
│   ├── process_isolation.{h,cpp}
│   ├── process_token_context.{h,cpp}
│   └── optional_job_object.{h,cpp}
├── child_processes/
│   ├── child_process_policy.{h,cpp}
│   └── child_process_lifetime.{h,cpp}
└── recovery/
    ├── abnormal_exit_detection.{h,cpp}
    └── process_recovery.{h,cpp}
```

A named mutex may support application-instance coordination, but it must not replace database concurrency control.

Named objects must use appropriate access controls and user or session scoping.

### 23\. Desktop sessions

```text
sessions/
├── session_coordinator.{h,cpp}
├── desktop_session_context.h
├── session_capabilities.{h,cpp}
├── lock/
│   ├── session_lock_observer.{h,cpp}
│   └── session_unlock_observer.{h,cpp}
├── switching/
│   ├── user_switch_observer.{h,cpp}
│   └── session_deactivation.{h,cpp}
├── remote/
│   ├── remote_desktop_context.{h,cpp}
│   └── remote_session_capabilities.{h,cpp}
├── logout/
│   └── session_logout_handler.{h,cpp}
└── restoration/
    ├── session_restoration.{h,cpp}
    └── session_validation.{h,cpp}
```

Windows local accounts, domain accounts, Microsoft Accounts and Vimbai identities shall remain distinct.

Windows login alone shall not grant access to Vimbai financial records.

### PART VII — WINDOWS AND DESKTOP INTEGRATION

### 24\. Window management

```text
windows/
├── window_coordinator.{h,cpp}
├── window_registry.{h,cpp}
├── window_context.h
├── creation/
│   ├── window_factory.{h,cpp}
│   └── flutter_window_factory.{h,cpp}
├── state/
│   ├── window_state.h
│   ├── window_preferences.{h,cpp}
│   └── window_restoration.{h,cpp}
├── multi_window/
│   ├── multi_window_coordinator.{h,cpp}
│   ├── window_engine_association.{h,cpp}
│   └── window_context_isolation.{h,cpp}
├── presentation/
│   ├── window_title.{h,cpp}
│   ├── window_appearance.{h,cpp}
│   ├── full_screen_coordinator.{h,cpp}
│   └── sensitive_window_policy.{h,cpp}
└── recovery/
    └── window_recovery.{h,cpp}
```

The existing `win32_window.cpp` shall remain the foundational native window implementation.

The existing `flutter_window.cpp` shall remain responsible for Flutter view hosting.

Multiple-window support must use supported Flutter engine and view lifecycle mechanisms.

Book window

Report window

Document window

### Coordinated application runtime

Independent authorised window contexts

### Authoritative financial persistence

### 25\. Desktop integration

```text
desktop/
├── desktop_coordinator.{h,cpp}
├── desktop_capabilities.{h,cpp}
├── shell/
│   ├── shell_integration.{h,cpp}
│   ├── explorer_integration.{h,cpp}
│   └── shell_activation.{h,cpp}
├── taskbar/
│   ├── taskbar_integration.{h,cpp}
│   ├── taskbar_progress.{h,cpp}
│   └── taskbar_privacy.{h,cpp}
├── tray/
│   ├── notification_area.{h,cpp}
│   ├── tray_menu.{h,cpp}
│   └── tray_privacy.{h,cpp}
├── jump_lists/
│   ├── jump_list_bridge.{h,cpp}
│   └── jump_list_privacy.{h,cpp}
├── menus/
│   ├── native_menu_bridge.{h,cpp}
│   └── menu_action_dispatch.{h,cpp}
└── appearance/
    ├── system_theme.{h,cpp}
    ├── dwm_integration.{h,cpp}
    └── appearance_observer.{h,cpp}
```

### 25.1 Native desktop capabilities

| Capability        | Responsibility                  |
| ----------------- | ------------------------------- |
| Taskbar           | Application status and progress |
| Notification area | Optional background status      |
| File Explorer     | Authorised document opening     |
| Jump Lists        | Privacy-controlled shortcuts    |
| Snap layouts      | Compatible window behaviour     |
| Virtual desktops  | Compatible presentation         |
| Dark mode         | System appearance               |
| Native menus      | Desktop actions                 |
| Full screen       | Window presentation             |
| Remote Desktop    | Compatible authorised operation |

Financial balances and sensitive document names shall not be exposed through taskbar previews or Jump Lists by default.

### 26\. Display management

```text
display/
├── display_coordinator.{h,cpp}
├── display_capabilities.{h,cpp}
├── monitors/
│   ├── monitor_discovery.{h,cpp}
│   ├── monitor_configuration.{h,cpp}
│   └── monitor_change_observer.{h,cpp}
├── dpi/
│   ├── dpi_awareness.{h,cpp}
│   ├── dpi_scaling.{h,cpp}
│   └── logical_coordinates.{h,cpp}
├── graphics/
│   ├── graphics_capabilities.{h,cpp}
│   ├── directx_capabilities.{h,cpp}
│   └── graphics_environment.{h,cpp}
└── recovery/
    ├── display_disconnection.{h,cpp}
    └── window_repositioning.{h,cpp}
```

The existing `PerMonitorV2` manifest setting shall be preserved.

Flutter shall remain responsible for application rendering. Windows-specific graphics integration must not create a competing renderer.

### PART VIII — NATIVE RUST ENGINE INTEGRATION

### 27\. Engine hosting

```text
engine/
├── native_engine_host.{h,cpp}
├── native_engine_state.h
├── native_engine_capabilities.{h,cpp}
├── loading/
│   ├── native_library_loader.{h,cpp}
│   ├── native_library_location.{h,cpp}
│   ├── secure_library_search.{h,cpp}
│   └── native_library_integrity.{h,cpp}
├── lifecycle/
│   ├── engine_initialisation.{h,cpp}
│   ├── engine_attachment.{h,cpp}
│   ├── engine_detachment.{h,cpp}
│   └── engine_shutdown.{h,cpp}
├── compatibility/
│   ├── engine_version.h
│   ├── abi_compatibility.{h,cpp}
│   └── contract_compatibility.{h,cpp}
├── invocation/
│   ├── engine_invocation.{h,cpp}
│   ├── engine_response.h
│   └── invocation_reference.h
└── recovery/
    ├── engine_failure.h
    └── engine_recovery.{h,cpp}
```

The existing Rust FFI architecture must be inspected before implementing this structure.

If Flutter already communicates directly with Rust through Dart FFI, the C++ host shall not introduce an unnecessary second financial invocation layer.

### 28\. Native integration directory

Relative to `apps/flutter/windows/`:

```text
native/
├── README.md
├── NATIVE-INTEGRATION-DESIGN.md
├── NATIVE-INTEGRATION-CONTRACT.md
├── ENGINE-REFERENCE.md
├── abi/
│   ├── supported_targets.toml
│   ├── exported_symbols.md
│   ├── calling_conventions.md
│   ├── memory_ownership.md
│   └── compatibility.md
├── headers/
│   └── README.md
├── libraries/
│   └── README.md
├── build/
│   ├── cargo_integration.md
│   ├── msvc_integration.md
│   ├── x64_build.md
│   └── arm64_build.md
├── packaging/
│   ├── dll_integration.md
│   ├── import_library_integration.md
│   ├── native_dependencies.md
│   └── native_artifact.schema.json
└── verification/
    ├── abi_conformance.md
    ├── symbol_verification.md
    ├── architecture_verification.md
    └── dependency_verification.md
```

### 29\. Processor architecture

| Architecture         | Rust target                | Proposed support         |
| -------------------- | -------------------------- | ------------------------ |
| x86-64               | x86_64-pc-windows-msvc     | Primary                  |
| ARM64                | aarch64-pc-windows-msvc    | Native support target    |
| 32-bit x86           | i686-pc-windows-msvc       | Conditional; not assumed |
| Emulated x64         | Compatible Windows on ARM  | Conditional fallback     |
| Future architectures | Verified supported targets | Extensible               |

The current Flutter build configuration falls back to `windows-x64`.

ARM64 support must be verified across Flutter, Rust, the Windows SDK, every native plugin and all packaged dependencies.

x86-64

Native Windows build

ARM64

Native Windows on ARM build

### Common financial architecture

Architecture-specific executable artifacts, identical financial semantics

### 30\. Native interoperability guarantees

| Concern             | Required guarantee                              |
| ------------------- | ----------------------------------------------- |
| ABI                 | Explicit version compatibility                  |
| Calling conventions | Correct platform-specific conventions           |
| Memory ownership    | Allocation and release by designated owner      |
| Native pointers     | Validated lifetime and bounds                   |
| Rust panics         | No unwinding across incompatible FFI boundaries |
| C++ exceptions      | Contained within approved boundaries            |
| Callbacks           | Explicit ownership and cancellation             |
| Monetary values     | Exact canonical representations                 |
| Errors              | Structured propagation                          |
| Operation identity  | Preserved across invocation                     |
| DLL loading         | Restricted trusted locations                    |
| Library provenance  | Independently verifiable                        |

The C++ host shall not perform financial arithmetic or implement accounting principles.

### PART IX — FLUTTER PLATFORM BRIDGE

### 31\. Bridge architecture

```text
bridge/
├── bridge_coordinator.{h,cpp}
├── bridge_registration.{h,cpp}
├── bridge_capabilities.{h,cpp}
├── channels/
│   ├── channel_registry.{h,cpp}
│   ├── method_channel_handler.{h,cpp}
│   ├── event_channel_handler.{h,cpp}
│   └── channel_lifecycle.{h,cpp}
├── requests/
│   ├── request_decoder.{h,cpp}
│   ├── request_validation.{h,cpp}
│   └── request_dispatch.{h,cpp}
├── responses/
│   ├── response_encoder.{h,cpp}
│   ├── response_delivery.{h,cpp}
│   └── error_mapping.{h,cpp}
├── events/
│   ├── native_event_bridge.{h,cpp}
│   └── event_subscription.{h,cpp}
└── compatibility/
    ├── bridge_version.h
    └── bridge_negotiation.{h,cpp}
```

Custom channels shall expose genuine Windows-specific capabilities.

Existing plugins must be reused where they already satisfy the requirement.

### 32\. Flutter-managed directory

```text
flutter/
├── CMakeLists.txt
├── generated_plugin_registrant.cc
├── generated_plugin_registrant.h
├── generated_plugins.cmake
├── README.md
└── ephemeral/                       # Generated; not committed
    ├── generated_config.cmake
    ├── flutter_windows.dll
    ├── flutter_windows.dll.lib
    ├── icudtl.dat
    ├── cpp_client_wrapper/
    └── .plugin_symlinks/
```

Flutter-generated files shall remain under Flutter tooling ownership.

Financial logic shall not be inserted into generated plugin registrants.

### PART X — CONCURRENCY AND EXECUTION

### 33\. Native execution

```text
execution/
├── platform_execution_coordinator.{h,cpp}
├── execution_context.h
├── dispatch/
│   ├── ui_thread_dispatcher.{h,cpp}
│   ├── native_callback_dispatcher.{h,cpp}
│   └── flutter_callback_dispatcher.{h,cpp}
├── concurrency/
│   ├── thread_affinity.{h,cpp}
│   ├── task_ownership.{h,cpp}
│   ├── thread_pool_bridge.{h,cpp}
│   └── concurrent_invocation_bridge.{h,cpp}
├── cancellation/
│   ├── cancellation_bridge.{h,cpp}
│   └── cancellation_result.h
├── asynchronous_io/
│   ├── overlapped_io_bridge.{h,cpp}
│   └── io_completion_bridge.{h,cpp}
└── isolation/
    ├── invocation_isolation.{h,cpp}
    └── window_context_isolation.{h,cpp}
```

### 34\. Execution responsibility

| Execution category               | Authority                        |
| -------------------------------- | -------------------------------- |
| Win32 window operations          | Owning UI thread                 |
| Flutter rendering                | Flutter engine                   |
| Native COM operations            | Appropriate COM apartment        |
| Native callbacks                 | Approved platform dispatcher     |
| Financial processing             | Rust runtime                     |
| Transaction concurrency          | Ledger and database components   |
| Distributed processing           | Runtime                          |
| Financial operation cancellation | Authoritative operation contract |
| Organisation isolation           | Security and runtime             |

Windows thread pools and asynchronous I/O facilities may support native integrations.

They shall not create a second authoritative financial scheduler.

The host must distinguish cancellation of a user-interface request from cancellation of an authoritative financial operation.

### PART XI — BACKGROUND EXECUTION

### 35\. Background architecture

```text
background/
├── background_coordinator.{h,cpp}
├── background_capabilities.{h,cpp}
├── scheduling/
│   ├── background_activity_bridge.{h,cpp}
│   ├── deferred_work_signal.{h,cpp}
│   └── background_cancellation.{h,cpp}
├── activity/
│   ├── process_activity_coordinator.{h,cpp}
│   ├── background_activity_lifetime.{h,cpp}
│   └── execution_state_bridge.{h,cpp}
├── startup/
│   ├── optional_startup_integration.{h,cpp}
│   └── startup_consent.{h,cpp}
├── services/
│   ├── service_capabilities.{h,cpp}
│   ├── optional_service_bridge.{h,cpp}
│   └── service_lifecycle.{h,cpp}
├── constraints/
│   ├── power_constraints.h
│   ├── network_constraints.h
│   └── resource_constraints.h
└── recovery/
    ├── interrupted_background_work.{h,cpp}
    └── background_restoration.{h,cpp}
```

Windows Task Scheduler, packaged background capabilities or Windows Services may be considered where justified.

A Windows Service must not be introduced merely to keep the desktop application running.

Any separately deployed service shall have its own approved security boundary, lifecycle and installation consent.

### PART XII — INTER-PROCESS COMMUNICATION

### 36\. IPC architecture

```text
ipc/
├── ipc_coordinator.{h,cpp}
├── ipc_capabilities.{h,cpp}
├── named_pipes/
│   ├── named_pipe_bridge.{h,cpp}
│   ├── pipe_connection.{h,cpp}
│   ├── pipe_access_control.{h,cpp}
│   └── pipe_peer_evidence.{h,cpp}
├── local_connections/
│   ├── local_connection_context.h
│   └── local_transport_capabilities.{h,cpp}
├── activation/
│   ├── instance_activation_bridge.{h,cpp}
│   └── activation_request.h
├── messages/
│   ├── ipc_request.h
│   ├── ipc_response.h
│   └── ipc_message_validation.{h,cpp}
└── security/
    ├── peer_identity_evidence.{h,cpp}
    ├── peer_authorisation_bridge.{h,cpp}
    └── ipc_resource_policy.{h,cpp}
```

IPC shall be introduced only where an actual process-separation requirement exists.

Named pipes shall have explicit access controls, bounded message handling and authenticated peer context where applicable.

The application must not expose an unauthenticated local financial command interface.

### PART XIII — SECURITY AND ZERO TRUST

### 37\. Native security architecture

```text
security/
├── windows_security_coordinator.{h,cpp}
├── security_capabilities.{h,cpp}
├── security_status.h
├── credentials/
│   ├── credential_provider.{h,cpp}
│   ├── credential_reference.h
│   ├── protected_credential_store.{h,cpp}
│   └── credential_invalidation.{h,cpp}
├── dpapi/
│   ├── dpapi_provider.{h,cpp}
│   ├── dpapi_protection_context.h
│   └── dpapi_error_mapping.{h,cpp}
├── credential_manager/
│   ├── credential_manager_bridge.{h,cpp}
│   └── credential_manager_reference.h
├── cryptography/
│   ├── cng_provider_bridge.{h,cpp}
│   ├── key_storage_provider.{h,cpp}
│   └── native_key_reference.h
├── hardware/
│   ├── hardware_security_capabilities.{h,cpp}
│   ├── tpm/
│   │   ├── tpm_capabilities.{h,cpp}
│   │   ├── tpm_key_provider.{h,cpp}
│   │   └── tpm_key_reference.h
│   ├── smart_cards/
│   │   ├── smart_card_bridge.{h,cpp}
│   │   └── smart_card_capabilities.{h,cpp}
│   └── security_keys/
│       ├── webauthn_bridge.{h,cpp}
│       └── security_key_capabilities.{h,cpp}
├── authentication/
│   ├── windows_hello_bridge.{h,cpp}
│   ├── authentication_request.h
│   ├── authentication_result.h
│   └── authentication_evidence.h
├── access_control/
│   ├── access_token_context.{h,cpp}
│   ├── security_identifier.{h,cpp}
│   ├── security_descriptor.{h,cpp}
│   └── filesystem_acl.{h,cpp}
├── integrity/
│   ├── application_integrity.{h,cpp}
│   ├── native_library_integrity.{h,cpp}
│   ├── authenticode_verification.{h,cpp}
│   └── installation_evidence.{h,cpp}
├── isolation/
│   ├── process_security_context.{h,cpp}
│   ├── integrity_level_evidence.{h,cpp}
│   └── app_container_capabilities.{h,cpp}
├── transport/
│   ├── windows_trust_bridge.{h,cpp}
│   ├── certificate_trust_evidence.h
│   └── trust_configuration.{h,cpp}
└── verification/
    ├── security_self_check.{h,cpp}
    └── security_diagnostics.{h,cpp}
```

### 38\. Windows credential protection

| Technology         | Proposed responsibility                            |
| ------------------ | -------------------------------------------------- |
| DPAPI              | Approved local secret protection                   |
| Credential Manager | Applicable credential storage                      |
| CNG                | Approved native cryptographic provider integration |
| TPM                | Optional hardware-protected keys                   |
| Windows Hello      | Authentication evidence                            |
| WebAuthn           | Compatible authentication mechanisms               |
| Smart cards        | Enterprise authentication evidence                 |
| Windows ACLs       | Local resource access restrictions                 |
| BitLocker          | Optional device-level storage protection           |

These technologies shall complement the authoritative Vimbai security architecture.

They shall not establish an independent security policy engine.

### 39\. DPAPI

DPAPI integration shall support appropriately scoped protection of applicable local credentials.

The design must account for user-profile availability, machine scope, credential migration and recovery.

Machine-scoped protection shall not be treated as equivalent to user-specific access control.

Book encryption keys shall remain governed by the existing authoritative key architecture.

### 40\. TPM integration

The Trusted Platform Module shall be an optional hardware capability.

Potential uses include approved device keys, hardware-backed signing and device security evidence.

Computers without compatible TPM hardware shall use approved alternative providers where permitted.

The Windows host must not invent its own cryptographic algorithms or financial key hierarchy.

### 41\. Windows Hello

User requests protected operation

Authoritative security policy evaluates request

Windows Hello presents approved authentication challenge

Authentication evidence returned

Authoritative security policy evaluates evidence

Operation permitted, denied or requires additional approval

Windows Hello may provide local authentication or cryptographic authentication evidence.

It shall not independently authorise access to financial records, transaction posting or organisation administration.

### 42\. Windows security hardening

| Control                            | Required policy                           |
| ---------------------------------- | ----------------------------------------- |
| User Account Control               | Normal application runs without elevation |
| DEP                                | Verify applicable executable protection   |
| ASLR                               | Verify applicable executable protection   |
| Control Flow Guard                 | Enable where compatible                   |
| Hardware-enforced stack protection | Assess compatible support                 |
| DLL search paths                   | Restrict to trusted locations             |
| Authenticode                       | Production artifact signing               |
| Windows ACLs                       | Least-privilege resource access           |
| AppContainer                       | Conditional compatibility assessment      |
| Windows Defender                   | Maintain compatibility                    |
| Enterprise application control     | Support approved deployment policies      |

MSIX packaging alone shall not be represented as establishing full AppContainer isolation.

### PART XIV — EXECUTABLE MANIFEST AND PERMISSIONS

### 43\. Manifest architecture

The existing `runner.exe.manifest` shall remain the authoritative native executable manifest.

Proposed additions shall be reconciled with actual application requirements.

| Manifest capability                | Proposed policy                              |
| ---------------------------------- | -------------------------------------------- |
| PerMonitorV2                       | Preserve                                     |
| Windows compatibility declarations | Verify against support matrix                |
| requestedExecutionLevel            | Explicit asInvoker for ordinary execution    |
| uiAccess                           | Disabled unless separately justified         |
| Long-path awareness                | Enable after dependency verification         |
| Common Controls                    | Conditional native integration               |
| Package capabilities               | Declare only in applicable package manifests |

### 44\. Permissions

```text
permissions/
├── permission_coordinator.{h,cpp}
├── permission_registry.{h,cpp}
├── permission_request.h
├── permission_result.h
├── capabilities/
│   ├── camera_permission.{h,cpp}
│   ├── microphone_permission.{h,cpp}
│   ├── notification_permission.{h,cpp}
│   ├── file_access_permission.{h,cpp}
│   └── peripheral_permission.{h,cpp}
└── recovery/
    ├── permission_denied.h
    └── permission_revoked.{h,cpp}
```

Windows desktop privacy settings, operating-system access controls and packaged application capabilities have different enforcement models.

The application shall accurately represent those differences.

It must not request administrator privileges simply to avoid implementing appropriate resource permissions.

### PART XV — IDENTITY AND PRIVACY

### 45\. Identity

```text
identity/
├── device_identity_bridge.{h,cpp}
├── installation_identity_bridge.{h,cpp}
├── identity_evidence_bridge.{h,cpp}
├── authentication/
│   ├── authentication_session_bridge.{h,cpp}
│   └── native_authentication_context.h
├── enterprise/
│   ├── domain_identity_evidence.{h,cpp}
│   └── enterprise_identity_bridge.{h,cpp}
├── sessions/
│   ├── session_lifecycle_bridge.{h,cpp}
│   └── session_invalidation.{h,cpp}
└── recovery/
    ├── device_reenrolment.{h,cpp}
    └── identity_recovery_bridge.{h,cpp}
```

Windows Security Identifiers may describe operating-system security principals but shall not replace authoritative Vimbai identities.

Machine identifiers and hardware serial numbers shall not be collected unnecessarily.

### 46\. Privacy

```text
privacy/
├── privacy_coordinator.{h,cpp}
├── data_disclosure_policy.{h,cpp}
├── presentation/
│   ├── sensitive_window_policy.{h,cpp}
│   ├── taskbar_preview_privacy.{h,cpp}
│   ├── clipboard_privacy.{h,cpp}
│   └── recent_document_privacy.{h,cpp}
├── consent/
│   ├── consent_reference.h
│   └── permission_disclosure.{h,cpp}
├── diagnostics/
│   ├── diagnostic_redaction.{h,cpp}
│   └── diagnostic_consent.{h,cpp}
└── deletion/
    ├── local_data_deletion_bridge.{h,cpp}
    └── temporary_data_cleanup.{h,cpp}
```

Compatible Windows display-affinity protections may reduce certain forms of screen capture.

They must not be represented as absolute protection against screenshots, privileged software or external recording.

### PART XVI — STORAGE AND FILESYSTEM INTEGRATION

### 47\. Storage architecture

```text
storage/
├── windows_storage_coordinator.{h,cpp}
├── storage_capabilities.{h,cpp}
├── storage_status.h
├── paths/
│   ├── known_folder_paths.{h,cpp}
│   ├── application_data_paths.{h,cpp}
│   ├── cache_paths.{h,cpp}
│   ├── temporary_paths.{h,cpp}
│   └── installation_paths.{h,cpp}
├── filesystem/
│   ├── filesystem_capabilities.{h,cpp}
│   ├── filesystem_identity.{h,cpp}
│   ├── filesystem_constraints.{h,cpp}
│   ├── long_path_support.{h,cpp}
│   └── file_sharing_semantics.{h,cpp}
├── protection/
│   ├── protected_storage_bridge.{h,cpp}
│   ├── secure_directory_creation.{h,cpp}
│   ├── file_access_validation.{h,cpp}
│   └── reparse_point_policy.{h,cpp}
├── capacity/
│   ├── available_storage.{h,cpp}
│   ├── storage_pressure.{h,cpp}
│   └── storage_constraint_bridge.{h,cpp}
├── removable/
│   ├── volume_discovery.{h,cpp}
│   ├── external_volume_policy.{h,cpp}
│   └── volume_disconnect_signal.{h,cpp}
├── network/
│   ├── network_volume_discovery.{h,cpp}
│   └── network_storage_capabilities.{h,cpp}
├── backup/
│   ├── backup_location_bridge.{h,cpp}
│   ├── volume_snapshot_capabilities.{h,cpp}
│   └── restore_detection.{h,cpp}
├── cleanup/
│   ├── temporary_file_cleanup.{h,cpp}
│   └── reconstructable_cache_cleanup.{h,cpp}
└── recovery/
    ├── storage_unavailable.h
    ├── interrupted_file_operation.{h,cpp}
    └── storage_recovery_bridge.{h,cpp}
```

### 48\. Windows storage locations

| Location                  | Responsibility                                |
| ------------------------- | --------------------------------------------- |
| Local AppData             | Approved persistent local application data    |
| Roaming AppData           | Explicitly approved non-sensitive preferences |
| ProgramData               | Justified shared machine configuration        |
| Program Files             | Installed application binaries                |
| Temporary directory       | Bounded temporary resources                   |
| Windows Registry          | Applicable native configuration               |
| User-selected directories | Authorised import and export                  |
| External volumes          | Approved portable resources                   |

Financial databases shall not be stored inside the application installation directory.

Paths shall be resolved through supported Windows Known Folder APIs or approved existing Flutter abstractions.

### 49\. Filesystem compatibility

| Filesystem or environment | Required consideration                       |
| ------------------------- | -------------------------------------------- |
| NTFS                      | Primary storage candidate                    |
| ReFS                      | Conditional database compatibility           |
| exFAT                     | Removable storage assessment                 |
| FAT32                     | Filesystem capability restrictions           |
| SMB                       | Explicit locking and durability verification |
| UNC paths                 | Controlled network access                    |
| OneDrive directories      | Restrict live authoritative databases        |
| Encrypted volumes         | Compatible protected storage                 |
| Read-only volumes         | Explicit capability restrictions             |

The Windows host shall account for file sharing modes, reparse points, symbolic links, junctions, alternate data streams, reserved filenames, case handling and long paths.

It must not rely on simple string-prefix comparisons to establish secure filesystem containment.

### 50\. Windows backup integration

Volume Shadow Copy Service and Windows backup facilities may provide supporting capabilities.

They shall not replace authoritative database backup, recovery and consistency mechanisms.

A copied live database must not automatically be treated as a verified financial backup.

### 51\. Existing Flutter persistence reconciliation

The actual Flutter dependency declaration includes `sqflite`, `path_provider`, `shared_preferences`, `pointycastle` and a development dependency on `sqflite_common_ffi`.

Before implementing Windows persistence integration, every relevant consumer must be classified.

| Data category            | Required authority                    |
| ------------------------ | ------------------------------------- |
| UI preferences           | Flutter presentation                  |
| Reconstructable cache    | Approved cache architecture           |
| Temporary import staging | Approved document processing          |
| Financial records        | Authoritative database adapters       |
| Book encryption keys     | Authoritative key architecture        |
| Credentials              | Approved protected credential storage |
| Synchronisation state    | Authoritative synchronisation         |
| Financial calculations   | Authoritative financial components    |

There must not be two independent authoritative financial databases.

### PART XVII — CONNECTIVITY, OFFLINE AND SELF-HOSTING

### 52\. Connectivity

```text
connectivity/
├── connectivity_bridge.{h,cpp}
├── network_state.h
├── network_capabilities.{h,cpp}
├── existing_plugins/
│   └── connectivity_plus_integration.md
├── discovery/
│   ├── network_interface_discovery.{h,cpp}
│   └── network_change_observer.{h,cpp}
├── constraints/
│   ├── metered_connection.{h,cpp}
│   ├── network_cost.{h,cpp}
│   └── network_availability.{h,cpp}
├── local_network/
│   ├── local_network_capabilities.{h,cpp}
│   └── local_service_discovery.{h,cpp}
├── proxy/
│   ├── system_proxy_configuration.{h,cpp}
│   └── enterprise_proxy_bridge.{h,cpp}
├── trust/
│   ├── windows_certificate_store.{h,cpp}
│   ├── private_ca_configuration.{h,cpp}
│   └── connection_security_context.h
└── recovery/
    ├── connectivity_loss.{h,cpp}
    └── connectivity_restoration.{h,cpp}
```

The existing `connectivity_plus` plugin shall remain the first integration considered.

Additional native networking capabilities must address demonstrated gaps.

Network availability does not establish that a particular server is reachable, authenticated or healthy.

### 53\. Self-hosting

| Environment                   | Required behaviour                           |
| ----------------------------- | -------------------------------------------- |
| Completely offline            | Authorised local execution                   |
| Local network                 | Approved secure communication                |
| Private certificate authority | Explicit scoped trust                        |
| Enterprise VPN                | Compatible connectivity                      |
| Enterprise proxy              | Approved proxy integration                   |
| Metered connection            | Resource-aware synchronisation               |
| Restricted network            | Graceful capability degradation              |
| Federated installation        | Existing authoritative federation interfaces |

Self-hosting must not require globally disabling certificate verification.

### 54\. Offline integration

```text
offline/
├── offline_environment.{h,cpp}
├── offline_capability_bridge.{h,cpp}
├── offline_availability.h
├── local_execution_bridge.{h,cpp}
├── deferred/
│   ├── deferred_execution_signal.h
│   └── deferred_execution_status.h
└── restoration/
    ├── offline_startup.{h,cpp}
    └── offline_recovery.{h,cpp}
```

### 55\. Synchronisation integration

```text
synchronisation/
├── synchronisation_bridge.{h,cpp}
├── synchronisation_status.h
├── triggers/
│   ├── connectivity_trigger.{h,cpp}
│   ├── startup_trigger.{h,cpp}
│   ├── background_trigger.{h,cpp}
│   └── user_initiated_trigger.{h,cpp}
├── constraints/
│   ├── network_constraints.h
│   ├── power_constraints.h
│   └── storage_constraints.h
└── recovery/
    ├── interrupted_synchronisation.{h,cpp}
    └── synchronisation_resumption.{h,cpp}
```

The Windows host shall not implement a competing replication protocol, financial conflict-resolution algorithm or independent transaction queue.

### PART XVIII — NOTIFICATIONS

### 56\. Notification integration

```text
notifications/
├── notification_coordinator.{h,cpp}
├── notification_capabilities.{h,cpp}
├── providers/
│   ├── windows_notification_provider.{h,cpp}
│   ├── packaged_notification_provider.{h,cpp}
│   └── provider_availability.{h,cpp}
├── delivery/
│   ├── notification_delivery.{h,cpp}
│   ├── notification_update.{h,cpp}
│   └── notification_cancellation.{h,cpp}
├── actions/
│   ├── notification_action_handler.{h,cpp}
│   └── notification_action_validation.{h,cpp}
├── privacy/
│   ├── notification_redaction.{h,cpp}
│   └── notification_visibility_policy.{h,cpp}
└── recovery/
    └── notification_provider_unavailable.h
```

Native Windows notifications shall be supported through compatible packaged or unpackaged application mechanisms.

Notification actions must undergo authoritative validation before invoking protected operations.

Microsoft push-notification infrastructure shall not be a mandatory dependency for local financial execution.

### PART XIX — MULTIMODAL CAPTURE AND STREAMING

### 57\. Capture architecture

```text
capture/
├── capture_coordinator.{h,cpp}
├── capture_capabilities.{h,cpp}
├── capture_result.h
├── camera/
│   ├── camera_provider_bridge.{h,cpp}
│   ├── camera_discovery.{h,cpp}
│   ├── camera_session.{h,cpp}
│   └── camera_interruption.{h,cpp}
├── audio/
│   ├── recording_plugin_integration.md
│   ├── audio_capabilities.{h,cpp}
│   ├── audio_device_observer.{h,cpp}
│   └── audio_interruption.{h,cpp}
├── video/
│   ├── video_capture_bridge.{h,cpp}
│   └── video_stream_access.{h,cpp}
├── scanner/
│   ├── scanner_provider_bridge.{h,cpp}
│   ├── scanner_discovery.{h,cpp}
│   └── scanned_document_access.{h,cpp}
├── providers/
│   ├── media_foundation_bridge.{h,cpp}
│   ├── windows_image_acquisition.{h,cpp}
│   └── optional_twain_provider.{h,cpp}
├── streams/
│   ├── capture_stream_reference.h
│   ├── capture_stream_bridge.{h,cpp}
│   └── capture_stream_cancellation.{h,cpp}
└── temporary/
    ├── capture_temporary_storage.{h,cpp}
    └── capture_cleanup.{h,cpp}
```

### 58\. Native capture technologies

| Technology                     | Potential responsibility               |
| ------------------------------ | -------------------------------------- |
| Existing record_windows plugin | Audio recording                        |
| Media Foundation               | Camera and audiovisual capture         |
| WASAPI                         | Applicable audio capabilities          |
| Windows Image Acquisition      | Document scanners                      |
| TWAIN                          | Conditional scanner compatibility      |
| Existing file selector         | Document and image import              |
| Windows OCR facilities         | Optional approved recognition provider |

Recognition providers must integrate with the authoritative multimodal architecture.

The Windows host shall not implement an independent OCR interpretation pipeline or financial classification system.

Camera

Audio

Scanner

### Windows capture integration

Device access, permissions and streaming

### Authoritative multimodal architecture

Recognition, extraction and interpretation

### User review and financial processing

### PART XX — DOCUMENTS, SHARING AND PRINTING

### 59\. Documents

```text
documents/
├── document_coordinator.{h,cpp}
├── document_metadata.h
├── selection/
│   ├── file_selector_integration.md
│   ├── open_dialog_bridge.{h,cpp}
│   ├── save_dialog_bridge.{h,cpp}
│   └── document_access_reference.h
├── access/
│   ├── document_access_validation.{h,cpp}
│   └── document_permission.h
├── types/
│   ├── file_type_bridge.{h,cpp}
│   └── supported_document_types.{h,cpp}
├── streaming/
│   ├── document_input_stream.{h,cpp}
│   ├── document_output_stream.{h,cpp}
│   └── document_stream_cancellation.{h,cpp}
├── drag_drop/
│   ├── ole_drop_target.{h,cpp}
│   ├── document_drop_handler.{h,cpp}
│   └── dropped_content_validation.{h,cpp}
├── preview/
│   ├── native_preview_bridge.{h,cpp}
│   └── preview_privacy_policy.{h,cpp}
└── recovery/
    ├── document_unavailable.h
    └── interrupted_document_access.{h,cpp}
```

The existing `file_selector_windows` plugin shall be reused wherever sufficient.

Large financial documents must support bounded streaming rather than mandatory whole-file memory loading.

### 60\. Sharing

```text
sharing/
├── sharing_coordinator.{h,cpp}
├── sharing_request.h
├── sharing_result.h
├── outgoing/
│   ├── native_sharing_bridge.{h,cpp}
│   ├── export_document_bridge.{h,cpp}
│   └── external_application_bridge.{h,cpp}
├── incoming/
│   ├── incoming_document_handler.{h,cpp}
│   └── incoming_content_validation.{h,cpp}
└── cleanup/
    └── shared_content_cleanup.{h,cpp}
```

Native sharing shall require explicit authorised disclosure.

Windows cloud-sharing capabilities must remain optional.

### 61\. Printing

```text
printing/
├── print_coordinator.{h,cpp}
├── print_request.h
├── print_result.h
├── providers/
│   ├── windows_print_bridge.{h,cpp}
│   ├── print_spooler_bridge.{h,cpp}
│   └── print_dialog_bridge.{h,cpp}
├── devices/
│   ├── printer_discovery.{h,cpp}
│   └── printer_capabilities.{h,cpp}
├── presentation/
│   ├── print_preview_bridge.{h,cpp}
│   └── page_configuration.h
└── recovery/
    ├── print_failure.h
    └── interrupted_print.{h,cpp}
```

Financial statements, invoices, reports and receipts shall be generated by their authoritative components.

The Windows host shall coordinate native preview, printer selection and printing only.

### PART XXI — LINKS AND APPLICATION ACTIVATION

### 62\. External activation

```text
links/
├── link_coordinator.{h,cpp}
├── link_validation.{h,cpp}
├── protocol_activation_bridge.{h,cpp}
├── activation/
│   ├── application_activation.{h,cpp}
│   ├── document_activation.{h,cpp}
│   └── command_line_activation.{h,cpp}
├── routing/
│   ├── link_routing_bridge.{h,cpp}
│   └── authentication_routing.{h,cpp}
└── security/
    ├── untrusted_link_handling.{h,cpp}
    └── link_scope_validation.{h,cpp}
```

Command-line arguments, custom URI schemes, File Explorer activation and dropped files shall be treated as untrusted input.

The existing argument forwarding in `main.cpp` and `utils.cpp` shall be reconciled with this requirement.

Opening an external document shall not automatically authorise financial posting.

### PART XXII — ACCESSIBILITY, LOCALISATION AND INPUT

### 63\. Accessibility

```text
accessibility/
├── accessibility_capabilities.{h,cpp}
├── accessibility_settings_bridge.{h,cpp}
├── ui_automation_bridge.{h,cpp}
├── narrator_capabilities.{h,cpp}
├── high_contrast_bridge.{h,cpp}
├── text_scaling_bridge.{h,cpp}
├── reduced_motion_bridge.{h,cpp}
├── keyboard_accessibility.{h,cpp}
└── accessibility_diagnostics.{h,cpp}
```

The Windows application shall support compatible accessibility technologies, including Narrator, UI Automation, keyboard navigation, high-contrast settings and screen magnification.

Flutter remains responsible for application accessibility semantics.

### 64\. Localisation

```text
localisation/
├── locale_bridge.{h,cpp}
├── locale_change_observer.{h,cpp}
├── time_zone_bridge.{h,cpp}
├── regional_settings_bridge.{h,cpp}
├── calendar_settings_bridge.{h,cpp}
├── layout_direction_bridge.{h,cpp}
└── native_resource_localisation.{h,cpp}
```

Windows regional settings shall influence presentation without silently altering financial calculations, historical transaction dates or authoritative accounting periods.

### 65\. Input

```text
input/
├── input_capabilities.{h,cpp}
├── keyboard/
│   ├── keyboard_bridge.{h,cpp}
│   ├── keyboard_shortcuts.{h,cpp}
│   └── keyboard_layout.{h,cpp}
├── pointer/
│   ├── pointer_bridge.{h,cpp}
│   └── pointer_capabilities.{h,cpp}
├── touch/
│   ├── touch_capabilities.{h,cpp}
│   └── gesture_integration.{h,cpp}
├── pen/
│   ├── pen_capabilities.{h,cpp}
│   └── pen_input_bridge.{h,cpp}
├── text/
│   ├── input_method_bridge.{h,cpp}
│   └── text_input_capabilities.{h,cpp}
└── clipboard/
    ├── clipboard_bridge.{h,cpp}
    └── sensitive_clipboard_policy.{h,cpp}
```

Global keyboard monitoring shall not be introduced merely to support ordinary application shortcuts.

### PART XXIII — DEVICES AND PERIPHERALS

### 66\. Device capabilities

```text
devices/
├── device_capabilities.{h,cpp}
├── device_profile.h
├── hardware_discovery.{h,cpp}
├── operating_system_discovery.{h,cpp}
├── architecture/
│   ├── architecture_detection.{h,cpp}
│   ├── x64_capabilities.{h,cpp}
│   ├── arm64_capabilities.{h,cpp}
│   └── emulation_environment.{h,cpp}
├── graphics/
│   ├── graphics_capabilities.{h,cpp}
│   └── rendering_environment.{h,cpp}
└── configuration/
    ├── device_configuration.h
    └── configuration_change_observer.{h,cpp}
```

### 67\. Peripheral integration

```text
peripherals/
├── peripheral_coordinator.{h,cpp}
├── peripheral_capabilities.{h,cpp}
├── discovery/
│   ├── peripheral_discovery.{h,cpp}
│   └── device_change_observer.{h,cpp}
├── usb/
│   ├── usb_device_capabilities.{h,cpp}
│   └── usb_device_bridge.{h,cpp}
├── hid/
│   ├── hid_device_bridge.{h,cpp}
│   └── hid_device_capabilities.{h,cpp}
├── bluetooth/
│   ├── bluetooth_capabilities.{h,cpp}
│   └── bluetooth_device_bridge.{h,cpp}
├── barcode/
│   ├── barcode_scanner_bridge.{h,cpp}
│   └── barcode_input_reference.h
├── weighing/
│   ├── weighing_device_bridge.{h,cpp}
│   └── measurement_evidence.h
├── serial/
│   ├── serial_device_bridge.{h,cpp}
│   └── serial_device_capabilities.{h,cpp}
├── printing/
│   ├── receipt_printer_bridge.{h,cpp}
│   └── label_printer_bridge.{h,cpp}
├── security_tokens/
│   ├── security_token_discovery.{h,cpp}
│   └── token_connection_signal.h
└── recovery/
    ├── peripheral_disconnected.h
    └── peripheral_reconnection.{h,cpp}
```

### 68\. Target peripheral capabilities

| Peripheral                | Intended responsibility             |
| ------------------------- | ----------------------------------- |
| Barcode scanner           | Product and document identification |
| Receipt printer           | Authorised receipt printing         |
| Label printer             | Inventory and catalogue labels      |
| Document scanner          | Financial document capture          |
| Electronic weighing scale | Measurement evidence                |
| Smart card reader         | Authentication evidence             |
| Hardware security key     | Protected authentication            |
| External camera           | Multimodal capture                  |
| External microphone       | Audio capture                       |
| External storage          | Approved data access                |
| Serial device             | Industry-specific integration       |
| Bluetooth device          | Approved peripheral communication   |
| Touchscreen               | Application interaction             |
| Signature pad             | Signature capture evidence          |

The Windows host shall not implement inventory valuation, measurement conversion, financial approval semantics or transaction posting rules.

### PART XXIV — POWER AND RESOURCE MANAGEMENT

### 69\. Power management

```text
power/
├── power_coordinator.{h,cpp}
├── power_state.h
├── battery/
│   ├── battery_state.{h,cpp}
│   ├── charging_state.{h,cpp}
│   └── power_source_bridge.{h,cpp}
├── thermal/
│   ├── thermal_capabilities.{h,cpp}
│   └── thermal_constraint_bridge.{h,cpp}
├── sleep/
│   ├── system_suspend_observer.{h,cpp}
│   ├── system_resume_observer.{h,cpp}
│   └── sleep_activity_policy.{h,cpp}
├── efficiency/
│   ├── battery_saver_bridge.{h,cpp}
│   ├── power_throttling_bridge.{h,cpp}
│   └── power_aware_work.{h,cpp}
└── recovery/
    └── power_restoration_signal.h
```

### 70\. Resource management

```text
resources_management/
├── resource_coordinator.{h,cpp}
├── resource_profile.h
├── memory/
│   ├── memory_capacity.{h,cpp}
│   ├── memory_pressure_observer.{h,cpp}
│   └── memory_constraint_bridge.{h,cpp}
├── processing/
│   ├── processor_capacity.{h,cpp}
│   ├── processor_topology.{h,cpp}
│   ├── processor_constraints.h
│   └── runtime_processing_signal.h
├── storage/
│   ├── storage_pressure_observer.{h,cpp}
│   └── storage_constraint_bridge.{h,cpp}
├── graphics/
│   ├── graphics_resource_profile.h
│   └── rendering_constraint_bridge.{h,cpp}
└── adaptation/
    ├── resource_profile_discovery.{h,cpp}
    └── runtime_resource_signal.h
```

### 71\. Adaptive execution

| Device condition           | Required behaviour                   |
| -------------------------- | ------------------------------------ |
| Low battery                | Reduce discretionary workloads       |
| Battery Saver              | Adapt optional background activity   |
| Limited memory             | Release reconstructable caches       |
| Limited processor capacity | Reduce discretionary concurrency     |
| High-capacity workstation  | Permit resource-aware expansion      |
| Thermal constraints        | Reduce optional intensive workloads  |
| Storage exhaustion         | Refuse unsafe writes                 |
| Metered connection         | Reduce discretionary transfers       |
| Intermittent electricity   | Preserve interruption-safe execution |
| System suspension          | Coordinate safe interruption         |
| System resume              | Restore approved execution           |

The application shall adapt to actual device resources rather than imposing arbitrary universal financial capacity limits.

Operating-system and hardware limits remain legitimate constraints and must be handled explicitly.

No power-saving decision shall compromise financial integrity.

### PART XXV — ENTERPRISE AND MANAGED WINDOWS DEVICES

### 72\. Enterprise integration

```text
enterprise/
├── enterprise_capabilities.{h,cpp}
├── managed_configuration_bridge.{h,cpp}
├── managed_installation_context.h
├── configuration/
│   ├── group_policy_bridge.{h,cpp}
│   ├── managed_registry_configuration.{h,cpp}
│   ├── enterprise_endpoint_configuration.{h,cpp}
│   └── managed_restrictions.h
├── identity/
│   ├── active_directory_evidence.{h,cpp}
│   ├── enterprise_identity_evidence.h
│   └── authentication_provider_bridge.{h,cpp}
├── security/
│   ├── managed_certificate_bridge.{h,cpp}
│   ├── enterprise_policy_evidence.h
│   └── managed_data_boundary.{h,cpp}
├── deployment/
│   ├── managed_deployment_context.h
│   ├── installation_policy.{h,cpp}
│   └── package_management_bridge.{h,cpp}
├── workstations/
│   ├── shared_workstation_policy.{h,cpp}
│   ├── workstation_session_bridge.{h,cpp}
│   └── restricted_session_cleanup.{h,cpp}
└── remote/
    ├── remote_desktop_capabilities.{h,cpp}
    └── virtual_desktop_environment.{h,cpp}
```

### 73\. Enterprise capabilities

| Technology or environment            | Proposed integration                         |
| ------------------------------------ | -------------------------------------------- |
| Active Directory                     | Approved identity evidence                   |
| Microsoft Entra ID                   | Optional approved authentication integration |
| Group Policy                         | Managed configuration                        |
| Microsoft Intune                     | Managed deployment compatibility             |
| Windows Defender Application Control | Application trust compatibility              |
| AppLocker                            | Enterprise execution policies                |
| Remote Desktop Services              | Compatible authorised sessions               |
| Virtual desktop infrastructure       | Isolated application operation               |
| Air-gapped workstations              | Offline installation and execution           |

Vimbai shall not become an independent device-management platform.

Enterprise workstation administration must not automatically grant access to unrelated personal or organisational Books.

### PART XXVI — RESILIENCE AND RECOVERY

### 74\. Recovery architecture

```text
recovery/
├── windows_recovery_coordinator.{h,cpp}
├── recovery_state.h
├── recovery_result.h
├── process/
│   ├── process_termination_recovery.{h,cpp}
│   ├── interrupted_session_recovery.{h,cpp}
│   └── abnormal_exit_detection.{h,cpp}
├── engine/
│   ├── native_engine_recovery.{h,cpp}
│   └── engine_availability_recovery.{h,cpp}
├── storage/
│   ├── storage_recovery_bridge.{h,cpp}
│   └── storage_availability_recovery.{h,cpp}
├── operations/
│   ├── pending_operation_reference.h
│   ├── operation_outcome_resolution.{h,cpp}
│   └── interrupted_operation_recovery.{h,cpp}
├── power/
│   ├── unexpected_power_loss.{h,cpp}
│   └── resume_recovery.{h,cpp}
├── credentials/
│   ├── credential_recovery.{h,cpp}
│   └── credential_availability_recovery.{h,cpp}
└── diagnostics/
    ├── recovery_evidence.h
    └── recovery_failure.h
```

### 75\. Financial operation recovery

User submits financial operation

Windows crashes, application terminates or computer loses power

Restore authoritative runtime

### Resolve authoritative operation outcome

Committed

Display existing result

Not committed

Authorised safe retry

Indeterminate

Reconcile before retry

A lost response does not establish that a financial operation failed.

The Windows host shall never blindly repeat a financial command following a timeout, process crash or system restart.

### 76\. Failure isolation

| Failure                       | Required isolation                              |
| ----------------------------- | ----------------------------------------------- |
| Printer unavailable           | Printing                                        |
| Camera unavailable            | Camera capture                                  |
| Microphone unavailable        | Audio capture                                   |
| Windows Hello unavailable     | Applicable authentication                       |
| TPM unavailable               | Applicable hardware security                    |
| Notification failure          | Notification delivery                           |
| External volume disconnected  | Affected storage operation                      |
| One window fails              | Affected presentation context where recoverable |
| One Book fails                | Authoritative Book-specific isolation           |
| Network failure               | Connected operations                            |
| Native engine failure         | Safe financial execution restriction            |
| Database corruption           | Authoritative recovery                          |
| Microsoft service unavailable | Dependent optional functionality                |

### PART XXVII — APPLICATION UPDATES

### 77\. Update architecture

```text
updates/
├── update_coordinator.{h,cpp}
├── installed_version.h
├── distribution/
│   ├── microsoft_store_update_context.{h,cpp}
│   ├── msix_update_context.{h,cpp}
│   ├── installer_update_context.{h,cpp}
│   └── managed_update_context.{h,cpp}
├── compatibility/
│   ├── engine_update_compatibility.{h,cpp}
│   ├── contract_update_compatibility.{h,cpp}
│   └── data_compatibility_bridge.{h,cpp}
├── installation/
│   ├── update_preparation.{h,cpp}
│   └── update_completion.{h,cpp}
├── verification/
│   ├── update_signature_verification.{h,cpp}
│   └── update_provenance.{h,cpp}
└── recovery/
    ├── interrupted_update.{h,cpp}
    └── rollback_eligibility.{h,cpp}
```

Updates shall respect the original installation channel.

Direct-distribution updates must verify authenticity, integrity, architecture compatibility and supported data migration paths.

An executable downgrade shall not be permitted to corrupt data written by a newer authoritative engine.

### PART XXVIII — DIAGNOSTICS AND OBSERVABILITY

### 78\. Diagnostics

```text
diagnostics/
├── windows_diagnostics.{h,cpp}
├── diagnostic_event.h
├── logging/
│   ├── platform_logger.{h,cpp}
│   ├── etw_bridge.{h,cpp}
│   ├── event_log_bridge.{h,cpp}
│   ├── log_redaction.{h,cpp}
│   └── diagnostic_category.h
├── metrics/
│   ├── platform_metrics.{h,cpp}
│   ├── resource_metrics.{h,cpp}
│   └── performance_metrics.{h,cpp}
├── failures/
│   ├── native_failure_report.h
│   ├── crash_report_bridge.{h,cpp}
│   ├── windows_error_reporting.{h,cpp}
│   └── engine_failure_bridge.{h,cpp}
├── health/
│   ├── platform_health.{h,cpp}
│   ├── engine_health_bridge.{h,cpp}
│   └── storage_health_bridge.{h,cpp}
└── export/
    ├── diagnostic_export.{h,cpp}
    └── diagnostic_consent.{h,cpp}
```

Event Tracing for Windows and compatible Windows performance instrumentation may support native diagnostics.

Financial records, credentials, private keys and unredacted financial documents shall not appear in production logs.

Crash dumps require particular protection because they may contain sensitive process memory.

### PART XXIX — NATIVE RESOURCES

### 79\. Expanded resources

```text
runner/
├── Runner.rc
├── resource.h
├── runner.exe.manifest
└── resources/
    ├── app_icon.ico
    ├── README.md
    ├── icons/
    │   └── README.md
    ├── branding/
    │   └── README.md
    ├── strings/
    │   └── native_strings.rc
    ├── manifests/
    │   └── README.md
    └── version/
        └── version_information.rc
```

The existing icon and executable resource script shall be preserved.

Production branding changes shall be coordinated with executable identity, package identity and distribution requirements.

Flutter remains the primary owner of application presentation assets.

### PART XXX — CMAKE AND BUILD ENGINEERING

### 80\. Expanded CMake structure

```text
cmake/
├── README.md
├── toolchains/
│   ├── msvc.cmake
│   ├── windows_x64.cmake
│   └── windows_arm64.cmake
├── configuration/
│   ├── build_modes.cmake
│   ├── compiler_settings.cmake
│   └── platform_settings.cmake
├── native/
│   ├── rust_integration.cmake
│   ├── native_artifacts.cmake
│   └── native_dependencies.cmake
├── security/
│   ├── compiler_hardening.cmake
│   ├── linker_hardening.cmake
│   └── release_security.cmake
├── dependencies/
│   ├── dependency_verification.cmake
│   └── plugin_compatibility.cmake
├── packaging/
│   ├── bundle_layout.cmake
│   ├── runtime_dependencies.cmake
│   └── installation_rules.cmake
└── testing/
    ├── native_tests.cmake
    └── sanitizers.cmake
```

The existing root and runner `CMakeLists.txt` shall remain the build entry points.

The existing `flutter_assemble` dependency shall be preserved.

The proposed CMake modules must integrate with the existing build graph rather than create independent competing targets.

### 81\. Build documentation

```text
build/
├── README.md
├── BUILD-DESIGN.md
├── BUILD-CONTRACT.md
├── toolchains/
│   ├── visual_studio_compatibility.md
│   ├── windows_sdk_compatibility.md
│   ├── cmake_compatibility.md
│   ├── flutter_compatibility.md
│   └── rust_compatibility.md
├── architectures/
│   ├── windows_x64.md
│   └── windows_arm64.md
├── dependencies/
│   ├── flutter_plugin_policy.md
│   ├── native_dependency_policy.md
│   └── visual_cpp_runtime_policy.md
├── integration/
│   ├── flutter_assemble.md
│   ├── cargo_integration.md
│   └── native_asset_integration.md
└── verification/
    ├── build_configuration_verification.md
    ├── dependency_verification.md
    └── build_provenance.md
```

### 82\. Build hardening

| Control                   | Required treatment                    |
| ------------------------- | ------------------------------------- |
| C++17                     | Preserve existing baseline            |
| Newer C++ standards       | Controlled compatibility assessment   |
| /W4                       | Preserve                              |
| /WX                       | Preserve for authored targets         |
| Exception configuration   | Reconcile /EHsc and _HAS_EXCEPTIONS=0 |
| /GS                       | Verify stack protection               |
| /guard:cf                 | Enable where compatible               |
| /DYNAMICBASE              | Verify ASLR configuration             |
| /NXCOMPAT                 | Verify DEP compatibility              |
| /HIGHENTROPYVA            | Verify applicable architectures       |
| Static analysis           | Establish                             |
| AddressSanitizer          | Supported development configurations  |
| Dependency verification   | Mandatory                             |
| Architecture verification | Mandatory                             |
| Production signing        | Mandatory                             |

Native C++ shall use memory-safe engineering practices, RAII, bounded operations and explicit ownership.

Authoritative financial processing shall remain within the existing safe Rust architecture.

### 83\. Existing JNI dependency

The generated Windows plugin build configuration includes `jni` as an FFI plugin.

Before production distribution, establish:

| Verification                 | Required outcome                                         |
| ---------------------------- | -------------------------------------------------------- |
| Dependency origin            | Identify direct or transitive consumer                   |
| Native artifact requirements | Determine actual Windows dependencies                    |
| Architecture support         | Verify x64 and ARM64 where applicable                    |
| Runtime requirements         | Determine whether external runtime components are needed |
| Licensing                    | Verify redistribution obligations                        |
| Security                     | Assess native loading and dependency integrity           |
| Necessity                    | Remove only if verified unused or unnecessary            |

Generated CMake files must not be edited manually to conceal dependency problems.

### PART XXXI — SIGNING AND ARTIFACT INTEGRITY

### 84\. Signing architecture

```text
signing/
├── README.md
├── SIGNING-DESIGN.md
├── SIGNING-CONTRACT.md
├── identities/
│   ├── development_signing.md
│   ├── production_signing.md
│   └── package_signing.md
├── certificates/
│   ├── certificate_lifecycle.md
│   ├── certificate_rotation.md
│   └── certificate_revocation.md
├── authenticode/
│   ├── executable_signing.md
│   ├── native_library_signing.md
│   └── installer_signing.md
├── timestamping/
│   ├── timestamp_policy.md
│   └── timestamp_verification.md
├── secrets/
│   ├── signing_secret_policy.md
│   └── ci_signing_policy.md
└── verification/
    ├── signature_verification.md
    ├── publisher_verification.md
    ├── package_integrity.md
    └── certificate_chain_verification.md
```

### 85\. Release signing pipeline

Verified source revision

Build Flutter and authoritative Rust artifacts

Verify architecture and dependency compatibility

Assemble application distribution

Sign applicable executables and native libraries

Build installer or application package

Sign final distribution package

Verify signatures and timestamp evidence

Generate SHA-256 manifest, SBOM and provenance

Publish verified release

Production signing keys and credentials shall never be committed to the repository.

A valid signature establishes applicable publisher and integrity evidence. It does not independently prove financial correctness or guarantee the absence of malicious behaviour.

### PART XXXII — PACKAGING AND DISTRIBUTION

### 86\. Packaging architecture

```text
packaging/
├── README.md
├── PACKAGING-DESIGN.md
├── PACKAGING-CONTRACT.md
├── application/
│   ├── application_layout.md
│   ├── native_library_layout.md
│   └── runtime_dependencies.md
├── msix/
│   ├── AppxManifest.xml.in
│   ├── package_identity.md
│   ├── package_capabilities.md
│   ├── package_assets/
│   │   └── README.md
│   └── package_verification.md
├── msi/
│   ├── installer_configuration.md
│   ├── installation_scope.md
│   ├── upgrade_policy.md
│   └── installer_verification.md
├── portable/
│   ├── portable_distribution.md
│   ├── portable_data_policy.md
│   └── archive_verification.md
├── offline/
│   ├── offline_dependencies.md
│   └── offline_installation.md
└── verification/
    ├── package_contents.md
    ├── installation_tests.md
    ├── upgrade_tests.md
    └── removal_tests.md
```

### 87\. Target application distribution

```text
Vimbai/
├── vimbai_mobile_client.exe
├── flutter_windows.dll
├── Required plugin DLLs
├── Approved Rust native artifacts
├── Required runtime dependencies
├── data/
│   ├── icudtl.dat
│   ├── app.so
│   └── flutter_assets/
├── licenses/
├── release-manifest.json
├── SHA256SUMS
└── sbom.json
```

The existing Flutter CMake installation mechanism already establishes much of the executable, library and `data/` layout.

The proposed release metadata and native artifacts shall be integrated without breaking Flutter's expected distribution structure.

The exact packaged native artifact names remain subject to the existing FFI architecture.

### 88\. Distribution formats

Microsoft Store

Managed application distribution through the Microsoft ecosystem.

MSIX / MSIXBundle

Signed Windows application packages and applicable multi-architecture distribution.

MSI

Installer distribution for conventional and enterprise deployments.

Portable ZIP

Verified application distribution without a mandatory installer.

Offline installation

Complete verified installation resources for disconnected environments.

### 89\. Distribution directory

```text
distribution/
├── README.md
├── DISTRIBUTION-DESIGN.md
├── DISTRIBUTION-CONTRACT.md
├── microsoft_store/
│   ├── submission_policy.md
│   ├── metadata_requirements.md
│   ├── privacy_declarations.md
│   └── certification_preparation.md
├── direct/
│   ├── direct_download.md
│   ├── signed_installer.md
│   ├── portable_distribution.md
│   └── artifact_verification.md
├── package_managers/
│   ├── winget_integration.md
│   └── approved_package_channels.md
├── enterprise/
│   ├── managed_deployment.md
│   ├── intune_deployment.md
│   ├── group_policy_deployment.md
│   └── air_gapped_installation.md
└── releases/
    ├── release_manifest.schema.json
    ├── release_checklist.md
    └── release_provenance.md
```

Microsoft Store distribution shall not be the only supported distribution mechanism.

Direct distribution and offline installation shall remain compatible with Vimbai's sovereign operating objectives.

### 90\. Release artifacts

| Artifact           | Purpose                           |
| ------------------ | --------------------------------- |
| .exe               | Native application executable     |
| .dll               | Approved native dependencies      |
| .msix              | Signed application package        |
| .msixbundle        | Applicable architecture bundle    |
| .msi               | Installer distribution            |
| .zip               | Portable distribution             |
| .pdb               | Controlled debugging symbols      |
| SBOM               | Dependency inventory              |
| SHA-256 manifest   | Artifact integrity                |
| Signature evidence | Authenticity verification         |
| Build provenance   | Source and toolchain traceability |

### PART XXXIII — COMPATIBILITY

### 91\. Compatibility architecture

```text
compatibility/
├── README.md
├── WINDOWS-COMPATIBILITY.md
├── operating_systems/
│   ├── minimum_supported_version.md
│   ├── windows_10.md
│   ├── windows_11.md
│   ├── windows_server.md
│   └── future_versions.md
├── hardware/
│   ├── x64.md
│   ├── arm64.md
│   ├── tpm.md
│   ├── windows_hello.md
│   └── peripheral_compatibility.md
├── environments/
│   ├── packaged_application.md
│   ├── unpackaged_application.md
│   ├── managed_workstation.md
│   ├── virtual_machine.md
│   ├── remote_desktop.md
│   └── offline_environment.md
├── libraries/
│   ├── native_abi_compatibility.md
│   ├── dll_compatibility.md
│   └── plugin_compatibility.md
└── toolchains/
    ├── visual_studio_flutter_matrix.md
    ├── rust_windows_matrix.md
    └── windows_sdk_matrix.md
```

### 92\. Operating-system support policy

| Environment                         | Proposed treatment                                        |
| ----------------------------------- | --------------------------------------------------------- |
| Supported Windows 11 releases       | Primary production target                                 |
| Windows 10                          | Conditional compatibility and security-support assessment |
| Windows on ARM                      | Native ARM64 verification                                 |
| Windows Server desktop environments | Conditional compatibility                                 |
| Windows Server Core                 | Not an assumed Flutter desktop target                     |
| Windows virtual machines            | Conditional compatibility                                 |
| Remote Desktop environments         | Session isolation verification                            |
| Older unsupported Windows versions  | Not assumed supported                                     |
| Future Windows releases             | Compatibility verification                                |

The existing executable manifest is not sufficient evidence of production support.

Actual support shall be established through toolchain compatibility, operating-system security support and executable verification.

### PART XXXIV — CONFIGURATION GOVERNANCE

### 93\. Configuration architecture

```text
configuration/
├── README.md
├── CONFIGURATION-CONTRACT.md
├── platform/
│   ├── platform_capabilities.schema.json
│   └── platform_configuration.schema.json
├── runtime/
│   ├── runtime_integration.md
│   ├── resource_profile.schema.json
│   └── instance_policy.schema.json
├── security/
│   ├── credential_provider_policy.md
│   ├── filesystem_protection_policy.md
│   └── native_library_policy.md
├── enterprise/
│   ├── managed_configuration.schema.json
│   └── managed_configuration_precedence.md
├── distribution/
│   ├── distribution_profile.schema.json
│   └── distribution_capabilities.md
└── validation/
    ├── configuration_validation.md
    └── configuration_precedence.md
```

Windows Registry integration shall be limited to appropriate native and managed configuration.

Financial records shall not be stored in the Windows Registry.

Native configuration must not override authoritative financial, identity or security policies.

### PART XXXV — SECURITY AND PRIVACY SPECIFICATIONS

### 94\. Security documentation

```text
security/
├── README.md
├── WINDOWS-SECURITY-CONTRACT.md
├── threat_model/
│   ├── trust_boundaries.md
│   ├── malicious_local_processes.md
│   ├── shared_workstations.md
│   ├── credential_theft.md
│   ├── dll_search_path_attacks.md
│   ├── compromised_desktop_sessions.md
│   ├── filesystem_attacks.md
│   ├── malicious_ipc.md
│   └── supply_chain.md
├── controls/
│   ├── dpapi.md
│   ├── credential_manager.md
│   ├── cng.md
│   ├── tpm.md
│   ├── windows_hello.md
│   ├── access_control.md
│   ├── process_hardening.md
│   ├── transport_security.md
│   └── authenticode.md
└── verification/
    ├── credential_verification.md
    ├── native_library_integrity.md
    ├── access_control_verification.md
    └── release_security_verification.md
```

### 95\. Privacy documentation

```text
privacy/
├── README.md
├── WINDOWS-PRIVACY-CONTRACT.md
├── data_inventory.md
├── permission_minimisation.md
├── desktop_session_privacy.md
├── clipboard_privacy.md
├── taskbar_privacy.md
├── notification_privacy.md
├── diagnostic_disclosure.md
├── crash_dump_policy.md
├── temporary_data_policy.md
├── backup_privacy.md
├── cloud_integration_policy.md
└── distribution_disclosures.md
```

Microsoft Account authentication, OneDrive and other cloud services shall remain optional integrations.

They must not become mandatory dependencies for authorised offline financial operation.

### PART XXXVI — PERFORMANCE

### 96\. Performance specifications

```text
performance/
├── README.md
├── PERFORMANCE-CONTRACT.md
├── startup/
│   ├── cold_start.md
│   ├── warm_start.md
│   └── native_engine_initialisation.md
├── responsiveness/
│   ├── ui_thread_responsiveness.md
│   ├── message_loop_performance.md
│   ├── frame_performance.md
│   └── native_invocation.md
├── resources/
│   ├── memory.md
│   ├── processor.md
│   ├── graphics.md
│   ├── storage.md
│   ├── battery.md
│   └── thermal.md
└── workloads/
    ├── offline_accounting.md
    ├── large_book.md
    ├── multi_window.md
    ├── document_streaming.md
    └── synchronisation.md
```

### 97\. Performance objectives

| Metric                    | Required evaluation                    |
| ------------------------- | -------------------------------------- |
| Cold startup              | Time until usable authorised interface |
| Warm startup              | Restoration performance                |
| UI responsiveness         | Message-loop and frame latency         |
| Native invocation         | Bridge overhead                        |
| Transaction entry         | End-to-end authoritative processing    |
| Statement availability    | Authoritative projection freshness     |
| Memory usage              | Resource-profile adaptation            |
| Battery consumption       | Discretionary workload efficiency      |
| Large document processing | Bounded memory consumption             |
| Multiple windows          | Isolation and responsiveness           |

Performance targets shall be derived from reproducible benchmarks on actual supported hardware.

The design shall not invent unverified transaction throughput figures.

### PART XXXVII — TESTING ARCHITECTURE

### 98\. Native tests

The inspected Windows directory currently has no dedicated native test directory.

The following structure shall be established and integrated into CMake and the repository-wide verification system.

```text
tests/
├── CMakeLists.txt
├── README.md
├── unit/
│   ├── foundation/
│   │   ├── resource_ownership_tests.cpp
│   │   ├── unicode_conversion_tests.cpp
│   │   └── platform_error_tests.cpp
│   ├── bootstrap/
│   │   └── bootstrap_tests.cpp
│   ├── lifecycle/
│   │   ├── message_loop_tests.cpp
│   │   └── termination_tests.cpp
│   ├── windows/
│   │   ├── window_lifecycle_tests.cpp
│   │   ├── window_destruction_tests.cpp
│   │   └── dpi_scaling_tests.cpp
│   ├── execution/
│   │   ├── callback_lifetime_tests.cpp
│   │   └── cancellation_tests.cpp
│   └── storage/
│       ├── path_validation_tests.cpp
│       └── filesystem_capability_tests.cpp
├── integration/
│   ├── engine/
│   │   ├── native_engine_tests.cpp
│   │   └── abi_compatibility_tests.cpp
│   ├── flutter/
│   │   ├── plugin_registration_tests.cpp
│   │   └── platform_bridge_tests.cpp
│   ├── security/
│   │   ├── dpapi_tests.cpp
│   │   ├── credential_provider_tests.cpp
│   │   └── native_library_tests.cpp
│   └── peripherals/
│       └── device_integration_tests.cpp
├── security/
│   ├── dll_loading_tests.cpp
│   ├── filesystem_acl_tests.cpp
│   ├── ipc_authorisation_tests.cpp
│   ├── reparse_point_tests.cpp
│   └── diagnostic_redaction_tests.cpp
├── resilience/
│   ├── interrupted_operation_tests.cpp
│   ├── process_recovery_tests.cpp
│   ├── storage_failure_tests.cpp
│   └── power_interruption_tests.cpp
├── compatibility/
│   ├── architecture_tests.cpp
│   ├── operating_system_tests.cpp
│   └── plugin_compatibility_tests.cpp
├── ui/
│   ├── application_launch_tests.cpp
│   ├── multi_window_tests.cpp
│   └── accessibility_tests.cpp
└── packaging/
    ├── installation_tests.md
    ├── upgrade_tests.md
    └── removal_tests.md
```

An existing repository-approved C++ testing framework shall be reused where available. CTest may coordinate native test execution.

### 99\. Test authority

| Test category               | Authoritative location       |
| --------------------------- | ---------------------------- |
| Financial arithmetic        | Common Money                 |
| Ledger correctness          | Ledger Core                  |
| Accounting principles       | Accounting                   |
| Financial durability        | Database adapters            |
| Distributed consistency     | Synchronisation              |
| Runtime concurrency         | Runtime                      |
| Flutter widgets             | Flutter tests                |
| Win32 lifecycle             | Windows native tests         |
| COM resource ownership      | Windows native tests         |
| DPAPI integration           | Windows security tests       |
| DLL loading                 | Windows security tests       |
| Native ABI compatibility    | Coordinated native tests     |
| Package signing             | Windows release verification |
| Complete financial workflow | Coordinated end-to-end tests |

Windows-specific tests shall verify integration without reproducing every financial unit test.

### PART XXXVIII — VERIFICATION, EVIDENCE AND BENCHMARKS

### 100\. Verification

```text
verification/
├── README.md
├── VERIFICATION-DESIGN.md
├── build/
│   ├── toolchain_verification.md
│   ├── dependency_verification.md
│   └── build_reproducibility.md
├── native/
│   ├── abi_verification.md
│   ├── architecture_verification.md
│   └── native_library_verification.md
├── security/
│   ├── credential_verification.md
│   ├── executable_hardening.md
│   ├── filesystem_protection.md
│   └── ipc_verification.md
├── distribution/
│   ├── signature_verification.md
│   ├── package_verification.md
│   └── installation_verification.md
└── readiness/
    ├── acceptance_criteria.md
    └── readiness_report.schema.json
```

### 101\. Evidence

```text
evidence/
├── README.md
├── evidence.schema.json
├── build/
│   └── build_evidence.schema.json
├── tests/
│   └── test_evidence.schema.json
├── compatibility/
│   └── compatibility_evidence.schema.json
├── security/
│   └── security_evidence.schema.json
├── performance/
│   └── performance_evidence.schema.json
└── releases/
    └── release_evidence.schema.json
```

### 102\. Benchmarks

```text
benchmarks/
├── README.md
├── methodology.md
├── workloads/
│   ├── cold_start.md
│   ├── native_engine_loading.md
│   ├── transaction_entry.md
│   ├── statement_availability.md
│   ├── document_streaming.md
│   ├── multi_window.md
│   └── synchronisation.md
├── device_profiles/
│   ├── low_memory_pc.md
│   ├── x64_desktop.md
│   ├── arm64_laptop.md
│   ├── battery_powered_laptop.md
│   └── high_capacity_workstation.md
└── results/
    └── benchmark_result.schema.json
```

### 103\. Fixtures

```text
fixtures/
├── README.md
├── platform_messages/
├── engine_responses/
├── synthetic_documents/
├── lifecycle_events/
├── desktop_events/
├── ipc_requests/
├── permission_scenarios/
├── recovery_scenarios/
├── filesystem_scenarios/
├── security_profiles/
└── package_metadata/
```

Fixtures shall contain synthetic financial data and test-only credentials.

### PART XXXIX — TOOLING AND DOCUMENTATION

### 104\. Tooling

```text
tooling/
├── README.md
├── build/
│   ├── windows_build.md
│   ├── native_build.md
│   └── architecture_build.md
├── inspection/
│   ├── pe_inspection.md
│   ├── dll_inspection.md
│   ├── manifest_inspection.md
│   └── package_inspection.md
├── verification/
│   ├── dependency_verification.md
│   ├── signature_verification.md
│   └── release_verification.md
└── integration/
    ├── xtask_integration.md
    └── ci_integration.md
```

Existing Flutter, CMake, Visual Studio, Cargo and repository-wide XTASK tooling shall be reused.

Potential verification tools include CTest, Windows SDK signing tools and approved PE executable inspection utilities.

### 105\. Documentation

```text
docs/
├── README.md
├── architecture/
│   ├── overview.md
│   ├── native_host.md
│   ├── flutter_boundary.md
│   ├── rust_boundary.md
│   └── authority_boundaries.md
├── development/
│   ├── environment_setup.md
│   ├── native_development.md
│   ├── com_resource_management.md
│   ├── windows_concurrency.md
│   └── adding_platform_capabilities.md
├── security/
│   ├── credential_protection.md
│   ├── windows_hello.md
│   ├── tpm_integration.md
│   ├── native_library_security.md
│   └── release_security.md
├── deployment/
│   ├── desktop_installation.md
│   ├── offline_installation.md
│   ├── enterprise_deployment.md
│   └── self_hosted_connection.md
├── operations/
│   ├── updates.md
│   ├── recovery.md
│   ├── resource_management.md
│   └── diagnostics.md
└── troubleshooting/
    ├── build_failure.md
    ├── native_library_failure.md
    ├── credential_failure.md
    ├── permission_failure.md
    ├── signing_failure.md
    └── application_startup_failure.md
```

### PART XL — END-TO-END FINANCIAL EXECUTION

### 106\. Authoritative operation flow

User enters financial transaction

Flutter presentation

Validate application request

Application orchestration

Invoke authoritative engine

Approved interoperability boundary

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

Users shall be able to access applicable financial statements and reports at any supported point in time without arbitrary month-end or year-end closure.

The Windows application shall display authoritative processing outcomes and report freshness rather than independently calculating financial truth.

### 107\. Fundamental financial guarantees

| Guarantee      | Windows integration obligation                            |
| -------------- | --------------------------------------------------------- |
| Atomicity      | Preserve authoritative transaction boundaries             |
| Consistency    | Preserve authoritative validation                         |
| Isolation      | Maintain authorised Book and organisation contexts        |
| Durability     | Never rely on native process memory for committed records |
| Immutability   | Never directly modify committed ledger records            |
| Determinism    | Preserve canonical financial representations              |
| Idempotency    | Preserve authoritative operation identities               |
| Traceability   | Propagate approved correlation references                 |
| Recoverability | Resolve interrupted operation outcomes                    |

### 108\. Monetary correctness

The Windows host shall preserve the authoritative monetary representations defined by Vimbai's existing common financial architecture.

It must not introduce floating-point conversion into authoritative monetary processing.

Windows regional formatting, decimal separators and currency display settings shall not change underlying financial values.

### 109\. Book independence

The Windows host shall remain reusable across Personal, Household, Community, Sole Trader, Company and future Book types.

Adding a new Book type shall not require rewriting the Windows native host.

### PART XLI — MANDATORY ARCHITECTURAL INVARIANTS

### 110\. Normative requirements

| ID      | Invariant                                                                 |
| ------- | ------------------------------------------------------------------------- |
| WIN-001 | Preserve existing Win32 application hosting                               |
| WIN-002 | Preserve the native application entry point                               |
| WIN-003 | Preserve Flutter window integration                                       |
| WIN-004 | Preserve generated plugin registration                                    |
| WIN-005 | Preserve Flutter-managed build orchestration                              |
| WIN-006 | Preserve existing executable identity unless migration is approved        |
| WIN-007 | Do not implement a second ledger                                          |
| WIN-008 | Do not implement a second accounting engine                               |
| WIN-009 | Do not implement independent financial arithmetic                         |
| WIN-010 | Preserve exact monetary representations                                   |
| WIN-011 | Native interfaces shall be versioned                                      |
| WIN-012 | Native artifacts shall have verifiable provenance                         |
| WIN-013 | Native ABI compatibility shall be verified                                |
| WIN-014 | Existing connectivity integration shall be reused                         |
| WIN-015 | Existing file selection integration shall be reused                       |
| WIN-016 | Existing recording integration shall be reused                            |
| WIN-017 | Existing JNI dependency shall be reconciled                               |
| WIN-018 | Existing Flutter persistence shall be reconciled                          |
| WIN-019 | Preferences shall not own financial truth                                 |
| WIN-020 | Authorised offline startup shall be supported                             |
| WIN-021 | Financial integrity shall not depend on Microsoft cloud services          |
| WIN-022 | Financial integrity shall not depend on process survival                  |
| WIN-023 | Interrupted financial operations shall be recoverable                     |
| WIN-024 | Process termination shall not cause duplicate posting                     |
| WIN-025 | Request acceptance shall not imply financial commitment                   |
| WIN-026 | Authoritative authorisation shall not be bypassed                         |
| WIN-027 | Windows identity shall not replace financial identity                     |
| WIN-028 | Windows Hello shall provide evidence, not independent financial authority |
| WIN-029 | Credentials shall not be stored in plaintext                              |
| WIN-030 | DPAPI shall not become a financial key authority                          |
| WIN-031 | TPM capabilities shall be accurately represented                          |
| WIN-032 | Hardware security shall support approved fallback                         |
| WIN-033 | Production credentials shall not appear in logs                           |
| WIN-034 | Signing secrets shall not enter source control                            |
| WIN-035 | Production artifacts shall be independently verifiable                    |
| WIN-036 | Ordinary execution shall not require administrator privileges             |
| WIN-037 | Windows access controls shall be minimised                                |
| WIN-038 | Native library loading shall use trusted locations                        |
| WIN-039 | COM resources shall have explicit ownership                               |
| WIN-040 | Native handle ownership shall be explicit                                 |
| WIN-041 | Native callback lifetimes shall be verified                               |
| WIN-042 | Window destruction shall be safe and idempotent                           |
| WIN-043 | Message-loop failures shall be handled explicitly                         |
| WIN-044 | Native pointers shall have validated lifetimes                            |
| WIN-045 | Privacy declarations shall reflect actual behaviour                       |
| WIN-046 | Permission denial shall not disable unrelated functionality               |
| WIN-047 | Sensitive data shall receive appropriate storage protection               |
| WIN-048 | Reparse points shall be handled securely                                  |
| WIN-049 | Temporary sensitive data shall be controlled                              |
| WIN-050 | Sensitive notification previews shall be protected                        |
| WIN-051 | External links shall be treated as untrusted                              |
| WIN-052 | External documents shall be treated as untrusted                          |
| WIN-053 | Certificate validation shall not be globally disabled                     |
| WIN-054 | Self-hosting shall preserve secure trust boundaries                       |
| WIN-055 | Background execution shall respect operating-system constraints           |
| WIN-056 | Persistent services shall not be installed silently                       |
| WIN-057 | UI-thread blocking shall be minimised                                     |
| WIN-058 | Large documents shall support bounded streaming                           |
| WIN-059 | Existing database authority shall be preserved                            |
| WIN-060 | Book isolation shall be preserved                                         |
| WIN-061 | Organisation isolation shall be preserved                                 |
| WIN-062 | Multiple-instance safety shall be verified                                |
| WIN-063 | Window restoration shall protect sensitive information                    |
| WIN-064 | Device locale shall not change financial truth                            |
| WIN-065 | Device time shall not override authoritative ordering                     |
| WIN-066 | Low battery shall not compromise financial integrity                      |
| WIN-067 | Memory pressure shall not cause financial record loss                     |
| WIN-068 | Storage exhaustion shall be handled safely                                |
| WIN-069 | Application updates shall preserve financial records                      |
| WIN-070 | Incompatible downgrades shall be rejected safely                          |
| WIN-071 | Diagnostics shall be appropriately redacted                               |
| WIN-072 | Hardware discovery shall minimise data collection                         |
| WIN-073 | Resource profiles shall be configurable                                   |
| WIN-074 | Build dependencies shall be verifiable                                    |
| WIN-075 | Native code signatures shall be verified                                  |
| WIN-076 | Package identity shall be controlled                                      |
| WIN-077 | Application removal shall preserve financial data by default              |
| WIN-078 | New Books shall not require wholesale native rewrites                     |
| WIN-079 | Peripheral integrations shall not own financial truth                     |
| WIN-080 | Do not duplicate synchronisation algorithms                               |
| WIN-081 | Do not duplicate OCR interpretation                                       |
| WIN-082 | Do not duplicate reporting engines                                        |
| WIN-083 | Do not duplicate database adapters                                        |
| WIN-084 | Do not duplicate runtime scheduling authority                             |
| WIN-085 | Do not duplicate commercial entitlement authority                         |
| WIN-086 | Optional Microsoft services shall degrade gracefully                      |
| WIN-087 | Supported Windows versions shall require executable evidence              |
| WIN-088 | Architecture compatibility shall be verified                              |
| WIN-089 | Distribution channels shall preserve financial behaviour                  |
| WIN-090 | No arbitrary universal financial capacity limits                          |
| WIN-091 | No unnecessary privileged helper services                                 |
| WIN-092 | Every authored component shall be documented                              |
| WIN-093 | Generated files shall remain generated                                    |
| WIN-094 | Native build failures shall not be concealed                              |
| WIN-095 | Placeholder implementations shall not be represented as complete          |

### PART XLII — IMPLEMENTATION ROADMAP

### 111\. Ordered implementation phases

| Phase | Required work                                    |
| ----- | ------------------------------------------------ |
| 1     | Complete repository governance discovery         |
| 2     | Inspect applicable architectural decisions       |
| 3     | Inspect Flutter dependency resolution            |
| 4     | Inspect existing Flutter platform abstractions   |
| 5     | Inspect authoritative local runtime              |
| 6     | Inspect existing Rust FFI architecture           |
| 7     | Reconcile SQLite consumers                       |
| 8     | Reconcile shared preferences consumers           |
| 9     | Reconcile existing cryptographic consumers       |
| 10    | Investigate JNI dependency                       |
| 11    | Establish Windows master design documents        |
| 12    | Establish authority boundaries                   |
| 13    | Verify application identity                      |
| 14    | Verify existing CMake architecture               |
| 15    | Verify existing Flutter plugins                  |
| 16    | Establish Windows support matrix                 |
| 17    | Establish dependency verification                |
| 18    | Correct COM initialisation handling              |
| 19    | Correct message-loop error handling              |
| 20    | Correct console redirection                      |
| 21    | Strengthen Unicode conversion                    |
| 22    | Establish native resource ownership              |
| 23    | Strengthen window destruction                    |
| 24    | Correct callback lifetime handling               |
| 25    | Reconcile signed display coordinates             |
| 26    | Establish executable manifest policy             |
| 27    | Establish compiler and linker hardening          |
| 28    | Establish secure DLL loading                     |
| 29    | Establish native library packaging               |
| 30    | Verify x64 builds                                |
| 31    | Verify ARM64 builds                              |
| 32    | Establish native ABI verification                |
| 33    | Establish application bootstrap                  |
| 34    | Establish lifecycle coordination                 |
| 35    | Establish desktop session integration            |
| 36    | Establish native engine integration              |
| 37    | Establish Flutter-native bridge                  |
| 38    | Establish native concurrency boundaries          |
| 39    | Establish protected storage integration          |
| 40    | Establish DPAPI integration                      |
| 41    | Establish applicable credential providers        |
| 42    | Establish optional TPM integration               |
| 43    | Establish Windows Hello evidence integration     |
| 44    | Establish native filesystem access controls      |
| 45    | Establish secure IPC where justified             |
| 46    | Establish permission governance                  |
| 47    | Establish secure transport integration           |
| 48    | Establish offline startup                        |
| 49    | Establish interrupted-operation recovery         |
| 50    | Establish process termination recovery           |
| 51    | Establish background execution integration       |
| 52    | Establish synchronisation scheduling signals     |
| 53    | Reconcile connectivity integration               |
| 54    | Establish self-hosted connectivity               |
| 55    | Establish multiple-window compatibility          |
| 56    | Establish desktop shell integration              |
| 57    | Establish taskbar integration                    |
| 58    | Establish multi-monitor integration              |
| 59    | Establish accessibility integration              |
| 60    | Establish localisation integration               |
| 61    | Establish native input integration               |
| 62    | Reconcile file selection                         |
| 63    | Reconcile audio recording                        |
| 64    | Establish applicable camera integration          |
| 65    | Establish document scanning                      |
| 66    | Establish document streaming                     |
| 67    | Establish printing integration                   |
| 68    | Establish peripheral integration                 |
| 69    | Establish native notifications                   |
| 70    | Establish secure external activation             |
| 71    | Establish power management                       |
| 72    | Establish resource-pressure handling             |
| 73    | Establish enterprise configuration               |
| 74    | Establish native diagnostics                     |
| 75    | Establish update compatibility                   |
| 76    | Establish production signing                     |
| 77    | Establish MSIX packaging                         |
| 78    | Establish MSI packaging where justified          |
| 79    | Establish portable distribution                  |
| 80    | Establish offline installation                   |
| 81    | Establish native unit tests                      |
| 82    | Establish native integration tests               |
| 83    | Establish native security tests                  |
| 84    | Establish resilience tests                       |
| 85    | Establish end-to-end financial tests             |
| 86    | Establish operating-system compatibility testing |
| 87    | Establish performance benchmarks                 |
| 88    | Establish release provenance                     |
| 89    | Complete per-file documentation                  |
| 90    | Assess repository-wide D4 readiness              |

### PART XLIII — D4 READINESS ASSESSMENT

### 112\. Proposed Windows verification gates

Windows verification checklist

### 0 / 45

### 0%

Repository governance reconciled

Architectural decisions reconciled

Flutter dependencies inventoried

Existing persistence consumers reconciled

Existing plugins reconciled

JNI dependency reconciled

Application identity verified

CMake architecture verified

COM resource ownership verified

Message-loop correctness verified

Native window lifecycle verified

Native engine integration verified

Native ABI compatibility verified

x64 build verified

ARM64 build verified or explicitly excluded

Secure DLL loading verified

Multiple-instance safety verified

Desktop session isolation verified

Credential protection verified

TPM integration verified where applicable

Windows Hello evidence verified

Executable hardening verified

Effective manifest verified

Filesystem protection verified

IPC authorisation verified where applicable

Permission minimisation verified

Transport security verified

Offline startup verified

Financial operation recovery verified

Idempotency integration verified

Background execution verified

Synchronisation integration verified

Accessibility verified

Resource-constrained execution verified

Power interruption recovery verified

Package installation verified

Application update safety verified

Production signing verified

Operating-system compatibility verified

End-to-end financial execution verified

Security verification complete

Performance benchmarks complete

Independent evidence available

Per-file documentation complete

Repository-wide D4 criteria satisfied

Reset assessment

This is a proposed verification checklist, not a measured readiness score or certification. The repository's formal D4 requirements remain authoritative.

### PART XLIV — ACCEPTANCE SCENARIOS

### 113\. Mandatory verification scenarios

| Scenario                               | Expected outcome                          |
| -------------------------------------- | ----------------------------------------- |
| Launch without internet                | Authorised local capabilities available   |
| Launch without Microsoft Account       | Local capabilities available              |
| Record transaction offline             | Authoritative local processing            |
| Sudden power failure                   | Committed records recoverable             |
| Task Manager terminates application    | No duplicate financial posting            |
| Windows shuts down during processing   | Safe authoritative recovery               |
| Application restarts                   | Authorised restoration                    |
| Multiple application processes         | Safe runtime coordination                 |
| Multiple windows access same Book      | Authoritative concurrency preserved       |
| Windows session locks                  | Applicable security policy enforced       |
| Windows user switches                  | Session isolation preserved               |
| Remote Desktop disconnects             | Safe session handling                     |
| COM initialisation fails               | Explicit safe startup failure             |
| Windows Hello unavailable              | Approved authentication alternative       |
| TPM unavailable                        | Approved alternative provider             |
| Credentials unavailable                | Restricted operation or approved fallback |
| Security token removed                 | Applicable authentication policy enforced |
| Malicious DLL discovered               | Loading prevented                         |
| Malicious IPC request                  | Safely rejected or authorised             |
| Malicious external link                | Safely validated                          |
| Malicious document                     | Staged and validated                      |
| Filesystem junction changes            | Secure resource access preserved          |
| Camera permission denied               | Unrelated accounting remains available    |
| Microphone disconnected                | Capture safely interrupted                |
| Printer unavailable                    | Financial records unaffected              |
| Storage exhausted                      | No financial record corruption            |
| External volume disconnected           | Safe interruption handling                |
| Memory pressure occurs                 | Reconstructable resources released        |
| Battery Saver activates                | Discretionary workloads adapted           |
| Computer enters sleep                  | Safe runtime interruption                 |
| Computer resumes                       | Authorised execution restored             |
| External monitor disconnected          | Safe window restoration                   |
| Monitor uses negative coordinates      | Correct window placement                  |
| Display DPI changes                    | Correct scaling                           |
| Locale changes                         | Financial values remain unchanged         |
| Time zone changes                      | Historical financial semantics preserved  |
| Self-hosted server configured          | Secure authorised connection              |
| Connectivity lost                      | Authoritative synchronisation recovery    |
| Large document imported                | Bounded streamed processing               |
| New Book type introduced               | Native host remains reusable              |
| Application upgraded                   | Authoritative records preserved           |
| Application removed                    | Financial data preserved by default       |
| Installer tampered with                | Verification fails                        |
| Native library incompatible            | Explicit compatibility failure            |
| Wrong processor architecture           | Installation or verification fails        |
| Production signature invalid           | Distribution verification fails           |
| Optional Microsoft service unavailable | Unrelated functionality remains available |

### PART XLV — PER-FILE DOCUMENTATION STANDARD

### 114\. Mandatory documentation fields

Every authored C++ source file, header, CMake module, manifest, package definition and test shall document its applicable responsibilities.

| Documentation field | Requirement                            |
| ------------------- | -------------------------------------- |
| Purpose             | Why the file exists                    |
| Authority           | What the file owns                     |
| Boundaries          | What it must not implement             |
| Dependencies        | Approved dependencies                  |
| Inputs              | Accepted information                   |
| Outputs             | Produced results                       |
| Lifecycle           | Initialisation and termination         |
| Ownership           | Native resource ownership              |
| Concurrency         | Thread and COM apartment requirements  |
| Security            | Trust boundaries                       |
| Privacy             | Data handling restrictions             |
| Permissions         | Required operating-system capabilities |
| Availability        | Supported Windows environments         |
| Failure             | Expected failure conditions            |
| Recovery            | Restoration behaviour                  |
| Compatibility       | Supported toolchains and architectures |
| Performance         | Resource requirements                  |
| Verification        | Associated executable tests            |
| Provenance          | Design and implementation references   |

Generated files shall remain generated and may reference shared authoritative documentation.

### PART XLVI — CROSS-PLATFORM ARCHITECTURAL PARITY

### 115\. Native application hosts

| Capability            | Android              | iOS                  | macOS             | Linux              | Windows                      |
| --------------------- | -------------------- | -------------------- | ----------------- | ------------------ | ---------------------------- |
| Native language       | Kotlin               | Swift                | Swift             | C++                | C++                          |
| Native framework      | Android              | UIKit                | AppKit            | GTK                | Win32                        |
| Credential protection | Keystore             | Keychain             | Keychain          | Secret Service     | DPAPI / credential providers |
| Hardware security     | Hardware-backed keys | Secure Enclave       | Secure Enclave    | TPM                | TPM                          |
| Authentication        | Biometrics           | Local Authentication | Touch ID          | Approved providers | Windows Hello                |
| Native libraries      | ELF                  | Mach-O               | Mach-O            | ELF                | PE/COFF                      |
| Background work       | WorkManager          | BackgroundTasks      | Native activities | User services      | Native scheduling            |
| File selection        | SAF                  | Document picker      | Native panels     | Desktop portals    | Windows file dialogs         |
| Distribution          | APK/AAB              | IPA                  | APP/DMG/PKG       | Linux packages     | EXE/MSIX/MSI                 |
| Financial engine      | Rust                 | Rust                 | Rust              | Rust               | Rust                         |
| Financial truth       | Ledger Core          | Ledger Core          | Ledger Core       | Ledger Core        | Ledger Core                  |

Cross-platform native abstractions shall be reused where they already exist.

A shared C++ abstraction between Linux and Windows may be introduced only after repository reconciliation demonstrates genuine duplication that cannot be addressed through the existing Flutter or Rust layers.

### PART XLVII — EXPECTED FINAL SYSTEM CHARACTERISTICS

### 116\. Target Windows capabilities

Secure

Protected credentials, trusted native libraries, executable hardening and signed distribution.

Offline-first

Authorised financial execution without mandatory internet or Microsoft cloud services.

Hardware-assisted security

Optional TPM, Windows Hello and compatible hardware authentication providers.

Power efficient

Adaptive execution across laptops, low-power computers and workstations.

Resilient

Recovery from application crashes, power failures and interrupted operations.

Desktop-native

Win32 windows, taskbar, File Explorer and compatible desktop capabilities.

Scalable

Resource-aware x64 and ARM64 execution where verified.

Privacy-first

Minimal permissions, protected storage and controlled disclosure.

Sovereign

Offline, self-hosted, federated and independently operated environments.

Independently verifiable

Signed artifacts, dependency inventories, SHA-256 manifests and provenance.

Interoperable

Compatible printers, scanners, cameras, storage and industry peripherals.

Accessible

Narrator, keyboard accessibility and compatible Windows accessibility services.

Modular

Windows-specific integration without duplicating authoritative financial components.

Extensible

Additional Books, devices and operating-system capabilities without wholesale redesign.

### PART XLVIII — PERMANENT ARCHITECTURAL PRINCIPLE

### 117\. Responsibility separation

```text
Windows
    Hosts Vimbai and integrates with Windows.

macOS
    Hosts Vimbai and integrates with macOS.

Linux
    Hosts Vimbai and integrates with Linux.

Android
    Hosts Vimbai and integrates with Android.

iOS
    Hosts Vimbai and integrates with iOS.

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
    Provide durable financial persistence.

Security
    Establishes authoritative security decisions.

Contracts
    Defines interoperable communication.

Catalog
    Identifies capabilities and ownership.

XTASK
    Verifies repository-wide correctness.
```

Vimbai shall have one authoritative financial architecture regardless of operating system, hardware, Book type, organisation size or distribution channel.

### PART XLIX — REPOSITORY VERIFICATION STATUS

### 118\. Inspection results and limitations

| Item                                 | Status                              |
| ------------------------------------ | ----------------------------------- |
| Repository access                    | Successful                          |
| Commit pinned                        | Yes                                 |
| Complete Windows directory inventory | Verified                            |
| Root CMakeLists.txt                  | Read                                |
| Runner CMakeLists.txt                | Read                                |
| Flutter CMakeLists.txt               | Read                                |
| main.cpp                             | Read                                |
| flutter_window.cpp                   | Read                                |
| flutter_window.h                     | Read                                |
| win32_window.cpp                     | Read                                |
| win32_window.h                       | Read                                |
| utils.cpp                            | Read                                |
| utils.h                              | Read                                |
| Runner.rc                            | Read                                |
| resource.h                           | Read                                |
| runner.exe.manifest                  | Read                                |
| Generated plugin registrant          | Read                                |
| Generated plugin header              | Read                                |
| Generated plugin CMake configuration | Read                                |
| .gitignore                           | Read                                |
| Application icon                     | Inventoried, not visually inspected |
| Flutter pubspec.yaml                 | Read                                |
| Flutter main.dart                    | Read                                |
| Root AGENTS.md                       | Partially inspected                 |
| Complete repository governance audit | Pending                             |
| Complete Flutter dependency audit    | Pending                             |
| Complete JNI dependency audit        | Pending                             |
| Complete SQLite consumer audit       | Pending                             |
| Complete Rust FFI audit              | Pending                             |
| Complete local runtime audit         | Pending                             |
| Windows compilation                  | Not executed                        |
| Native security tests                | Not executed                        |
| End-to-end financial tests           | Not executed                        |
| Proposed expanded architecture       | Designed                            |
| Proposed source files                | Not implemented                     |
| Repository modifications             | None                                |
| D4 certification                     | Pending                             |

The proposed directory structure, Windows framework integrations, packaging formats and implementation phases are architectural decisions. They are not claims that these capabilities already exist.

The complete non-duplication assessment must be finished before creating new native modules, particularly for storage, credentials, cryptography, runtime integration and platform channels.

### 119\. Immediate implementation priorities

Based on the actual repository inspection, the highest-priority work is:

* Correct COM initialisation, resource cleanup and Windows message-loop error handling.

* Strengthen native window destruction and Flutter callback lifetime management.

* Reconcile the existing Rust local runtime and FFI architecture.

* Reconcile existing Flutter SQLite, preferences and cryptographic consumers.

* Investigate the existing JNI FFI dependency.

* Establish secure DLL loading and protected credential storage.

* Verify offline financial execution and recovery after unexpected termination.

* Establish production signing, executable hardening and verified distribution.

* Establish executable native tests.

* Verify x64 and ARM64 compatibility.

* Complete repository-wide responsibility reconciliation.

* Satisfy the formal D4 readiness requirements.

### 120\. Final architectural objective

The existing Windows directory provides a basic Flutter desktop application foundation.

The expanded architecture shall transform it into a production-oriented, secure, resilient, resource-aware and independently verifiable Windows financial application host.

It shall accommodate everything from a resource-constrained offline laptop to a managed enterprise workstation while preserving the same authoritative financial correctness guarantees.

Windows shall provide the operating environment. Vimbai's existing Rust architecture shall provide the financial intelligence, processing, security and financial truth.
