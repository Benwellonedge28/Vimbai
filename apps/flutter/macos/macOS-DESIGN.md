**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI macOS — COMPREHENSIVE SYSTEM DESIGN

### Native macOS desktop host, platform integration, security, concurrency, scalability, offline execution, resilience and distribution

| Attribute                    | Specification                                           |
| ---------------------------- | ------------------------------------------------------- |
| Repository                   | Benwellonedge28/Vimbai                                  |
| Target directory             | Vimbai/apps/flutter/macos/                              |
| Master design document       | MACOS-DESIGN.md                                         |
| Normative specification      | MACOS-CONTRACT.md                                       |
| Architectural classification | Native macOS application host                           |
| Native language              | Swift                                                   |
| Build architecture           | Xcode and Flutter                                       |
| Financial engine             | Existing authoritative Rust architecture                |
| Target design readiness      | D4                                                      |
| Development strategy         | Expand the existing implementation                      |
| Operating model              | Offline-first, privacy-first, self-hosted and federated |
| Inspected commit             | 1ddc43e863875f8231edbdfe68dd4b078ad0f0c7                |

### PART I — EXISTING REPOSITORY INSPECTION

### 1\. Verified repository baseline

I accessed the actual Vimbai repository through the Repository Manager and retrieved the complete recursive directory inventory of [`apps/flutter/macos/`](https://github.com/Benwellonedge28/Vimbai/tree/1ddc43e863875f8231edbdfe68dd4b078ad0f0c7/apps/flutter/macos).

The directory contains 42 repository entries, including its Xcode project, workspace, native Swift application host, Flutter integration, application assets, entitlements and native testing target.

The macOS directory is not itself a Rust crate. It is the native Apple desktop application host for Vimbai's Flutter client.

### 2\. Existing directory structure

```text
Vimbai/apps/flutter/macos/
├── .gitignore
├── Flutter/
│   ├── Flutter-Debug.xcconfig
│   ├── Flutter-Release.xcconfig
│   └── GeneratedPluginRegistrant.swift
├── Runner.xcodeproj/
│   ├── project.pbxproj
│   ├── project.xcworkspace/
│   │   └── xcshareddata/
│   │       └── IDEWorkspaceChecks.plist
│   └── xcshareddata/
│       └── xcschemes/
│           └── Runner.xcscheme
├── Runner.xcworkspace/
│   ├── contents.xcworkspacedata
│   └── xcshareddata/
│       └── IDEWorkspaceChecks.plist
├── Runner/
│   ├── AppDelegate.swift
│   ├── MainFlutterWindow.swift
│   ├── Info.plist
│   ├── DebugProfile.entitlements
│   ├── Release.entitlements
│   ├── Assets.xcassets/
│   │   └── AppIcon.appiconset/
│   │       ├── Contents.json
│   │       ├── app_icon_16.png
│   │       ├── app_icon_32.png
│   │       ├── app_icon_64.png
│   │       ├── app_icon_128.png
│   │       ├── app_icon_256.png
│   │       ├── app_icon_512.png
│   │       └── app_icon_1024.png
│   ├── Base.lproj/
│   │   └── MainMenu.xib
│   └── Configs/
│       ├── AppInfo.xcconfig
│       ├── Debug.xcconfig
│       ├── Release.xcconfig
│       └── Warnings.xcconfig
└── RunnerTests/
    └── RunnerTests.swift
```

The existing structure shall be expanded without unnecessarily replacing the Xcode project, Flutter integration, application entry points or native testing target.

### 3\. Verified native application implementation

### 3.1 Application delegate

The existing `Runner/AppDelegate.swift` contains:

```swift
import Cocoa
import FlutterMacOS

@main
class AppDelegate: FlutterAppDelegate {
  override func applicationShouldTerminateAfterLastWindowClosed(
    _ sender: NSApplication
  ) -> Bool {
    return true
  }

  override func applicationSupportsSecureRestorableState(
    _ app: NSApplication
  ) -> Bool {
    return true
  }
}
```

The current application terminates after its last window closes and declares support for secure restorable application state.

The expanded implementation must explicitly coordinate application termination, active operations, window restoration and authoritative runtime recovery.

Declaring support for secure restorable state does not independently establish financial data protection or financial recovery.

### 3.2 Main Flutter window

The existing `Runner/MainFlutterWindow.swift` contains:

```swift
import Cocoa
import FlutterMacOS

class MainFlutterWindow: NSWindow {
  override func awakeFromNib() {
    let flutterViewController = FlutterViewController()
    let windowFrame = self.frame
    self.contentViewController = flutterViewController
    self.setFrame(windowFrame, display: true)

    RegisterGeneratedPlugins(registry: flutterViewController)

    super.awakeFromNib()
  }
}
```

The existing implementation already provides native AppKit window hosting and Flutter plugin registration.

This foundation shall be retained and expanded to support coordinated application lifecycle, desktop capabilities, multiple windows where supported, and safe runtime integration.

### 4\. Verified application identity

The existing `Runner/Configs/AppInfo.xcconfig` establishes:

| Configuration            | Existing value                                    |
| ------------------------ | ------------------------------------------------- |
| Product name             | vimbai_mobile_client                              |
| Bundle identifier        | com.vimbai.vimbaiMobileClient                     |
| Copyright                | Copyright © 2026 com.vimbai. All rights reserved. |
| Native application class | NSApplication                                     |
| Main interface resource  | MainMenu                                          |
| Application version      | $(FLUTTER_BUILD_NAME)                             |
| Build number             | $(FLUTTER_BUILD_NUMBER)                           |
| Minimum macOS version    | $(MACOSX_DEPLOYMENT_TARGET)                       |

The bundle identifier shall not be changed casually because it affects application identity, sandbox containers, Keychain access, signing, distribution and existing installations.

Production branding can be improved through a controlled migration.

### 5\. Existing Flutter plugins

I read the actual `Flutter/GeneratedPluginRegistrant.swift`.

The following five plugins are registered:

| Existing plugin               | Responsibility                   |
| ----------------------------- | -------------------------------- |
| connectivity_plus             | Network connectivity observation |
| file_selector_macos           | Native file selection            |
| record_macos                  | Audio recording                  |
| shared_preferences_foundation | Application preferences          |
| sqflite_darwin                | SQLite integration               |

### 5.1 Non-duplication requirements

These existing integrations must be reconciled before introducing new native modules.

In particular:

* Do not create a competing connectivity monitor if the existing plugin satisfies the requirement.

* Do not create another file picker without a demonstrated capability gap.

* Reuse existing audio recording integration.

* Do not store authoritative financial records or credentials in ordinary application preferences.

* Reconcile existing SQLite usage with the authoritative Rust database adapters.

The presence of `sqflite_darwin` does not establish that it currently owns authoritative financial persistence. Its actual consumers must be inspected.

### 6\. Verified application entitlements

The existing debug and profile entitlement file contains:

```xml
<key>com.apple.security.app-sandbox</key>
<true/>
<key>com.apple.security.cs.allow-jit</key>
<true/>
<key>com.apple.security.network.server</key>
<true/>
```

The existing release entitlement file contains only:

```xml
<key>com.apple.security.app-sandbox</key>
<true/>
```

### 6.1 Entitlement assessment

| Capability                   | Debug/Profile source | Release source |
| ---------------------------- | -------------------- | -------------- |
| App Sandbox                  | Enabled              | Enabled        |
| JIT execution                | Enabled              | Not declared   |
| Incoming network connections | Enabled              | Not declared   |
| Outgoing network connections | Not declared         | Not declared   |
| User-selected file access    | Not declared         | Not declared   |
| Microphone access            | Not declared         | Not declared   |
| Camera access                | Not declared         | Not declared   |
| Application groups           | Not declared         | Not declared   |
| Keychain sharing groups      | Not declared         | Not declared   |

These are the checked-in entitlement files, not the effective entitlements of a built and signed application.

The release networking configuration is an important production-readiness concern. A sandboxed application requiring outbound network connections normally needs the corresponding network client entitlement.

Similarly, existing file selection and audio recording plugins must be reconciled with sandbox permissions and privacy usage descriptions.

The current `Info.plist` does not declare camera or microphone usage descriptions.

### 7\. Existing native tests

The existing `RunnerTests/RunnerTests.swift` imports Cocoa, FlutterMacOS and Swift Testing.

Its test example contains no assertions and is not annotated with `@Test`.

Consequently, the existing file does not provide executable evidence of native application correctness.

The existing testing target shall be expanded rather than replaced with a competing test architecture.

### 8\. Existing Xcode build architecture

The Xcode project establishes three existing targets.

| Target           | Responsibility                  |
| ---------------- | ------------------------------- |
| Runner           | Native macOS application        |
| RunnerTests      | Native application unit testing |
| Flutter Assemble | Flutter build orchestration     |

The project already references a Flutter-generated local Swift package:

```text
Flutter/ephemeral/Packages/FlutterGeneratedPluginSwiftPackage
```

Therefore, the expansion shall preserve the existing Swift Package Manager integration rather than unnecessarily introduce a second dependency management system.

### 8.1 Verified build settings

| Configuration                   | Existing value                 |
| ------------------------------- | ------------------------------ |
| Minimum macOS deployment target | 12.0                           |
| Swift language mode             | 5.0                            |
| C++ language standard           | GNU C++14                      |
| C language standard             | GNU C11                        |
| Build configurations            | Debug, Profile, Release        |
| Signing style                   | Automatic for Runner           |
| Project-level signing identity  | -                              |
| User script sandboxing          | Disabled                       |
| Dead code stripping             | Enabled                        |
| Release debug information       | DWARF with dSYM                |
| Release Swift optimisation      | -O                             |
| Release compilation             | Whole module                   |
| Native framework search path    | @executable_path/../Frameworks |
| App Sandbox                     | Enabled                        |
| Debug active architecture only  | Enabled                        |

### 8.2 Existing build orchestration

The Xcode project invokes Flutter's existing `macos_assemble.sh` for assembly and framework embedding.

The expanded architecture must preserve these build phases and integrate authoritative Rust artifacts into the existing build graph.

The checked-in signing identity is ad hoc at project level. This is not evidence of a production Developer ID or Mac App Store distribution configuration.

Production signing, hardened runtime configuration, notarisation and effective entitlement verification must be established before external distribution.

### 9\. Repository findings

| ID       | Verified finding                                             | Required action                           |
| -------- | ------------------------------------------------------------ | ----------------------------------------- |
| MAC-F001 | Existing Swift and AppKit host                               | Preserve                                  |
| MAC-F002 | Existing FlutterAppDelegate                                  | Expand                                    |
| MAC-F003 | Existing MainFlutterWindow                                   | Expand                                    |
| MAC-F004 | Application terminates after last window closes              | Reconcile lifecycle                       |
| MAC-F005 | Secure restorable state declared                             | Verify actual restoration                 |
| MAC-F006 | Existing Swift Package Manager integration                   | Preserve                                  |
| MAC-F007 | Existing connectivity plugin                                 | Reuse                                     |
| MAC-F008 | Existing file selection plugin                               | Reuse                                     |
| MAC-F009 | Existing recording plugin                                    | Reuse                                     |
| MAC-F010 | Existing preferences plugin                                  | Restrict to appropriate data              |
| MAC-F011 | Existing SQLite plugin                                       | Reconcile persistence authority           |
| MAC-F012 | Release sandbox enabled                                      | Preserve                                  |
| MAC-F013 | Outbound networking entitlement absent from checked-in files | Reconcile                                 |
| MAC-F014 | User-selected file entitlement absent                        | Reconcile                                 |
| MAC-F015 | Microphone entitlement absent                                | Reconcile                                 |
| MAC-F016 | Camera entitlement absent                                    | Reconcile                                 |
| MAC-F017 | Camera and microphone usage descriptions absent              | Reconcile                                 |
| MAC-F018 | Debug/Profile JIT entitlement                                | Restrict to development                   |
| MAC-F019 | Debug/Profile incoming networking entitlement                | Justify and minimise                      |
| MAC-F020 | Project-level ad hoc signing                                 | Establish production signing              |
| MAC-F021 | User script sandboxing disabled                              | Assess build compatibility and security   |
| MAC-F022 | Minimum deployment target macOS 12.0                         | Preserve pending compatibility assessment |
| MAC-F023 | Swift 5 language mode                                        | Assess controlled concurrency migration   |
| MAC-F024 | Existing native test target lacks meaningful assertions      | Expand                                    |
| MAC-F025 | No custom Rust engine integration in inspected native host   | Reconcile existing FFI architecture       |
| MAC-F026 | No dedicated native Keychain integration in this directory   | Establish or reuse                        |
| MAC-F027 | No dedicated Secure Enclave integration                      | Assess optional capability                |
| MAC-F028 | No dedicated privacy manifest in inventory                   | Establish applicable declarations         |
| MAC-F029 | No dedicated distribution or notarisation specifications     | Establish                                 |
| MAC-F030 | No dedicated native recovery architecture                    | Establish                                 |
| MAC-F031 | No dedicated power and resource management                   | Establish                                 |
| MAC-F032 | No dedicated native security tests                           | Establish                                 |
| MAC-F033 | No dedicated macOS architecture documentation                | Establish                                 |

These findings are limited to the inspected directory and source files. Equivalent functionality elsewhere in Vimbai must be reused rather than duplicated.

### PART II — PURPOSE AND ARCHITECTURAL BOUNDARIES

### 10\. Fundamental purpose

The macOS application host shall provide a secure, resilient, scalable, resource-efficient and interoperable desktop execution environment for Vimbai across supported Apple computers.

It shall support:

* Apple Silicon and compatible Intel-based Macs.

* Personal and household financial management.

* Commercial and institutional workstations.

* Enterprise and government environments.

* Shared computers with isolated user sessions.

* Completely offline financial environments.

* Self-hosted installations.

* Distributed and federated organisations.

* Multiple displays and authorised application windows.

* Financial document capture, import, export and printing.

* Hardware-assisted security where available.

* Resource-constrained and high-performance computers.

The macOS host shall remain independent of particular Book types, accounting standards, currencies, jurisdictions and organisation sizes.

### 11\. Target architecture

### Vimbai Flutter application

Presentation, navigation and user workflows

### macOS native application host

AppKit and window hosting

Application lifecycle

Keychain integration

Secure Enclave integration

Touch ID integration

App Sandbox

Native document access

Apple platform services

Native library integration

Power management

Desktop accessibility

Signed distribution

### Existing Rust interoperability boundary

Versioned commands, queries, responses and events

Local Runtime

Ledger Core

Accounting and domains

Security and identity

Database adapters

Synchronisation and events

### 12\. Responsibility and non-duplication matrix

| Component         | Authoritative responsibility         | macOS responsibility                   |
| ----------------- | ------------------------------------ | -------------------------------------- |
| Flutter lib/      | Application presentation             | Native desktop hosting                 |
| Ledger Core       | Authoritative financial recording    | Invoke approved interfaces             |
| Ledger Services   | Ledger operations                    | Preserve operation references          |
| Accounting        | Accounting principles and processing | Display authoritative results          |
| Common Money      | Exact monetary arithmetic            | Preserve monetary representations      |
| Common Currency   | Currency definitions                 | Native regional presentation           |
| Common Calendar   | Financial calendar semantics         | Supply system calendar information     |
| Runtime           | Execution coordination               | Supply platform execution capabilities |
| Local Runtime     | Local financial processing           | Native engine integration              |
| Database adapters | Durable financial persistence        | Protected storage locations            |
| Security          | Security policies and decisions      | Apple-specific security integration    |
| Identity          | Identity authority                   | Native authentication evidence         |
| RBAC              | Role-based authorisation             | Consume authoritative decisions        |
| ABAC              | Attribute-based authorisation        | Supply permitted device evidence       |
| Cryptography      | Cryptographic policy and operations  | Keychain and hardware integration      |
| Synchronisation   | Replication and reconciliation       | Connectivity and scheduling signals    |
| Events            | Authoritative event processing       | Native event delivery                  |
| Multimodal        | Recognition and interpretation       | Camera, audio and scanner access       |
| Documents         | Document processing                  | Native document selection              |
| Intelligence      | Financial intelligence               | Device capability integration          |
| Notifications     | Notification policies                | macOS notification delivery            |
| Monetization      | Entitlement and commercial policies  | Applicable distribution integration    |
| Contracts         | Interoperable interfaces             | Native contract implementation         |
| Catalog           | Capability discovery                 | Consume capability metadata            |
| Infrastructure    | Server deployment                    | Desktop deployment integration         |
| XTASK             | Repository-wide verification         | macOS conformance integration          |

### PART III — COMPLETE EXPANDED DIRECTORY STRUCTURE

### 13\. Master macOS directory

```text
Vimbai/apps/flutter/macos/
├── .gitignore
├── README.md
├── AGENTS.md
├── MACOS-DESIGN.md
├── MACOS-CONTRACT.md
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
├── Flutter/
├── Runner.xcodeproj/
├── Runner.xcworkspace/
├── Runner/
├── RunnerTests/
├── RunnerUITests/
│
├── Native/
├── Configuration/
├── Build/
├── Signing/
├── Packaging/
├── Distribution/
├── Compatibility/
├── Security/
├── Privacy/
├── Performance/
├── Verification/
├── Evidence/
├── Benchmarks/
├── Fixtures/
├── Tooling/
└── Docs/
```

All existing files shall be preserved or migrated through explicitly verified refactoring.

The proposed directory names follow the existing Apple platform naming conventions. They are not intended to create separate financial crates.

### 14\. Expanded Runner directory

```text
Runner/
├── AppDelegate.swift
├── MainFlutterWindow.swift
├── Info.plist
├── PrivacyInfo.xcprivacy
├── DebugProfile.entitlements
├── Release.entitlements
├── README.md
├── RUNNER-DESIGN.md
├── RUNNER-CONTRACT.md
│
├── Assets.xcassets/
├── Base.lproj/
├── Configs/
├── Entitlements/
├── Foundation/
├── Bootstrap/
├── Lifecycle/
├── Process/
├── Sessions/
├── Windows/
├── Desktop/
├── Display/
├── Engine/
├── Bridge/
├── Execution/
├── Background/
├── IPC/
├── Security/
├── Identity/
├── Privacy/
├── Permissions/
├── Storage/
├── Connectivity/
├── Offline/
├── Synchronisation/
├── Notifications/
├── Capture/
├── Documents/
├── Sharing/
├── Printing/
├── Links/
├── Accessibility/
├── Localisation/
├── Input/
├── Devices/
├── Peripherals/
├── Power/
├── Resources/
├── Enterprise/
├── Recovery/
├── Updates/
├── Diagnostics/
└── Compatibility/
```

These directories define responsibility boundaries. Implementation should consolidate small related components where appropriate instead of creating hundreds of unnecessary wrappers.

### PART IV — FOUNDATION AND BOOTSTRAP

### 15\. Platform foundation

All native source structures in the following sections are relative to `Runner/` unless otherwise specified.

```text
Foundation/
├── PlatformContext.swift
├── PlatformResult.swift
├── PlatformError.swift
├── PlatformCapabilities.swift
├── PlatformConfiguration.swift
├── Clock/
│   ├── SystemClock.swift
│   ├── MonotonicClock.swift
│   └── ClockChangeObserver.swift
├── Identifiers/
│   ├── InstallationReference.swift
│   ├── ProcessReference.swift
│   └── InvocationReference.swift
├── Resources/
│   ├── ResourceHandle.swift
│   ├── ResourceOwnership.swift
│   └── ScopedResourceAccess.swift
├── Contracts/
│   ├── PlatformContractVersion.swift
│   └── CapabilityContract.swift
└── Validation/
    └── PlatformBoundaryValidation.swift
```

### Responsibilities

The foundation shall provide native resource ownership, platform error handling, operating-system capability descriptions and approved platform integration primitives.

It shall not introduce independent financial definitions.

Financial Money, currency, transaction identity, Book identity and accounting calendar semantics shall remain authoritative in their existing components.

### 16\. Bootstrap

```text
Bootstrap/
├── BootstrapCoordinator.swift
├── BootstrapState.swift
├── BootstrapResult.swift
├── Configuration/
│   ├── ConfigurationLoader.swift
│   └── LaunchConfiguration.swift
├── Environment/
│   ├── EnvironmentDiscovery.swift
│   ├── OperatingSystemEnvironment.swift
│   └── SandboxEnvironment.swift
├── Engine/
│   ├── EngineBootstrap.swift
│   └── EngineBootstrapResult.swift
└── Recovery/
    ├── InterruptedBootstrap.swift
    └── StartupRecovery.swift
```

### 16.1 Startup sequence

macOS application launches

Validate installation and launch configuration

Discover platform and sandbox capabilities

Establish protected storage locations

Initialise approved native engine integration

Restore authoritative runtime state

Initialise Flutter presentation and plugins

Restore authorised application session

Application ready

Authorised offline startup shall not require access to Apple cloud services, a centrally operated server or an internet connection.

Optional platform capabilities shall degrade gracefully when unavailable.

### PART V — APPLICATION LIFECYCLE AND PROCESS MANAGEMENT

### 17\. Application lifecycle

```text
Lifecycle/
├── ApplicationLifecycle.swift
├── LifecycleCoordinator.swift
├── LifecycleState.swift
├── Launch/
│   ├── ApplicationLaunchHandler.swift
│   └── LaunchCompletion.swift
├── Activation/
│   ├── ApplicationActivation.swift
│   └── ApplicationDeactivation.swift
├── Termination/
│   ├── TerminationCoordinator.swift
│   ├── TerminationRequest.swift
│   └── TerminationResult.swift
├── Suspension/
│   ├── SystemSleepHandler.swift
│   └── SystemWakeHandler.swift
└── Restoration/
    ├── SecureStateRestoration.swift
    ├── RestorationContext.swift
    └── RestorationValidation.swift
```

The existing `AppDelegate.swift` shall remain the native application entry point.

It shall delegate specialised responsibilities to the lifecycle coordinator rather than accumulate unrelated financial or platform logic.

### 18\. Application termination

The existing implementation returns `true` from:

```swift
applicationShouldTerminateAfterLastWindowClosed
```

The target behaviour shall be explicitly configurable according to supported application modes.

| Condition                      | Required behaviour                         |
| ------------------------------ | ------------------------------------------ |
| Last window closes             | Follow approved lifecycle policy           |
| User quits application         | Coordinate safe termination                |
| Financial operation is pending | Preserve authoritative operation reference |
| System shuts down              | Request bounded graceful termination       |
| Application is force-quit      | Recover through authoritative runtime      |
| Process crashes                | Restore durable state                      |
| Background work is interrupted | Resume only through approved mechanisms    |

Financial durability must never depend on macOS allowing the application sufficient time to finish its termination callback.

### 19\. Process management

```text
Process/
├── ProcessCoordinator.swift
├── ProcessContext.swift
├── ProcessCapabilities.swift
├── Instances/
│   ├── ApplicationInstancePolicy.swift
│   ├── InstanceReference.swift
│   └── InstanceActivation.swift
├── Isolation/
│   ├── ProcessIsolation.swift
│   └── UserProcessContext.swift
├── Signals/
│   ├── ProcessTerminationSignal.swift
│   └── ProcessSignalBridge.swift
└── Recovery/
    ├── AbnormalExitDetection.swift
    └── ProcessRecovery.swift
```

macOS application activation behaviour must not be treated as a guarantee that only one process can access financial data.

Multiple-process safety shall be established through authoritative runtime and database concurrency mechanisms.

### 20\. Desktop sessions

```text
Sessions/
├── SessionCoordinator.swift
├── DesktopSessionContext.swift
├── SessionCapabilities.swift
├── Lock/
│   ├── SessionLockObserver.swift
│   └── SessionUnlockObserver.swift
├── Switching/
│   ├── UserSwitchObserver.swift
│   └── SessionDeactivation.swift
├── Logout/
│   └── SessionLogoutHandler.swift
└── Restoration/
    ├── SessionRestoration.swift
    └── SessionRestorationValidation.swift
```

The macOS user account, Apple Account and Vimbai identity shall remain distinct concepts.

Logging into macOS must not automatically grant access to every Vimbai Book.

### PART VI — WINDOWS AND DESKTOP INTEGRATION

### 21\. Window management

```text
Windows/
├── WindowCoordinator.swift
├── WindowRegistry.swift
├── WindowContext.swift
├── Creation/
│   ├── WindowFactory.swift
│   └── FlutterWindowFactory.swift
├── State/
│   ├── WindowState.swift
│   ├── WindowPreferences.swift
│   └── WindowRestoration.swift
├── MultiWindow/
│   ├── MultiWindowCoordinator.swift
│   ├── WindowEngineAssociation.swift
│   └── WindowContextIsolation.swift
├── Presentation/
│   ├── WindowTitle.swift
│   ├── WindowAppearance.swift
│   ├── FullScreenCoordinator.swift
│   └── SensitiveWindowPolicy.swift
└── Recovery/
    └── WindowRecovery.swift
```

The existing `MainFlutterWindow.swift` shall continue to host Flutter.

Multiple-window support shall be introduced only through Flutter-supported engine and view lifecycle mechanisms.

Book window

Report window

Document window

### Coordinated application runtime

Independent authorised window contexts

### Authoritative financial persistence

### 22\. Native desktop integration

```text
Desktop/
├── DesktopCoordinator.swift
├── DesktopCapabilities.swift
├── Menu/
│   ├── ApplicationMenuCoordinator.swift
│   ├── MenuActionBridge.swift
│   └── MenuAvailability.swift
├── Dock/
│   ├── DockIntegration.swift
│   ├── DockActivation.swift
│   └── DockBadgePolicy.swift
├── Finder/
│   ├── FinderIntegration.swift
│   └── DocumentActivation.swift
├── Services/
│   ├── SystemServicesBridge.swift
│   └── ServiceRequestValidation.swift
├── StatusBar/
│   ├── StatusBarCoordinator.swift
│   └── StatusBarPrivacyPolicy.swift
└── Appearance/
    ├── SystemAppearance.swift
    └── AppearanceChangeObserver.swift
```

### 22.1 Native desktop capabilities

| Capability                | Responsibility                              |
| ------------------------- | ------------------------------------------- |
| Application menu          | Native menu actions                         |
| Dock                      | Application activation and permitted status |
| Finder                    | Authorised document opening                 |
| Full screen               | Native window presentation                  |
| Mission Control           | Compatible window management                |
| Stage Manager             | Compatible window presentation              |
| Menu bar                  | Optional application status                 |
| Dark mode                 | System appearance integration               |
| Native keyboard shortcuts | Desktop productivity                        |
| Recent documents          | Privacy-controlled references               |

The existing `Base.lproj/MainMenu.xib` shall remain the native menu resource unless a controlled migration is justified.

### 23\. Display management

```text
Display/
├── DisplayCoordinator.swift
├── DisplayCapabilities.swift
├── Screens/
│   ├── ScreenDiscovery.swift
│   ├── ScreenConfiguration.swift
│   └── ScreenChangeObserver.swift
├── Scaling/
│   ├── RetinaScaling.swift
│   └── DisplayScale.swift
├── Graphics/
│   ├── GraphicsCapabilities.swift
│   ├── MetalCapabilities.swift
│   └── RenderingEnvironment.swift
└── Appearance/
    ├── ColourSchemeBridge.swift
    ├── ContrastPreferences.swift
    └── ReducedMotionPreferences.swift
```

Flutter shall remain responsible for application rendering.

The macOS host shall not introduce a competing Metal renderer or desktop UI framework.

### PART VII — NATIVE RUST ENGINE INTEGRATION

### 24\. Engine hosting

```text
Engine/
├── NativeEngineHost.swift
├── NativeEngineState.swift
├── NativeEngineCapabilities.swift
├── Loading/
│   ├── NativeLibraryLoader.swift
│   ├── NativeLibraryLocation.swift
│   └── NativeLibraryIntegrity.swift
├── Lifecycle/
│   ├── EngineInitialisation.swift
│   ├── EngineAttachment.swift
│   ├── EngineDetachment.swift
│   └── EngineShutdown.swift
├── Compatibility/
│   ├── EngineVersion.swift
│   ├── ABICompatibility.swift
│   └── ContractCompatibility.swift
├── Invocation/
│   ├── EngineInvocation.swift
│   ├── EngineResponse.swift
│   └── InvocationReference.swift
└── Recovery/
    ├── EngineFailure.swift
    └── EngineRecovery.swift
```

The existing authoritative Rust interoperability boundary must be inspected before implementation.

If Flutter already invokes the Rust engine through Dart FFI, Swift shall not introduce an unnecessary second financial invocation layer.

### 25\. Native integration directory

The following directory is relative to `apps/flutter/macos/`.

```text
Native/
├── README.md
├── NATIVE-INTEGRATION-DESIGN.md
├── NATIVE-INTEGRATION-CONTRACT.md
├── EngineReference.md
├── ABI/
│   ├── SupportedTargets.toml
│   ├── ExportedSymbols.md
│   ├── MemoryOwnership.md
│   └── Compatibility.md
├── Build/
│   ├── CargoIntegration.md
│   ├── AppleSiliconBuild.md
│   ├── IntelBuild.md
│   └── UniversalBuild.md
├── Headers/
│   └── README.md
├── Frameworks/
│   └── README.md
├── Libraries/
│   └── README.md
├── Packaging/
│   ├── XCFrameworkIntegration.md
│   ├── DynamicLibraryIntegration.md
│   ├── StaticLibraryIntegration.md
│   └── NativeArtifact.schema.json
└── Verification/
    ├── ABIConformance.md
    ├── SymbolVerification.md
    ├── ArchitectureVerification.md
    └── DependencyVerification.md
```

### 26\. Processor architecture

| Architecture          | Rust target                            | Proposed support          |
| --------------------- | -------------------------------------- | ------------------------- |
| Apple Silicon         | aarch64-apple-darwin                   | Primary                   |
| Intel x86-64          | x86_64-apple-darwin                    | Compatibility target      |
| Universal application | Both supported architecture slices     | Preferred where justified |
| Rosetta translation   | Compatible Intel application execution | Conditional fallback      |
| Future architectures  | Verified target support                | Extensible                |

Apple Silicon

ARM64 native build

Intel

x86-64 native build

### Verified universal macOS application

Compatible architecture slices across executable and native dependencies

The existence of a Rust target does not establish that every Flutter plugin or native dependency supports that target.

### 27\. Native interoperability safety

The approved FFI architecture shall establish explicit rules for:

| Concern            | Required guarantee                               |
| ------------------ | ------------------------------------------------ |
| Memory ownership   | Clearly defined allocation and release authority |
| ABI                | Versioned and compatible interfaces              |
| Financial values   | Exact canonical representations                  |
| Threading          | Documented thread-safety guarantees              |
| Callbacks          | Explicit lifetime and cancellation               |
| Errors             | Structured error propagation                     |
| Panic containment  | No incompatible cross-language unwinding         |
| Resource limits    | Configurable, resource-aware execution           |
| Operation identity | Preserve authoritative references                |
| Library integrity  | Verified source and build provenance             |

The Swift host must never implement financial arithmetic simply to make communication with Rust easier.

### PART VIII — FLUTTER PLATFORM BRIDGE

### 28\. Bridge architecture

```text
Bridge/
├── BridgeCoordinator.swift
├── BridgeRegistration.swift
├── BridgeCapabilities.swift
├── Channels/
│   ├── ChannelRegistry.swift
│   ├── MethodChannelHandler.swift
│   ├── EventChannelHandler.swift
│   └── ChannelLifecycle.swift
├── Requests/
│   ├── RequestDecoder.swift
│   ├── RequestValidation.swift
│   └── RequestDispatch.swift
├── Responses/
│   ├── ResponseEncoder.swift
│   ├── ResponseDelivery.swift
│   └── ErrorMapping.swift
├── Events/
│   ├── NativeEventBridge.swift
│   └── EventSubscription.swift
└── Compatibility/
    ├── BridgeVersion.swift
    └── BridgeNegotiation.swift
```

Custom platform channels shall expose macOS-specific capabilities that cannot adequately be provided by existing plugins.

### 29\. Flutter-managed directory

```text
Flutter/
├── Flutter-Debug.xcconfig
├── Flutter-Release.xcconfig
├── GeneratedPluginRegistrant.swift
├── README.md
└── ephemeral/                         # Generated; not committed
    ├── Flutter-Generated.xcconfig
    ├── FlutterInputs.xcfilelist
    ├── FlutterOutputs.xcfilelist
    └── Packages/
        └── FlutterGeneratedPluginSwiftPackage/
```

The existing generated files shall remain under Flutter tooling ownership.

The generated plugin registrant must not contain manually authored financial logic.

### PART IX — CONCURRENCY AND EXECUTION

### 30\. Native execution

```text
Execution/
├── PlatformExecutionCoordinator.swift
├── ExecutionContext.swift
├── Dispatch/
│   ├── MainActorDispatcher.swift
│   ├── NativeCallbackDispatcher.swift
│   └── FlutterCallbackDispatcher.swift
├── Concurrency/
│   ├── ThreadAffinity.swift
│   ├── TaskOwnership.swift
│   ├── ConcurrentInvocationBridge.swift
│   └── SendabilityBoundary.swift
├── Cancellation/
│   ├── CancellationBridge.swift
│   └── CancellationResult.swift
└── Isolation/
    ├── InvocationIsolation.swift
    └── WindowContextIsolation.swift
```

### 30.1 Execution responsibility

| Execution category                | Authority                                    |
| --------------------------------- | -------------------------------------------- |
| AppKit interaction                | Main thread / MainActor                      |
| Flutter rendering                 | Flutter engine                               |
| Native callbacks                  | Approved platform dispatcher                 |
| Financial processing              | Rust runtime                                 |
| Financial transaction concurrency | Authoritative database and ledger components |
| Document streaming                | Approved asynchronous execution              |
| Distributed processing            | Runtime                                      |
| Organisation isolation            | Security and runtime                         |

Swift structured concurrency and actors may be used for native coordination.

They shall not replace the authoritative Rust concurrency model.

### 31\. Swift concurrency migration

The existing project uses Swift 5 language mode.

The design shall support a controlled migration toward stronger Swift concurrency checking where compatible with the selected Xcode and Flutter toolchain.

Migration requirements include actor isolation, `Sendable` boundaries, cancellation propagation, avoidance of unnecessary detached tasks, callback lifetime management and compatibility verification.

### PART X — BACKGROUND EXECUTION

### 32\. Background architecture

```text
Background/
├── BackgroundCoordinator.swift
├── BackgroundCapabilities.swift
├── Scheduling/
│   ├── BackgroundActivityBridge.swift
│   ├── DeferredWorkSignal.swift
│   └── BackgroundCancellation.swift
├── Activity/
│   ├── ProcessActivityCoordinator.swift
│   ├── AppNapIntegration.swift
│   └── ActivityLifetime.swift
├── Services/
│   ├── ServiceManagementCapabilities.swift
│   ├── OptionalLoginItemBridge.swift
│   └── ServiceLifecycle.swift
├── Constraints/
│   ├── PowerConstraints.swift
│   ├── NetworkConstraints.swift
│   └── ResourceConstraints.swift
└── Recovery/
    ├── InterruptedBackgroundWork.swift
    └── BackgroundWorkRestoration.swift
```

Potential native integrations include `NSBackgroundActivityScheduler`, `ProcessInfo` activity APIs and compatible Service Management facilities.

Optional login items and background services shall require explicit justification and appropriate user controls.

The application must not silently install persistent background agents.

### PART XI — INTER-PROCESS COMMUNICATION

### 33\. IPC

```text
IPC/
├── IPCCoordinator.swift
├── IPCCapabilities.swift
├── XPC/
│   ├── XPCConnectionBridge.swift
│   ├── XPCServiceReference.swift
│   ├── XPCRequest.swift
│   └── XPCResponse.swift
├── LocalConnections/
│   ├── LocalConnectionContext.swift
│   ├── UnixSocketCapabilities.swift
│   └── PeerIdentityEvidence.swift
├── Activation/
│   ├── ApplicationActivationBridge.swift
│   └── ActivationRequest.swift
└── Security/
    ├── IPCRequestValidation.swift
    ├── PeerAuthorisationBridge.swift
    └── IPCResourcePolicy.swift
```

XPC shall be considered only where process separation is justified by security, reliability or native service requirements.

The macOS application must not expose an unauthenticated financial command interface.

Native process identity and code-signing evidence may contribute to trust decisions but shall not independently establish financial authority.

### PART XII — SECURITY AND ZERO TRUST

### 34\. Native security architecture

```text
Security/
├── MacOSSecurityCoordinator.swift
├── SecurityCapabilities.swift
├── SecurityStatus.swift
├── Credentials/
│   ├── CredentialProvider.swift
│   ├── CredentialReference.swift
│   ├── ProtectedCredentialStore.swift
│   └── CredentialInvalidation.swift
├── Keychain/
│   ├── KeychainProvider.swift
│   ├── KeychainItemReference.swift
│   ├── KeychainAccessPolicy.swift
│   ├── KeychainAvailability.swift
│   └── KeychainErrorMapping.swift
├── Hardware/
│   ├── HardwareSecurityCapabilities.swift
│   ├── SecureEnclave/
│   │   ├── SecureEnclaveProvider.swift
│   │   ├── SecureEnclaveKeyReference.swift
│   │   └── SecureEnclaveAvailability.swift
│   ├── SecurityTokens/
│   │   ├── SecurityTokenBridge.swift
│   │   └── TokenReference.swift
│   └── SmartCards/
│       ├── SmartCardBridge.swift
│       └── SmartCardCapabilities.swift
├── Authentication/
│   ├── LocalAuthenticationBridge.swift
│   ├── AuthenticationRequest.swift
│   ├── AuthenticationResult.swift
│   └── AuthenticationEvidence.swift
├── Sandbox/
│   ├── SandboxCapabilities.swift
│   ├── SandboxContext.swift
│   └── SandboxAccessValidation.swift
├── Integrity/
│   ├── ApplicationIntegrity.swift
│   ├── NativeLibraryIntegrity.swift
│   ├── CodeSigningEvidence.swift
│   └── InstallationEvidence.swift
├── Filesystem/
│   ├── SecureFileCreation.swift
│   ├── FilePermissionPolicy.swift
│   └── FilesystemSecurityStatus.swift
├── Transport/
│   ├── SystemTrustBridge.swift
│   ├── CertificateTrustEvidence.swift
│   └── TrustConfiguration.swift
└── Verification/
    ├── SecuritySelfCheck.swift
    └── SecurityDiagnostics.swift
```

### 35\. Keychain integration

The macOS Keychain shall provide approved protected storage for applicable credentials and key references.

| Data                              | Storage policy                           |
| --------------------------------- | ---------------------------------------- |
| Session credentials               | Approved protected credential storage    |
| Device authentication keys        | Approved Keychain or hardware provider   |
| Cryptographic key references      | Protected reference storage              |
| Book encryption keys              | Existing authoritative key architecture  |
| User preferences                  | Ordinary preferences where non-sensitive |
| Financial records                 | Authoritative database adapters          |
| Temporary authentication evidence | Bounded protected lifetime               |

The Keychain shall not become a second financial database or independent Book key management authority.

Keychain access groups, item accessibility, synchronisation behaviour and user-presence requirements must be explicitly configured.

Automatic iCloud Keychain synchronisation shall not be assumed or enabled for financial credentials without an approved policy.

### 36\. Secure Enclave

Secure Enclave integration shall be optional and capability-driven.

Potential uses include hardware-protected device keys and approved cryptographic signing operations.

The architecture must account for the fact that Secure Enclave supports particular cryptographic operations and key types; it is not a general-purpose repository for arbitrary financial records or encryption secrets.

Devices without compatible hardware shall use approved alternative providers.

### 37\. Touch ID and local authentication

User requests protected operation

Authoritative security policy requires additional authentication

macOS Local Authentication presents approved challenge

Authentication evidence returned

Authoritative security decision evaluated

Operation permitted, denied or requires further approval

Touch ID may establish local user-presence or authentication evidence.

It must not independently establish that the authenticated person has authority to post transactions, access another organisation's Books or approve financial operations.

### 38\. App Sandbox and hardened runtime

The existing App Sandbox configuration shall be preserved.

The release architecture shall establish separate, compatible requirements for App Sandbox, hardened runtime, library validation, code signing and notarisation.

These are complementary controls, not interchangeable security mechanisms.

The release application shall not require routine administrator privileges.

### PART XIII — ENTITLEMENTS AND PRIVACY PERMISSIONS

### 39\. Entitlement architecture

```text
Entitlements/
├── README.md
├── ENTITLEMENT-CONTRACT.md
├── CapabilityMatrix.toml
├── Profiles/
│   ├── Development.md
│   ├── Profiling.md
│   ├── AppStore.md
│   ├── DeveloperID.md
│   └── Enterprise.md
├── Capabilities/
│   ├── NetworkClient.md
│   ├── UserSelectedFiles.md
│   ├── SecurityScopedBookmarks.md
│   ├── AudioInput.md
│   ├── Camera.md
│   ├── Printing.md
│   └── HardwareAccess.md
└── Verification/
    ├── EffectiveEntitlements.md
    └── EntitlementRegressionTests.md
```

The existing `DebugProfile.entitlements` and `Release.entitlements` shall remain the initial entitlement sources.

Additional release profiles should be introduced only if required by actual distribution-channel differences.

### 40\. Proposed entitlement reconciliation

| Entitlement                                       | Proposed policy                                       |
| ------------------------------------------------- | ----------------------------------------------------- |
| com.apple.security.app-sandbox                    | Preserve                                              |
| com.apple.security.network.client                 | Enable where connected functionality requires it      |
| com.apple.security.network.server                 | Development or separately justified listening service |
| com.apple.security.cs.allow-jit                   | Development only where required                       |
| com.apple.security.files.user-selected.read-only  | Prefer for import-only access                         |
| com.apple.security.files.user-selected.read-write | Enable when authorised export or editing requires it  |
| com.apple.security.files.bookmarks.app-scope      | Conditional persistent document access                |
| com.apple.security.device.audio-input             | Enable if recording is supported                      |
| com.apple.security.device.camera                  | Enable if camera capture is supported                 |
| com.apple.security.print                          | Enable if native printing is supported                |
| Application groups                                | Only for justified shared-container requirements      |
| Keychain access groups                            | Only for approved credential sharing                  |
| Library validation exceptions                     | Avoid unless independently justified                  |

The final signed application must be inspected to verify its effective entitlements.

### 41\. Info.plist expansion

The existing `Info.plist` shall be extended only with applicable declarations.

| Property                       | Intended purpose                                       |
| ------------------------------ | ------------------------------------------------------ |
| NSMicrophoneUsageDescription   | Explain audio recording                                |
| NSCameraUsageDescription       | Explain camera capture                                 |
| NSLocalNetworkUsageDescription | Where required for local-network capabilities          |
| NSBonjourServices              | Explicit supported service discovery where applicable  |
| CFBundleDocumentTypes          | Approved document associations                         |
| UTExportedTypeDeclarations     | Authoritative application-owned document types         |
| UTImportedTypeDeclarations     | Supported external document types                      |
| CFBundleURLTypes               | Approved custom URL schemes                            |
| NSAppTransportSecurity         | Secure transport policy without unnecessary exceptions |

Usage descriptions must explain genuine functionality and shall not request permissions for unimplemented features.

### 42\. Privacy manifest

```text
Runner/
└── PrivacyInfo.xcprivacy
```

The privacy manifest shall accurately describe applicable data collection, tracking declarations and required-reason API usage.

The manifest must be reconciled with the actual Flutter plugins, native dependencies and application behaviour.

It shall not contain invented privacy claims.

### PART XIV — IDENTITY, PRIVACY AND PERMISSIONS

### 43\. Identity

```text
Identity/
├── DeviceIdentityBridge.swift
├── InstallationIdentityBridge.swift
├── IdentityEvidenceBridge.swift
├── Authentication/
│   ├── AuthenticationSessionBridge.swift
│   └── NativeAuthenticationContext.swift
├── Sessions/
│   ├── SessionLifecycleBridge.swift
│   ├── SessionInvalidation.swift
│   └── DesktopLockSignal.swift
└── Recovery/
    ├── DeviceReenrolment.swift
    └── IdentityRecoveryBridge.swift
```

Device serial numbers, hardware identifiers and Apple Account information shall not be used as unnecessary persistent tracking identifiers.

### 44\. Privacy

```text
Privacy/
├── PrivacyCoordinator.swift
├── DataDisclosurePolicy.swift
├── Presentation/
│   ├── SensitiveWindowPolicy.swift
│   ├── ClipboardPrivacy.swift
│   ├── NotificationRedaction.swift
│   └── RecentDocumentPrivacy.swift
├── Consent/
│   ├── ConsentReference.swift
│   └── PermissionDisclosure.swift
├── Diagnostics/
│   ├── DiagnosticRedaction.swift
│   └── DiagnosticConsent.swift
└── Deletion/
    ├── LocalDataDeletionBridge.swift
    └── TemporaryDataCleanup.swift
```

macOS window protection capabilities shall not be represented as an absolute guarantee against screenshots, screen recording or privileged system access.

### 45\. Permissions

```text
Permissions/
├── PermissionCoordinator.swift
├── PermissionRegistry.swift
├── PermissionRequest.swift
├── PermissionResult.swift
├── Capabilities/
│   ├── CameraPermission.swift
│   ├── MicrophonePermission.swift
│   ├── FileAccessPermission.swift
│   ├── NotificationPermission.swift
│   ├── LocalNetworkPermission.swift
│   └── PeripheralPermission.swift
└── Recovery/
    ├── PermissionDenied.swift
    └── PermissionRevoked.swift
```

App Sandbox entitlements and macOS privacy authorisation are separate mechanisms.

A declared entitlement does not automatically establish user permission.

The application shall not request Full Disk Access, Accessibility control, Input Monitoring or Screen Recording permissions unless a separately justified capability genuinely requires them.

### PART XV — STORAGE AND FILESYSTEM INTEGRATION

### 46\. Storage architecture

```text
Storage/
├── MacOSStorageCoordinator.swift
├── StorageCapabilities.swift
├── StorageStatus.swift
├── Paths/
│   ├── ApplicationSupportPaths.swift
│   ├── SandboxContainerPaths.swift
│   ├── CachePaths.swift
│   ├── TemporaryPaths.swift
│   └── ConfigurationPaths.swift
├── Filesystem/
│   ├── FilesystemCapabilities.swift
│   ├── FilesystemIdentity.swift
│   ├── FilesystemPermissions.swift
│   └── FilesystemConstraints.swift
├── Protection/
│   ├── ProtectedStorageBridge.swift
│   ├── SecureDirectoryCreation.swift
│   ├── SymlinkPolicy.swift
│   └── FileAccessValidation.swift
├── Bookmarks/
│   ├── SecurityScopedBookmark.swift
│   ├── BookmarkAccessCoordinator.swift
│   ├── BookmarkRestoration.swift
│   └── StaleBookmarkRecovery.swift
├── Coordination/
│   ├── FileCoordinatorBridge.swift
│   └── ExternalFileChangeObserver.swift
├── Capacity/
│   ├── AvailableStorage.swift
│   ├── StoragePressure.swift
│   └── StorageConstraintBridge.swift
├── Removable/
│   ├── ExternalVolumeDiscovery.swift
│   ├── ExternalVolumePolicy.swift
│   └── VolumeDisconnectSignal.swift
├── Backup/
│   ├── BackupLocationBridge.swift
│   ├── BackupEligibility.swift
│   └── RestoreDetection.swift
├── Cleanup/
│   ├── TemporaryFileCleanup.swift
│   └── ReconstructableCacheCleanup.swift
└── Recovery/
    ├── StorageUnavailable.swift
    ├── InterruptedFileOperation.swift
    └── StorageRecoveryBridge.swift
```

### 47\. Native storage locations

| Location                  | Responsibility                                 |
| ------------------------- | ---------------------------------------------- |
| Application Support       | Approved persistent application data           |
| App Sandbox container     | Application-specific isolated resources        |
| Caches                    | Reconstructable information                    |
| Temporary directory       | Bounded temporary resources                    |
| Preferences               | Non-sensitive application preferences          |
| Keychain                  | Approved protected credentials                 |
| User-selected directories | Explicitly authorised document access          |
| External volumes          | Conditional import, export or approved storage |

Actual authoritative financial database paths shall be determined by the existing storage architecture.

Paths shall be resolved through supported operating-system APIs rather than hardcoded usernames or container locations.

### 48\. APFS and filesystem compatibility

| Filesystem or environment      | Required consideration                      |
| ------------------------------ | ------------------------------------------- |
| APFS                           | Primary macOS storage candidate             |
| Encrypted APFS                 | Compatible protected storage                |
| Case-sensitive APFS            | Path and filename compatibility             |
| HFS+                           | Conditional legacy compatibility            |
| External storage               | Disconnect and durability verification      |
| SMB/NFS                        | Explicit database compatibility assessment  |
| Cloud-synchronised directories | Restricted authoritative database placement |
| Read-only volumes              | Explicit capability restriction             |

APFS snapshots and filesystem encryption do not independently establish financial transaction correctness.

### 49\. Time Machine and backup

The application shall distinguish ordinary operating-system backups from authoritative financial backups.

Time Machine may protect approved application files, but database consistency, encryption, recoverability and restoration semantics must remain under authoritative storage control.

A live database must not be assumed recoverable merely because its files appear in an operating-system backup.

### 50\. Existing SQLite integration

The verified `sqflite_darwin` plugin requires particular attention.

The implementation team must inspect every consumer and classify its data.

| Classification                  | Required treatment                                                    |
| ------------------------------- | --------------------------------------------------------------------- |
| UI preferences                  | May remain local presentation state                                   |
| Reconstructable cache           | May remain if justified                                               |
| Temporary import staging        | Controlled and isolated                                               |
| Authoritative financial records | Must reconcile with Rust persistence authority                        |
| Credentials                     | Must migrate to approved protected storage if currently inappropriate |
| Synchronisation state           | Must reconcile with authoritative synchronisation                     |

There must not be competing authoritative financial databases maintained independently by Flutter and Rust.

### PART XVI — CONNECTIVITY, OFFLINE AND SELF-HOSTING

### 51\. Connectivity

```text
Connectivity/
├── ConnectivityBridge.swift
├── NetworkState.swift
├── NetworkCapabilities.swift
├── ExistingPlugins/
│   └── ConnectivityPlusIntegration.md
├── Discovery/
│   ├── NetworkPathBridge.swift
│   └── NetworkChangeObserver.swift
├── Constraints/
│   ├── ConstrainedNetwork.swift
│   ├── ExpensiveNetwork.swift
│   └── NetworkAvailability.swift
├── LocalNetwork/
│   ├── LocalNetworkCapabilities.swift
│   ├── BonjourDiscoveryBridge.swift
│   └── LocalServiceReference.swift
├── Trust/
│   ├── SystemTrustStore.swift
│   ├── PrivateCAConfiguration.swift
│   └── ConnectionSecurityContext.swift
└── Recovery/
    ├── ConnectivityLoss.swift
    └── ConnectivityRestoration.swift
```

The existing `connectivity_plus` plugin shall be reused wherever it adequately supplies required connectivity information.

Native Network framework integration shall address demonstrated capability gaps only.

### 52\. Self-hosting

| Connection environment        | Required behaviour                           |
| ----------------------------- | -------------------------------------------- |
| Completely offline            | Authorised local execution                   |
| Local network                 | Approved secure connectivity                 |
| Internet                      | Certificate-verified communication           |
| Private certificate authority | Explicit scoped trust                        |
| Enterprise VPN                | Compatible secure connection                 |
| Intermittent connectivity     | Recoverable operation                        |
| Restricted network            | Appropriate capability degradation           |
| Federated installation        | Existing authoritative federation interfaces |

Self-hosting shall not require disabling TLS certificate validation or globally weakening App Transport Security.

### 53\. Offline execution

```text
Offline/
├── OfflineEnvironment.swift
├── OfflineCapabilityBridge.swift
├── OfflineAvailability.swift
├── LocalExecutionBridge.swift
├── Deferred/
│   ├── DeferredExecutionSignal.swift
│   └── DeferredExecutionStatus.swift
└── Restoration/
    ├── OfflineStartup.swift
    └── OfflineRecovery.swift
```

### 54\. Synchronisation integration

```text
Synchronisation/
├── SynchronisationBridge.swift
├── SynchronisationStatus.swift
├── Triggers/
│   ├── ConnectivityTrigger.swift
│   ├── StartupTrigger.swift
│   ├── BackgroundTrigger.swift
│   └── UserInitiatedTrigger.swift
├── Constraints/
│   ├── NetworkConstraints.swift
│   ├── PowerConstraints.swift
│   └── StorageConstraints.swift
└── Recovery/
    ├── InterruptedSynchronisation.swift
    └── SynchronisationResumption.swift
```

Replication, conflict resolution, distributed consistency and financial reconciliation shall remain outside the native macOS host.

The application must not create a second independent synchronisation queue.

### PART XVII — NOTIFICATIONS

### 55\. Notification integration

```text
Notifications/
├── NotificationCoordinator.swift
├── NotificationCapabilities.swift
├── Providers/
│   ├── UserNotificationsProvider.swift
│   └── NotificationProviderAvailability.swift
├── Delivery/
│   ├── NotificationDelivery.swift
│   ├── NotificationUpdate.swift
│   └── NotificationCancellation.swift
├── Actions/
│   ├── NotificationActionHandler.swift
│   └── NotificationActionValidation.swift
├── Privacy/
│   ├── NotificationContentRedaction.swift
│   └── NotificationVisibilityPolicy.swift
└── Recovery/
    └── NotificationProviderUnavailable.swift
```

Native notifications shall integrate with supported macOS notification services.

Sensitive financial balances, account information and private documents shall not appear in notification previews by default.

Remote notifications may be supported where authorised, but Apple Push Notification service shall not become a mandatory dependency for offline or self-hosted financial execution.

### PART XVIII — MULTIMODAL CAPTURE AND STREAMING

### 56\. Native capture

```text
Capture/
├── CaptureCoordinator.swift
├── CaptureCapabilities.swift
├── CaptureResult.swift
├── Camera/
│   ├── CameraProviderBridge.swift
│   ├── CameraDiscovery.swift
│   ├── CameraSession.swift
│   └── CameraInterruption.swift
├── Audio/
│   ├── RecordingPluginIntegration.md
│   ├── AudioCapabilities.swift
│   ├── AudioDeviceObserver.swift
│   └── AudioInterruption.swift
├── Video/
│   ├── VideoCaptureBridge.swift
│   └── VideoStreamAccess.swift
├── Scanner/
│   ├── ScannerProviderBridge.swift
│   ├── ScannerDiscovery.swift
│   └── ScannedDocumentAccess.swift
├── Continuity/
│   ├── ContinuityCameraCapabilities.swift
│   └── ExternalCaptureAvailability.swift
├── Streams/
│   ├── CaptureStreamReference.swift
│   ├── CaptureStreamBridge.swift
│   └── CaptureStreamCancellation.swift
└── Temporary/
    ├── CaptureTemporaryStorage.swift
    └── CaptureCleanup.swift
```

### 57\. Native capture technologies

| Technology                   | Potential integration                     |
| ---------------------------- | ----------------------------------------- |
| Existing record_macos plugin | Audio recording                           |
| AVFoundation                 | Compatible camera and audiovisual capture |
| Core Audio                   | Device capabilities                       |
| Image Capture Core           | Supported scanners and cameras            |
| Continuity Camera            | Compatible Apple device capture           |
| Native file selection        | Existing document import                  |
| Apple Vision                 | Optional approved recognition backend     |

Apple Vision, if adopted, shall be integrated as a provider under the authoritative multimodal architecture.

The macOS host must not implement a competing OCR pipeline, accounting classification engine or financial intelligence system.

Camera

Audio

Scanner

### macOS native capture integration

Permissions, device access and streaming

### Authoritative multimodal architecture

OCR, extraction, interpretation and classification

### User review and financial processing

### PART XIX — DOCUMENTS, SHARING AND PRINTING

### 58\. Documents

```text
Documents/
├── DocumentCoordinator.swift
├── DocumentMetadata.swift
├── Selection/
│   ├── FileSelectorIntegration.md
│   ├── OpenPanelBridge.swift
│   ├── SavePanelBridge.swift
│   └── DocumentAccessReference.swift
├── Access/
│   ├── SecurityScopedDocumentAccess.swift
│   ├── DocumentPermission.swift
│   └── DocumentAccessValidation.swift
├── Types/
│   ├── UniformTypeIdentifierBridge.swift
│   └── SupportedDocumentTypes.swift
├── Streaming/
│   ├── DocumentInputStream.swift
│   ├── DocumentOutputStream.swift
│   └── DocumentStreamCancellation.swift
├── DragDrop/
│   ├── DocumentDropHandler.swift
│   └── DroppedContentValidation.swift
├── Preview/
│   ├── QuickLookBridge.swift
│   └── PreviewPrivacyPolicy.swift
└── Recovery/
    ├── DocumentUnavailable.swift
    └── InterruptedDocumentAccess.swift
```

The existing `file_selector_macos` plugin shall be the first integration considered for native file selection.

Security-scoped access shall be balanced and released correctly.

Large documents must support bounded streaming instead of requiring complete loading into memory.

### 59\. Sharing

```text
Sharing/
├── SharingCoordinator.swift
├── SharingRequest.swift
├── SharingResult.swift
├── Outgoing/
│   ├── SharingServiceBridge.swift
│   ├── ExportDocumentBridge.swift
│   └── ExternalApplicationBridge.swift
├── Incoming/
│   ├── IncomingDocumentHandler.swift
│   └── IncomingContentValidation.swift
├── Continuity/
│   ├── HandoffCapabilities.swift
│   └── HandoffPrivacyPolicy.swift
└── Cleanup/
    └── SharedContentCleanup.swift
```

AirDrop and other native sharing mechanisms may be supported through authorised user-directed sharing.

Handoff and cross-device continuity shall not automatically transfer sensitive financial records or credentials.

### 60\. Printing

```text
Printing/
├── PrintCoordinator.swift
├── PrintRequest.swift
├── PrintResult.swift
├── Providers/
│   ├── AppKitPrintBridge.swift
│   ├── PrintOperationBridge.swift
│   └── AirPrintCapabilities.swift
├── Devices/
│   ├── PrinterDiscovery.swift
│   └── PrinterCapabilities.swift
├── Presentation/
│   ├── PrintPreviewBridge.swift
│   └── PageConfiguration.swift
└── Recovery/
    ├── PrintFailure.swift
    └── InterruptedPrint.swift
```

Financial reports, statements, invoices and other financial documents shall be generated by their authoritative components.

The macOS host shall only coordinate native preview and printing.

### PART XX — LINKS AND APPLICATION ACTIVATION

### 61\. External links

```text
Links/
├── LinkCoordinator.swift
├── LinkValidation.swift
├── URLSchemeBridge.swift
├── Activation/
│   ├── ApplicationActivation.swift
│   ├── DocumentActivation.swift
│   └── ExternalURLActivation.swift
├── Routing/
│   ├── LinkRoutingBridge.swift
│   └── AuthenticationRouting.swift
└── Security/
    ├── UntrustedLinkHandling.swift
    └── LinkScopeValidation.swift
```

External links, Finder document opening, Apple Events and other activation requests shall be treated as untrusted input.

Opening an external financial document shall not automatically authorise or post financial transactions.

### PART XXI — ACCESSIBILITY, LOCALISATION AND INPUT

### 62\. Accessibility

```text
Accessibility/
├── AccessibilityCapabilities.swift
├── AccessibilitySettingsBridge.swift
├── VoiceOverCapabilities.swift
├── AccessibilityNotificationBridge.swift
├── ReducedMotionBridge.swift
├── ContrastSettingsBridge.swift
├── KeyboardAccessibility.swift
└── AccessibilityDiagnostics.swift
```

The macOS application shall integrate with supported native accessibility technologies.

Flutter shall remain responsible for application accessibility semantics.

### 63\. Localisation

```text
Localisation/
├── LocaleBridge.swift
├── LocaleChangeObserver.swift
├── TimeZoneBridge.swift
├── RegionalSettingsBridge.swift
├── CalendarSettingsBridge.swift
└── LayoutDirectionBridge.swift
```

Device locale, language, time zone and regional preferences shall affect presentation without silently altering authoritative financial semantics.

### 64\. Input

```text
Input/
├── InputCapabilities.swift
├── Keyboard/
│   ├── KeyboardBridge.swift
│   ├── KeyboardShortcuts.swift
│   └── KeyboardLayout.swift
├── Pointer/
│   ├── PointerBridge.swift
│   └── PointerCapabilities.swift
├── Trackpad/
│   ├── TrackpadCapabilities.swift
│   └── GestureIntegration.swift
├── Text/
│   ├── InputMethodBridge.swift
│   └── TextInputCapabilities.swift
└── Clipboard/
    ├── PasteboardBridge.swift
    └── SensitiveClipboardPolicy.swift
```

Native keyboard shortcuts, international input methods and trackpad interaction shall support productive financial workflows.

The host must not install global keyboard monitoring merely to implement application shortcuts.

### PART XXII — DEVICES AND PERIPHERALS

### 65\. Device capabilities

```text
Devices/
├── DeviceCapabilities.swift
├── DeviceProfile.swift
├── HardwareDiscovery.swift
├── OperatingSystemDiscovery.swift
├── Architecture/
│   ├── ArchitectureDetection.swift
│   ├── AppleSiliconCapabilities.swift
│   ├── IntelCapabilities.swift
│   └── TranslationEnvironment.swift
├── Graphics/
│   ├── GraphicsCapabilities.swift
│   └── RenderingEnvironment.swift
└── Configuration/
    ├── DeviceConfiguration.swift
    └── ConfigurationChangeObserver.swift
```

### 66\. Peripheral integration

```text
Peripherals/
├── PeripheralCoordinator.swift
├── PeripheralCapabilities.swift
├── Discovery/
│   ├── PeripheralDiscovery.swift
│   └── DeviceChangeObserver.swift
├── USB/
│   ├── USBDeviceCapabilities.swift
│   └── USBDeviceBridge.swift
├── Bluetooth/
│   ├── BluetoothCapabilities.swift
│   └── BluetoothDeviceBridge.swift
├── Barcode/
│   ├── BarcodeScannerBridge.swift
│   └── BarcodeInputReference.swift
├── Weighing/
│   ├── WeighingDeviceBridge.swift
│   └── MeasurementEvidence.swift
├── Serial/
│   ├── SerialDeviceBridge.swift
│   └── SerialDeviceCapabilities.swift
├── Printing/
│   ├── ReceiptPrinterBridge.swift
│   └── LabelPrinterBridge.swift
├── SecurityTokens/
│   ├── SecurityTokenDiscovery.swift
│   └── TokenConnectionSignal.swift
└── Recovery/
    ├── PeripheralDisconnected.swift
    └── PeripheralReconnection.swift
```

### 66.1 Target peripheral capabilities

| Peripheral                | Intended responsibility                  |
| ------------------------- | ---------------------------------------- |
| Barcode scanner           | Product and document identification      |
| Receipt printer           | Authorised receipt printing              |
| Label printer             | Catalogue and inventory labels           |
| Document scanner          | Document capture                         |
| Electronic weighing scale | Measurement evidence                     |
| Smart card reader         | Approved identity integration            |
| Hardware security key     | Authentication evidence                  |
| External camera           | Multimodal capture                       |
| External storage          | Approved import and export               |
| Serial device             | Compatible industry-specific integration |

Peripheral integration shall reuse existing system frameworks and approved device libraries.

The macOS host shall not own inventory valuation, measurement conversion or financial transaction semantics.

### PART XXIII — POWER AND RESOURCE MANAGEMENT

### 67\. Power management

```text
Power/
├── PowerCoordinator.swift
├── PowerState.swift
├── Battery/
│   ├── BatteryState.swift
│   ├── ChargingState.swift
│   └── PowerSourceBridge.swift
├── Thermal/
│   ├── ThermalCapabilities.swift
│   └── ThermalStateObserver.swift
├── Sleep/
│   ├── SystemSleepObserver.swift
│   ├── SystemWakeObserver.swift
│   └── SleepActivityPolicy.swift
├── Efficiency/
│   ├── LowPowerModeBridge.swift
│   ├── AppNapPolicy.swift
│   └── PowerAwareWork.swift
└── Recovery/
    └── PowerRestorationSignal.swift
```

### 68\. Resource management

```text
Resources/
├── ResourceCoordinator.swift
├── ResourceProfile.swift
├── Memory/
│   ├── MemoryCapacity.swift
│   ├── MemoryPressureObserver.swift
│   └── MemoryConstraintBridge.swift
├── Processing/
│   ├── ProcessorCapacity.swift
│   ├── ProcessorConstraints.swift
│   └── RuntimeProcessingSignal.swift
├── Storage/
│   ├── StoragePressureObserver.swift
│   └── StorageConstraintBridge.swift
├── Graphics/
│   ├── GraphicsResourceProfile.swift
│   └── RenderingConstraintBridge.swift
└── Adaptation/
    ├── ResourceProfileDiscovery.swift
    └── RuntimeResourceSignal.swift
```

### 69\. Adaptive execution

| Device condition         | Required behaviour                       |
| ------------------------ | ---------------------------------------- |
| Low battery              | Reduce discretionary workloads           |
| Low Power Mode           | Adapt optional background processing     |
| Thermal pressure         | Reduce non-essential intensive workloads |
| Limited memory           | Release reconstructable caches           |
| Storage exhaustion       | Refuse unsafe writes                     |
| Intermittent electricity | Maintain interruption-safe operation     |
| Expensive network        | Reduce discretionary transfers           |
| High-capacity Mac        | Permit resource-aware runtime expansion  |
| System sleep             | Coordinate safe interruption             |
| System wake              | Restore approved execution               |

The application shall not disable macOS power-saving mechanisms globally.

Temporary activity assertions may be used for justified operations with bounded lifetimes.

No power-saving decision shall compromise financial integrity.

### PART XXIV — ENTERPRISE AND MANAGED DEVICES

### 70\. Enterprise integration

```text
Enterprise/
├── EnterpriseCapabilities.swift
├── ManagedConfigurationBridge.swift
├── ManagedInstallationContext.swift
├── Configuration/
│   ├── ManagedPreferencesBridge.swift
│   ├── EnterpriseEndpointConfiguration.swift
│   ├── EnterpriseTrustConfiguration.swift
│   └── ManagedRestrictions.swift
├── Identity/
│   ├── EnterpriseIdentityEvidence.swift
│   └── AuthenticationProviderBridge.swift
├── Security/
│   ├── ManagedCredentialBridge.swift
│   ├── EnterprisePolicyEvidence.swift
│   └── ManagedDataBoundary.swift
├── Deployment/
│   ├── ManagedDeploymentContext.swift
│   └── InstallationPolicy.swift
└── Workstations/
    ├── SharedWorkstationPolicy.swift
    ├── WorkstationSessionBridge.swift
    └── RestrictedSessionCleanup.swift
```

Potential integrations include MDM-managed configuration, managed preferences, enterprise certificates and approved enterprise authentication providers.

The application shall not become an independent MDM platform.

Enterprise management authority must not automatically grant access to unrelated personal Books.

### PART XXV — RESILIENCE AND RECOVERY

### 71\. Recovery

```text
Recovery/
├── MacOSRecoveryCoordinator.swift
├── RecoveryState.swift
├── RecoveryResult.swift
├── Process/
│   ├── ProcessTerminationRecovery.swift
│   ├── InterruptedSessionRecovery.swift
│   └── AbnormalExitDetection.swift
├── Engine/
│   ├── NativeEngineRecovery.swift
│   └── EngineAvailabilityRecovery.swift
├── Storage/
│   ├── StorageRecoveryBridge.swift
│   └── StorageAvailabilityRecovery.swift
├── Operations/
│   ├── PendingOperationReference.swift
│   ├── OperationOutcomeResolution.swift
│   └── InterruptedOperationRecovery.swift
├── Power/
│   ├── UnexpectedPowerLoss.swift
│   └── ResumeRecovery.swift
├── Credentials/
│   ├── KeychainRecovery.swift
│   └── CredentialAvailabilityRecovery.swift
└── Diagnostics/
    ├── RecoveryEvidence.swift
    └── RecoveryFailure.swift
```

### 72\. Financial operation recovery

User submits financial operation

Application crashes, Mac loses power or operation is interrupted

Restore authoritative runtime

### Resolve authoritative operation outcome

Committed

Display existing result

Not committed

Authorised safe retry

Indeterminate

Reconcile before retry

A lost application response does not establish that a financial operation failed.

The host must never blindly repeat a financial command after a timeout, force-quit or application restart.

### 73\. Failure isolation

| Failure                      | Required isolation                              |
| ---------------------------- | ----------------------------------------------- |
| Printer failure              | Printing                                        |
| Camera unavailable           | Camera capture                                  |
| Microphone unavailable       | Audio recording                                 |
| Touch ID unavailable         | Applicable authentication capability            |
| Keychain locked              | Protected credential access                     |
| Notification failure         | Notification delivery                           |
| External storage disconnects | Affected storage operation                      |
| One window fails             | Affected presentation context where recoverable |
| One Book encounters an error | Authoritative Book-specific isolation           |
| Network failure              | Connected operations                            |
| Native engine failure        | Safe financial execution restriction            |
| Database corruption          | Authoritative recovery                          |
| Apple service unavailable    | Only dependent optional functionality           |

Optional Apple services shall not become unnecessary single points of failure for Vimbai.

### PART XXVI — UPDATES AND DIAGNOSTICS

### 74\. Application updates

```text
Updates/
├── UpdateCoordinator.swift
├── InstalledVersion.swift
├── Distribution/
│   ├── AppStoreUpdateContext.swift
│   ├── DeveloperIDUpdateContext.swift
│   └── ManagedUpdateContext.swift
├── Compatibility/
│   ├── EngineUpdateCompatibility.swift
│   ├── ContractUpdateCompatibility.swift
│   └── DataCompatibilityBridge.swift
├── Installation/
│   ├── UpdatePreparation.swift
│   └── UpdateCompletion.swift
└── Recovery/
    ├── InterruptedUpdate.swift
    └── RollbackEligibility.swift
```

Updates shall respect the installation channel.

Mac App Store installations shall not be overwritten by an independent application updater.

Direct-distribution update mechanisms shall verify signatures, provenance and compatibility.

Database migrations remain under authoritative persistence control.

### 75\. Diagnostics

```text
Diagnostics/
├── MacOSDiagnostics.swift
├── DiagnosticEvent.swift
├── Logging/
│   ├── PlatformLogger.swift
│   ├── UnifiedLoggingBridge.swift
│   ├── LogRedaction.swift
│   └── DiagnosticCategory.swift
├── Metrics/
│   ├── PlatformMetrics.swift
│   ├── ResourceMetrics.swift
│   └── PerformanceMetrics.swift
├── Failures/
│   ├── NativeFailureReport.swift
│   ├── CrashReportBridge.swift
│   └── EngineFailureBridge.swift
├── Health/
│   ├── PlatformHealth.swift
│   ├── EngineHealthBridge.swift
│   └── StorageHealthBridge.swift
└── Export/
    ├── DiagnosticExport.swift
    └── DiagnosticConsent.swift
```

Apple Unified Logging and compatible performance instrumentation may be used.

Financial records, credentials, private keys and unredacted financial documents must not appear in production logs.

Diagnostic exports shall be local and user-controlled unless an authorised enterprise policy establishes another permitted mechanism.

### PART XXVII — NATIVE RESOURCES AND LOCALISATION

### 76\. Expanded assets

```text
Runner/
├── Assets.xcassets/
│   ├── Contents.json
│   ├── AppIcon.appiconset/
│   │   ├── Contents.json
│   │   ├── app_icon_16.png
│   │   ├── app_icon_32.png
│   │   ├── app_icon_64.png
│   │   ├── app_icon_128.png
│   │   ├── app_icon_256.png
│   │   ├── app_icon_512.png
│   │   └── app_icon_1024.png
│   ├── AccentColor.colorset/
│   │   └── Contents.json
│   └── NativeStatus/
│       └── Contents.json
├── Base.lproj/
│   └── MainMenu.xib
├── Localizable.xcstrings
└── InfoPlist.xcstrings
```

Existing application icons shall be preserved until an approved branding update.

Native resources shall contain only assets required by macOS platform integration.

Flutter remains the primary owner of application presentation assets.

### PART XXVIII — XCODE AND BUILD ENGINEERING

### 77\. Expanded Xcode project

```text
Runner.xcodeproj/
├── project.pbxproj
├── project.xcworkspace/
│   └── xcshareddata/
│       └── IDEWorkspaceChecks.plist
└── xcshareddata/
    ├── xcschemes/
    │   └── Runner.xcscheme
    └── xctestplans/
        ├── NativeUnitTests.xctestplan
        ├── NativeIntegrationTests.xctestplan
        └── PlatformConformance.xctestplan
```

The existing project uses explicit source and resource membership.

Adding files to the filesystem is insufficient: every authored source and resource must be assigned to the appropriate Xcode target and build phase.

### 78\. Workspace

```text
Runner.xcworkspace/
├── contents.xcworkspacedata
└── xcshareddata/
    └── IDEWorkspaceChecks.plist
```

The existing workspace shall remain the primary development workspace.

Additional Swift packages should be introduced only where necessary.

### 79\. Build configurations

```text
Runner/Configs/
├── AppInfo.xcconfig
├── Debug.xcconfig
├── Release.xcconfig
├── Warnings.xcconfig
├── Profile.xcconfig
├── Common.xcconfig
├── Deployment.xcconfig
├── Architectures.xcconfig
├── NativeEngine.xcconfig
├── Security.xcconfig
├── Distribution/
│   ├── AppStore.xcconfig
│   ├── DeveloperID.xcconfig
│   └── ManagedDistribution.xcconfig
└── Testing/
    ├── UnitTests.xcconfig
    ├── IntegrationTests.xcconfig
    └── Sanitizers.xcconfig
```

Configuration layering shall preserve Flutter-generated settings.

There must be one authoritative source for each build setting.

### 80\. Build directory

```text
Build/
├── README.md
├── BUILD-DESIGN.md
├── BUILD-CONTRACT.md
├── Toolchains/
│   ├── XcodeCompatibility.md
│   ├── SwiftCompatibility.md
│   ├── FlutterCompatibility.md
│   └── RustCompatibility.md
├── Dependencies/
│   ├── SwiftPackagePolicy.md
│   ├── FlutterPluginPolicy.md
│   └── NativeDependencyPolicy.md
├── Architectures/
│   ├── AppleSilicon.md
│   ├── Intel.md
│   └── Universal.md
├── Integration/
│   ├── FlutterAssemble.md
│   ├── RustBuildIntegration.md
│   ├── FrameworkEmbedding.md
│   └── ResourceEmbedding.md
└── Verification/
    ├── BuildConfigurationVerification.md
    ├── DependencyVerification.md
    └── BuildProvenance.md
```

### 81\. Build hardening

| Control                    | Required treatment                                  |
| -------------------------- | --------------------------------------------------- |
| App Sandbox                | Preserve                                            |
| Hardened runtime           | Establish for applicable release channels           |
| Library validation         | Preserve unless justified exception                 |
| Production signing         | Mandatory                                           |
| Debug entitlements         | Excluded from production unless explicitly required |
| User script sandboxing     | Assess and enable where compatible                  |
| Swift concurrency checking | Controlled migration                                |
| Native sanitizers          | Development and testing                             |
| Dependency verification    | Mandatory                                           |
| Architecture verification  | Mandatory                                           |
| Native artifact provenance | Mandatory                                           |
| Secret handling            | External protected configuration                    |

Production builds shall fail verification when required signing or integrity controls are missing.

### PART XXIX — SIGNING AND NOTARISATION

### 82\. Signing architecture

```text
Signing/
├── README.md
├── SIGNING-DESIGN.md
├── SIGNING-CONTRACT.md
├── Identities/
│   ├── DevelopmentSigning.md
│   ├── DeveloperIDSigning.md
│   ├── AppStoreSigning.md
│   └── InstallerSigning.md
├── Certificates/
│   ├── CertificateLifecycle.md
│   ├── CertificateRotation.md
│   └── CertificateRevocation.md
├── Provisioning/
│   ├── ProvisioningPolicy.md
│   └── EntitlementCompatibility.md
├── Notarisation/
│   ├── NotarisationWorkflow.md
│   ├── NotarisationEvidence.md
│   └── StaplingVerification.md
├── Secrets/
│   ├── SigningSecretPolicy.md
│   └── CIKeychainPolicy.md
└── Verification/
    ├── CodeSignatureVerification.md
    ├── NestedCodeVerification.md
    ├── GatekeeperVerification.md
    └── EffectiveEntitlementVerification.md
```

### 83\. Release signing pipeline

Verified source revision

Build Flutter and authoritative Rust artifacts

Verify architecture and dependency compatibility

Assemble application bundle

Sign embedded executable code

Sign application with approved identity

Notarise where required by distribution channel

Staple applicable notarisation ticket

Verify signature, entitlements and Gatekeeper assessment

Publish signed artifact and provenance

Private signing keys, certificates containing private keys, provisioning credentials and notarisation secrets shall never be committed to the repository.

### PART XXX — PACKAGING AND DISTRIBUTION

### 84\. Packaging

```text
Packaging/
├── README.md
├── PACKAGING-DESIGN.md
├── PACKAGING-CONTRACT.md
├── Application/
│   ├── ApplicationBundleLayout.md
│   ├── FrameworkLayout.md
│   └── ResourceLayout.md
├── DMG/
│   ├── DiskImageConfiguration.md
│   ├── DiskImageLayout.md
│   └── DiskImageVerification.md
├── PKG/
│   ├── Distribution.xml.in
│   ├── InstallerConfiguration.md
│   └── InstallerVerification.md
├── Archive/
│   ├── ArchiveConfiguration.md
│   └── ArchiveVerification.md
├── AppStore/
│   ├── ExportConfiguration.plist
│   └── SubmissionValidation.md
└── Verification/
    ├── PackageContents.md
    ├── InstallationTests.md
    ├── UpgradeTests.md
    └── RemovalTests.md
```

### 85\. Target application bundle

```text
Vimbai.app/
└── Contents/
    ├── Info.plist
    ├── MacOS/
    │   └── Application executable
    ├── Frameworks/
    │   ├── FlutterMacOS.framework/
    │   ├── App.framework/
    │   ├── Required plugin frameworks
    │   └── Approved Rust native artifacts
    ├── Resources/
    │   ├── Application resources
    │   ├── Privacy manifest
    │   └── Localised resources
    └── _CodeSignature/
```

This is the proposed distribution layout, subject to the actual Flutter and native library embedding mechanism.

User financial databases must not reside inside the signed application bundle.

### 86\. Distribution formats

Mac App Store

Apple-managed application distribution, signing and applicable review requirements.

DMG

Direct distribution of the signed and notarised application.

PKG

Signed installer for managed and enterprise deployments.

ZIP archive

Direct distribution of the signed application while preserving bundle metadata.

Offline distribution

Verified installation artifacts for disconnected environments.

### 87\. Distribution directory

```text
Distribution/
├── README.md
├── DISTRIBUTION-DESIGN.md
├── DISTRIBUTION-CONTRACT.md
├── AppStore/
│   ├── SubmissionPolicy.md
│   ├── MetadataRequirements.md
│   ├── PrivacyDeclarations.md
│   └── ReviewPreparation.md
├── Direct/
│   ├── DeveloperIDDistribution.md
│   ├── DirectDownload.md
│   ├── OfflineDistribution.md
│   └── ArtifactVerification.md
├── Enterprise/
│   ├── ManagedDeployment.md
│   ├── MDMDeployment.md
│   └── AirGappedInstallation.md
└── Releases/
    ├── ReleaseManifest.schema.json
    ├── ReleaseChecklist.md
    └── ReleaseProvenance.md
```

Mac App Store distribution shall not be the only supported distribution mechanism.

Direct distribution shall support the project's sovereign and self-hosted operating objectives, subject to Apple platform security and applicable distribution requirements.

### 88\. Release artifacts

| Artifact              | Purpose                                    |
| --------------------- | ------------------------------------------ |
| .app                  | Native application bundle                  |
| .dmg                  | Direct application distribution            |
| .pkg                  | Installer distribution                     |
| .zip                  | Portable signed application archive        |
| .xcarchive            | Controlled build and distribution archive  |
| .dSYM                 | Controlled native diagnostics              |
| SBOM                  | Dependency inventory                       |
| SHA-256 manifest      | Artifact integrity                         |
| Signature evidence    | Authenticity verification                  |
| Notarisation evidence | Applicable Apple distribution verification |
| Build provenance      | Source and toolchain traceability          |

### PART XXXI — COMPATIBILITY

### 89\. Compatibility architecture

```text
Compatibility/
├── README.md
├── MACOS-COMPATIBILITY.md
├── OperatingSystems/
│   ├── MinimumDeploymentTarget.md
│   ├── macOS12.md
│   ├── macOS13.md
│   ├── macOS14.md
│   ├── macOS15.md
│   └── LaterVersions.md
├── Hardware/
│   ├── AppleSilicon.md
│   ├── Intel.md
│   ├── SecureEnclave.md
│   ├── TouchID.md
│   └── PeripheralCompatibility.md
├── Environments/
│   ├── SandboxedApplication.md
│   ├── ManagedWorkstation.md
│   ├── VirtualMachine.md
│   └── OfflineEnvironment.md
├── Libraries/
│   ├── NativeABICompatibility.md
│   ├── FrameworkCompatibility.md
│   └── PluginCompatibility.md
└── Toolchains/
    ├── XcodeFlutterMatrix.md
    ├── RustAppleMatrix.md
    └── SwiftCompatibility.md
```

### 90\. Operating-system support

The existing minimum deployment target is macOS 12.0.

This shall remain the baseline until the complete Flutter, Swift Testing, Xcode, native library and plugin compatibility matrix has been verified.

Newer native APIs shall use availability checks and compatible fallback behaviour where possible.

No unsupported operating-system version shall be advertised as production-ready.

### PART XXXII — CONFIGURATION GOVERNANCE

### 91\. Configuration

```text
Configuration/
├── README.md
├── CONFIGURATION-CONTRACT.md
├── Platform/
│   ├── PlatformCapabilities.schema.json
│   └── PlatformConfiguration.schema.json
├── Runtime/
│   ├── RuntimeIntegration.md
│   ├── ResourceProfile.schema.json
│   └── InstancePolicy.schema.json
├── Security/
│   ├── CredentialProviderPolicy.md
│   ├── FilesystemProtectionPolicy.md
│   └── SandboxPolicy.md
├── Distribution/
│   ├── DistributionProfile.schema.json
│   └── DistributionCapabilities.md
└── Validation/
    ├── ConfigurationValidation.md
    └── ConfigurationPrecedence.md
```

Configuration shall describe native platform behaviour.

It shall not establish a competing source of financial, security, identity or commercial policy.

### PART XXXIII — SECURITY AND PRIVACY SPECIFICATIONS

### 92\. Security documentation

```text
Security/
├── README.md
├── MACOS-SECURITY-CONTRACT.md
├── ThreatModel/
│   ├── TrustBoundaries.md
│   ├── MaliciousLocalProcesses.md
│   ├── SharedWorkstations.md
│   ├── CredentialTheft.md
│   ├── MaliciousNativeLibraries.md
│   ├── CompromisedDesktopSession.md
│   ├── FilesystemAttacks.md
│   └── SupplyChain.md
├── Controls/
│   ├── Keychain.md
│   ├── SecureEnclave.md
│   ├── LocalAuthentication.md
│   ├── AppSandbox.md
│   ├── HardenedRuntime.md
│   ├── TransportSecurity.md
│   ├── CodeSigning.md
│   └── Notarisation.md
└── Verification/
    ├── CredentialVerification.md
    ├── LibraryIntegrityVerification.md
    ├── SandboxVerification.md
    └── ReleaseSecurityVerification.md
```

### 93\. Privacy documentation

```text
Privacy/
├── README.md
├── MACOS-PRIVACY-CONTRACT.md
├── DataInventory.md
├── PermissionMinimisation.md
├── PrivacyManifestPolicy.md
├── DesktopSessionPrivacy.md
├── ClipboardPrivacy.md
├── NotificationPrivacy.md
├── DiagnosticDisclosure.md
├── CrashDumpPolicy.md
├── TemporaryDataPolicy.md
├── BackupPrivacy.md
├── CloudIntegrationPolicy.md
└── DistributionDisclosures.md
```

Vimbai shall not require iCloud, Apple Account authentication or cloud document synchronisation for authorised local financial operation.

### PART XXXIV — PERFORMANCE

### 94\. Performance specifications

```text
Performance/
├── README.md
├── PERFORMANCE-CONTRACT.md
├── Startup/
│   ├── ColdStart.md
│   ├── WarmStart.md
│   └── NativeEngineInitialisation.md
├── Responsiveness/
│   ├── MainActorResponsiveness.md
│   ├── FramePerformance.md
│   └── NativeInvocation.md
├── Resources/
│   ├── Memory.md
│   ├── Processor.md
│   ├── Graphics.md
│   ├── Storage.md
│   ├── Battery.md
│   └── Thermal.md
└── Workloads/
    ├── OfflineAccounting.md
    ├── LargeBook.md
    ├── MultiWindow.md
    ├── DocumentStreaming.md
    └── Synchronisation.md
```

Performance targets shall be established through reproducible benchmarks on actual supported devices.

The architecture shall not invent universal throughput, memory or transaction limits.

### PART XXXV — TESTING ARCHITECTURE

### 95\. Expanded existing RunnerTests

```text
RunnerTests/
├── RunnerTests.swift
├── README.md
├── Foundation/
│   ├── PlatformResultTests.swift
│   └── CapabilityTests.swift
├── Bootstrap/
│   └── BootstrapCoordinatorTests.swift
├── Lifecycle/
│   ├── ApplicationLifecycleTests.swift
│   └── TerminationTests.swift
├── Process/
│   └── InstancePolicyTests.swift
├── Engine/
│   ├── NativeEngineIntegrationTests.swift
│   └── ABICompatibilityTests.swift
├── Bridge/
│   ├── RequestValidationTests.swift
│   └── CallbackLifetimeTests.swift
├── Execution/
│   ├── ConcurrencyTests.swift
│   └── CancellationTests.swift
├── Security/
│   ├── KeychainIntegrationTests.swift
│   ├── AuthenticationEvidenceTests.swift
│   ├── SandboxTests.swift
│   └── LibraryIntegrityTests.swift
├── Storage/
│   ├── StoragePathTests.swift
│   ├── BookmarkAccessTests.swift
│   └── ProtectedStorageTests.swift
├── Privacy/
│   ├── DiagnosticRedactionTests.swift
│   └── PermissionTests.swift
├── Recovery/
│   ├── InterruptedOperationTests.swift
│   ├── ProcessRecoveryTests.swift
│   └── PowerInterruptionTests.swift
├── Compatibility/
│   ├── OperatingSystemTests.swift
│   └── ArchitectureTests.swift
└── Fixtures/
    └── NativeTestFixtures.swift
```

The existing Swift Testing architecture shall be expanded using actual executable tests and assertions.

Tests must be discovered and executed by the configured test runner.

### 96\. Native UI tests

```text
RunnerUITests/
├── README.md
├── RunnerUITests.swift
├── Launch/
│   └── ApplicationLaunchTests.swift
├── Windows/
│   ├── WindowRestorationTests.swift
│   └── MultiWindowTests.swift
├── Documents/
│   ├── FileSelectionTests.swift
│   └── DocumentActivationTests.swift
├── Accessibility/
│   └── DesktopAccessibilityTests.swift
├── Security/
│   └── SessionProtectionTests.swift
└── Recovery/
    └── ApplicationRestartTests.swift
```

A separate native UI testing target may be introduced where necessary.

Existing Flutter integration tests shall continue to own cross-platform application workflows.

### 97\. Test authority

| Test category               | Authoritative location       |
| --------------------------- | ---------------------------- |
| Financial arithmetic        | Common Money                 |
| Ledger correctness          | Ledger Core                  |
| Accounting principles       | Accounting                   |
| Financial durability        | Database adapters            |
| Distributed consistency     | Synchronisation              |
| Runtime concurrency         | Runtime                      |
| Flutter widgets             | Flutter tests                |
| AppKit lifecycle            | macOS native tests           |
| Keychain integration        | macOS native tests           |
| Native ABI compatibility    | Coordinated native tests     |
| App Sandbox                 | macOS security tests         |
| Package signing             | macOS release verification   |
| Complete financial workflow | Coordinated end-to-end tests |

### PART XXXVI — VERIFICATION, EVIDENCE AND BENCHMARKS

### 98\. Verification

```text
Verification/
├── README.md
├── VERIFICATION-DESIGN.md
├── Build/
│   ├── ToolchainVerification.md
│   ├── DependencyVerification.md
│   └── BuildReproducibility.md
├── Native/
│   ├── ABIVerification.md
│   ├── ArchitectureVerification.md
│   └── NativeLibraryVerification.md
├── Security/
│   ├── CredentialVerification.md
│   ├── SandboxVerification.md
│   ├── EntitlementVerification.md
│   └── FilesystemProtection.md
├── Distribution/
│   ├── CodeSignatureVerification.md
│   ├── NotarisationVerification.md
│   └── InstallationVerification.md
└── Readiness/
    ├── AcceptanceCriteria.md
    └── ReadinessReport.schema.json
```

### 99\. Evidence

```text
Evidence/
├── README.md
├── Evidence.schema.json
├── Build/
│   └── BuildEvidence.schema.json
├── Tests/
│   └── TestEvidence.schema.json
├── Compatibility/
│   └── CompatibilityEvidence.schema.json
├── Security/
│   └── SecurityEvidence.schema.json
├── Performance/
│   └── PerformanceEvidence.schema.json
└── Releases/
    └── ReleaseEvidence.schema.json
```

### 100\. Benchmarks

```text
Benchmarks/
├── README.md
├── Methodology.md
├── Workloads/
│   ├── ColdStart.md
│   ├── NativeEngineLoading.md
│   ├── TransactionEntry.md
│   ├── StatementAvailability.md
│   ├── DocumentStreaming.md
│   ├── MultiWindow.md
│   └── Synchronisation.md
├── DeviceProfiles/
│   ├── IntelMac.md
│   ├── AppleSiliconMac.md
│   ├── LowMemoryMac.md
│   ├── PortableMac.md
│   └── HighCapacityMac.md
└── Results/
    └── BenchmarkResult.schema.json
```

### 101\. Fixtures

```text
Fixtures/
├── README.md
├── PlatformMessages/
├── EngineResponses/
├── SyntheticDocuments/
├── LifecycleEvents/
├── DesktopEvents/
├── IPCRequests/
├── PermissionScenarios/
├── RecoveryScenarios/
├── EntitlementProfiles/
└── PackageMetadata/
```

Fixtures shall use synthetic financial data and test-only credentials.

### PART XXXVII — TOOLING AND DOCUMENTATION

### 102\. Tooling

```text
Tooling/
├── README.md
├── Build/
│   ├── MacOSBuild.md
│   ├── NativeBuild.md
│   └── UniversalBuild.md
├── Inspection/
│   ├── MachOInspection.md
│   ├── FrameworkInspection.md
│   ├── EntitlementInspection.md
│   └── PackageInspection.md
├── Verification/
│   ├── DependencyVerification.md
│   ├── SignatureVerification.md
│   └── ReleaseVerification.md
└── Integration/
    ├── XTASKIntegration.md
    └── CIIntegration.md
```

Existing Flutter, Xcode, Cargo and repository-wide XTASK tooling shall be reused.

### 103\. Documentation

```text
Docs/
├── README.md
├── Architecture/
│   ├── Overview.md
│   ├── NativeHost.md
│   ├── FlutterBoundary.md
│   ├── RustBoundary.md
│   └── AuthorityBoundaries.md
├── Development/
│   ├── EnvironmentSetup.md
│   ├── NativeDevelopment.md
│   ├── SwiftConcurrency.md
│   └── AddingPlatformCapabilities.md
├── Security/
│   ├── CredentialProtection.md
│   ├── SecureEnclave.md
│   ├── SandboxIntegration.md
│   └── ReleaseSecurity.md
├── Deployment/
│   ├── DesktopInstallation.md
│   ├── OfflineInstallation.md
│   ├── EnterpriseDeployment.md
│   └── SelfHostedConnection.md
├── Operations/
│   ├── Updates.md
│   ├── Recovery.md
│   ├── ResourceManagement.md
│   └── Diagnostics.md
└── Troubleshooting/
    ├── BuildFailure.md
    ├── NativeLibraryFailure.md
    ├── KeychainFailure.md
    ├── SandboxFailure.md
    ├── SigningFailure.md
    └── ApplicationStartupFailure.md
```

### PART XXXVIII — END-TO-END FINANCIAL OPERATION

### 104\. Authoritative financial execution

User enters financial transaction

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

Users shall be able to access applicable financial statements and reports at any supported point in time without arbitrary month-end or year-end closure.

The authoritative accounting and reporting architecture determines the completeness and freshness of those results.

### 105\. Fundamental financial guarantees

| Guarantee      | macOS integration obligation                              |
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

### 106\. Book independence

The native macOS host shall remain reusable across Personal, Household, Community, Sole Trader, Company and future Book types.

Adding another Book type must not require rewriting the macOS application host.

### PART XXXIX — MANDATORY ARCHITECTURAL INVARIANTS

### 107\. Normative requirements

| ID      | Invariant                                                            |
| ------- | -------------------------------------------------------------------- |
| MAC-001 | Preserve existing Flutter application hosting                        |
| MAC-002 | Preserve existing AppDelegate entry point                            |
| MAC-003 | Preserve MainFlutterWindow integration                               |
| MAC-004 | Preserve generated plugin registration                               |
| MAC-005 | Preserve Flutter-managed Swift package integration                   |
| MAC-006 | Preserve bundle identity unless migration is approved                |
| MAC-007 | Do not implement a second ledger                                     |
| MAC-008 | Do not implement a second accounting engine                          |
| MAC-009 | Do not implement independent financial arithmetic                    |
| MAC-010 | Preserve exact monetary representations                              |
| MAC-011 | Native interfaces shall be versioned                                 |
| MAC-012 | Native artifacts shall have verifiable provenance                    |
| MAC-013 | Native ABI compatibility shall be verified                           |
| MAC-014 | Existing connectivity plugin shall be reused where suitable          |
| MAC-015 | Existing file selection plugin shall be reused where suitable        |
| MAC-016 | Existing recording plugin shall be reused where suitable             |
| MAC-017 | Existing SQLite usage shall be reconciled                            |
| MAC-018 | Preferences shall not own financial truth                            |
| MAC-019 | Authorised offline startup shall be supported                        |
| MAC-020 | Financial integrity shall not depend on internet connectivity        |
| MAC-021 | Financial integrity shall not depend on Apple cloud services         |
| MAC-022 | Financial integrity shall not depend on process survival             |
| MAC-023 | Interrupted operations shall be recoverable                          |
| MAC-024 | Process termination shall not cause duplicate posting                |
| MAC-025 | Request acceptance shall not imply financial commitment              |
| MAC-026 | Authoritative authorisation shall not be bypassed                    |
| MAC-027 | macOS identity shall not replace financial identity                  |
| MAC-028 | Touch ID shall provide evidence, not independent financial authority |
| MAC-029 | Credentials shall not be stored in plaintext                         |
| MAC-030 | Keychain shall not become a financial database                       |
| MAC-031 | Secure Enclave capabilities shall be accurately represented          |
| MAC-032 | Hardware security shall support approved fallback                    |
| MAC-033 | Production credentials shall not appear in logs                      |
| MAC-034 | Production signing secrets shall not enter source control            |
| MAC-035 | Production artifacts shall be independently verifiable               |
| MAC-036 | Routine execution shall not require administrator privileges         |
| MAC-037 | App Sandbox shall be preserved                                       |
| MAC-038 | Entitlements shall be minimised                                      |
| MAC-039 | Effective signed entitlements shall be verified                      |
| MAC-040 | Production builds shall exclude unnecessary debug capabilities       |
| MAC-041 | Privacy declarations shall reflect actual behaviour                  |
| MAC-042 | Permission denial shall not disable unrelated functionality          |
| MAC-043 | Sensitive data shall receive appropriate storage protection          |
| MAC-044 | Security-scoped resource access shall be correctly balanced          |
| MAC-045 | Temporary sensitive data shall be controlled                         |
| MAC-046 | Sensitive notification previews shall be protected                   |
| MAC-047 | External links shall be treated as untrusted                         |
| MAC-048 | External documents shall be treated as untrusted                     |
| MAC-049 | Certificate validation shall not be globally disabled                |
| MAC-050 | Self-hosting shall preserve secure trust boundaries                  |
| MAC-051 | Background execution shall respect operating-system constraints      |
| MAC-052 | Background agents shall not be installed silently                    |
| MAC-053 | MainActor blocking shall be minimised                                |
| MAC-054 | Large documents shall support streaming                              |
| MAC-055 | Existing database authority shall be preserved                       |
| MAC-056 | Book isolation shall be preserved                                    |
| MAC-057 | Organisation isolation shall be preserved                            |
| MAC-058 | Multiple-instance safety shall be verified                           |
| MAC-059 | Window restoration shall not disclose sensitive financial data       |
| MAC-060 | Device locale shall not change financial truth                       |
| MAC-061 | Device time shall not override authoritative ordering                |
| MAC-062 | Low battery shall not compromise financial integrity                 |
| MAC-063 | Thermal pressure shall not compromise financial integrity            |
| MAC-064 | Memory pressure shall not cause financial record loss                |
| MAC-065 | Storage exhaustion shall be handled safely                           |
| MAC-066 | Application updates shall preserve financial records                 |
| MAC-067 | Incompatible downgrades shall be rejected safely                     |
| MAC-068 | Diagnostics shall be appropriately redacted                          |
| MAC-069 | Hardware discovery shall minimise data collection                    |
| MAC-070 | Resource profiles shall be configurable                              |
| MAC-071 | Build dependencies shall be verifiable                               |
| MAC-072 | Native code signatures shall be verified                             |
| MAC-073 | Applicable notarisation shall be verified                            |
| MAC-074 | Application removal shall preserve user data by default              |
| MAC-075 | New Books shall not require wholesale native rewrites                |
| MAC-076 | Peripheral integrations shall not own financial truth                |
| MAC-077 | Do not duplicate synchronisation algorithms                          |
| MAC-078 | Do not duplicate OCR interpretation                                  |
| MAC-079 | Do not duplicate reporting engines                                   |
| MAC-080 | Do not duplicate database adapters                                   |
| MAC-081 | Do not duplicate runtime scheduling authority                        |
| MAC-082 | Do not duplicate commercial entitlement authority                    |
| MAC-083 | Optional Apple services shall degrade gracefully                     |
| MAC-084 | Supported operating systems shall require executable evidence        |
| MAC-085 | Universal builds shall verify every required architecture slice      |
| MAC-086 | Distribution channels shall preserve equivalent financial behaviour  |
| MAC-087 | No arbitrary universal financial capacity limits                     |
| MAC-088 | No unnecessary privileged helper services                            |
| MAC-089 | Every authored component shall be documented                         |
| MAC-090 | No placeholder implementation shall be represented as complete       |

### PART XL — IMPLEMENTATION ROADMAP

### 108\. Ordered implementation phases

| Phase | Required work                                    |
| ----- | ------------------------------------------------ |
| 1     | Reconcile repository governance                  |
| 2     | Inspect Flutter dependency declarations          |
| 3     | Inspect existing Flutter platform abstractions   |
| 4     | Inspect Rust local runtime                       |
| 5     | Inspect existing Rust FFI architecture           |
| 6     | Reconcile SQLite plugin consumers                |
| 7     | Reconcile shared preferences consumers           |
| 8     | Establish macOS master design documents          |
| 9     | Establish authority boundaries                   |
| 10    | Verify application identity                      |
| 11    | Verify existing Xcode project                    |
| 12    | Verify Swift Package Manager integration         |
| 13    | Verify existing Flutter plugins                  |
| 14    | Reconcile minimum deployment target              |
| 15    | Establish dependency verification                |
| 16    | Establish build hardening                        |
| 17    | Establish native library packaging               |
| 18    | Establish Apple Silicon build verification       |
| 19    | Establish Intel compatibility verification       |
| 20    | Establish universal build verification           |
| 21    | Establish native ABI verification                |
| 22    | Reconcile release networking entitlements        |
| 23    | Reconcile document access entitlements           |
| 24    | Reconcile audio recording permissions            |
| 25    | Establish applicable privacy manifest            |
| 26    | Establish application bootstrap                  |
| 27    | Establish lifecycle coordination                 |
| 28    | Reconcile last-window termination behaviour      |
| 29    | Establish desktop session integration            |
| 30    | Establish native engine integration              |
| 31    | Establish Flutter-native bridge                  |
| 32    | Establish native concurrency boundaries          |
| 33    | Establish protected storage integration          |
| 34    | Establish Keychain integration                   |
| 35    | Establish optional Secure Enclave integration    |
| 36    | Establish local authentication evidence          |
| 37    | Establish security-scoped document access        |
| 38    | Establish secure IPC where justified             |
| 39    | Establish permission governance                  |
| 40    | Establish secure transport integration           |
| 41    | Establish offline startup                        |
| 42    | Establish interrupted-operation recovery         |
| 43    | Establish process termination recovery           |
| 44    | Establish background execution integration       |
| 45    | Establish synchronisation scheduling             |
| 46    | Reconcile connectivity integration               |
| 47    | Establish self-hosted connectivity               |
| 48    | Establish window management                      |
| 49    | Assess multiple-window support                   |
| 50    | Establish desktop menu integration               |
| 51    | Establish Dock integration                       |
| 52    | Establish Finder document activation             |
| 53    | Establish multi-monitor integration              |
| 54    | Establish accessibility integration              |
| 55    | Establish localisation integration               |
| 56    | Establish input method integration               |
| 57    | Reconcile native file selection                  |
| 58    | Reconcile audio recording                        |
| 59    | Establish applicable camera integration          |
| 60    | Establish document scanning                      |
| 61    | Establish document streaming                     |
| 62    | Establish printing integration                   |
| 63    | Establish applicable peripheral integration      |
| 64    | Establish native notifications                   |
| 65    | Establish secure external link handling          |
| 66    | Establish power management                       |
| 67    | Establish thermal and resource pressure handling |
| 68    | Establish enterprise configuration               |
| 69    | Establish native diagnostics                     |
| 70    | Establish update compatibility                   |
| 71    | Establish production signing                     |
| 72    | Establish hardened runtime verification          |
| 73    | Establish notarisation workflow                  |
| 74    | Establish DMG packaging                          |
| 75    | Establish PKG packaging                          |
| 76    | Establish applicable App Store distribution      |
| 77    | Establish offline installation verification      |
| 78    | Expand existing native unit tests                |
| 79    | Establish native integration tests               |
| 80    | Establish native UI tests where justified        |
| 81    | Establish security tests                         |
| 82    | Establish resilience tests                       |
| 83    | Establish end-to-end financial tests             |
| 84    | Establish operating-system compatibility testing |
| 85    | Establish performance benchmarks                 |
| 86    | Establish release provenance                     |
| 87    | Complete per-file documentation                  |
| 88    | Assess repository-wide D4 readiness              |

### PART XLI — D4 READINESS ASSESSMENT

### 109\. Proposed macOS readiness gates

macOS verification checklist

### 0 / 46

### 0%

Repository governance reconciled

Flutter dependencies inventoried

Existing SQLite consumers reconciled

Existing plugins reconciled

Application identity verified

Xcode project verified

Swift Package Manager integration verified

Native engine integration verified

Native ABI compatibility verified

Apple Silicon build verified

Intel compatibility verified or explicitly excluded

Universal build verified where supported

Application lifecycle verified

Multiple-instance safety verified

Desktop session isolation verified

Keychain protection verified

Hardware security capability verified

Authentication evidence verified

App Sandbox verified

Effective release entitlements verified

Privacy manifest verified

Filesystem protection verified

Security-scoped access verified

Native library integrity verified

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

Applicable notarisation verified

Operating-system compatibility verified

End-to-end financial execution verified

Security verification complete

Performance benchmarks complete

Independent evidence available

Per-file documentation complete

Repository-wide D4 criteria satisfied

Reset assessment

This is an interactive proposed verification checklist, not a measured readiness score or certification.

### PART XLII — ACCEPTANCE SCENARIOS

### 110\. Mandatory verification scenarios

| Scenario                               | Expected outcome                          |
| -------------------------------------- | ----------------------------------------- |
| Launch without internet                | Authorised local capabilities available   |
| Launch without Apple Account           | Local capabilities available              |
| Record transaction offline             | Authoritative local processing            |
| Sudden power failure                   | Committed records recoverable             |
| Force-quit during posting              | No duplicate financial posting            |
| Close last window                      | Approved lifecycle behaviour              |
| Reopen application                     | Safe authorised restoration               |
| Multiple application processes         | Safe runtime coordination                 |
| Multiple windows access same Book      | Authoritative concurrency preserved       |
| Mac is locked                          | Applicable security policy enforced       |
| User switches macOS account            | Session isolation preserved               |
| Keychain becomes unavailable           | Restricted operation or approved fallback |
| Touch ID unavailable                   | Approved authentication alternative       |
| Secure Enclave unavailable             | Approved alternative provider             |
| Security token removed                 | Applicable authentication policy enforced |
| Malicious IPC request                  | Safely rejected or authorised             |
| Malicious external link                | Safely validated                          |
| Malicious document                     | Staged and validated                      |
| Security-scoped bookmark becomes stale | Authorised access recovery                |
| Camera permission denied               | Unrelated accounting remains available    |
| Microphone disconnected                | Capture safely interrupted                |
| Printer unavailable                    | Financial records unaffected              |
| Storage exhausted                      | No financial record corruption            |
| External volume disconnected           | Safe interruption handling                |
| Memory pressure occurs                 | Reconstructable resources released        |
| Low Power Mode activated               | Discretionary workloads adapted           |
| Mac enters sleep                       | Safe runtime interruption                 |
| Mac wakes                              | Authorised execution restored             |
| External monitor disconnected          | Safe window restoration                   |
| Locale changes                         | Financial values remain unchanged         |
| Time zone changes                      | Historical financial semantics preserved  |
| Self-hosted server configured          | Secure authorised connection              |
| Connectivity lost                      | Authoritative synchronisation recovery    |
| Large document imported                | Bounded streamed processing               |
| New Book type introduced               | Native host remains reusable              |
| Application upgraded                   | Authoritative records preserved           |
| Application removed                    | User financial data preserved by default  |
| Package tampered with                  | Verification fails                        |
| Native library incompatible            | Explicit compatibility failure            |
| Required architecture slice absent     | Build or release verification fails       |
| Production signing invalid             | Distribution verification fails           |
| Unnecessary debug entitlement present  | Release verification fails                |
| Optional Apple service unavailable     | Unrelated functionality remains available |

### PART XLIII — PER-FILE DOCUMENTATION STANDARD

### 111\. Mandatory documentation fields

Every authored Swift file, Xcode configuration, entitlement profile, package definition and test shall document its applicable responsibilities.

| Documentation field | Requirement                          |
| ------------------- | ------------------------------------ |
| Purpose             | Why the file exists                  |
| Authority           | What the file owns                   |
| Boundaries          | What it must not implement           |
| Dependencies        | Approved dependencies                |
| Inputs              | Accepted information                 |
| Outputs             | Produced results                     |
| Lifecycle           | Initialisation and termination       |
| Concurrency         | Actor, thread and resource ownership |
| Security            | Trust boundaries                     |
| Privacy             | Data handling restrictions           |
| Entitlements        | Required native capabilities         |
| Availability        | Supported macOS versions             |
| Failure             | Expected failure conditions          |
| Recovery            | Restoration behaviour                |
| Compatibility       | Supported environments               |
| Performance         | Resource requirements                |
| Verification        | Associated executable tests          |
| Provenance          | Design and implementation references |

Generated files shall remain generated and may reference shared authoritative documentation.

### PART XLIV — CROSS-PLATFORM ARCHITECTURAL PARITY

### 112\. Android, iOS, Linux and macOS

| Capability            | Android                              | iOS                        | Linux                  | macOS                         |
| --------------------- | ------------------------------------ | -------------------------- | ---------------------- | ----------------------------- |
| Native host           | Kotlin                               | Swift                      | C++                    | Swift                         |
| Application framework | Android                              | UIKit                      | GTK                    | AppKit                        |
| Credential protection | Keystore                             | Keychain                   | Secret Service         | Keychain                      |
| Hardware security     | Hardware-backed keys                 | Secure Enclave             | TPM/tokens             | Secure Enclave                |
| Authentication        | Biometrics                           | Local Authentication       | Approved providers     | Touch ID/local authentication |
| Background work       | WorkManager                          | BackgroundTasks            | Optional user services | Native activity scheduling    |
| File access           | SAF                                  | Document picker            | Desktop portals        | Security-scoped access        |
| Native libraries      | ELF .so                              | Apple frameworks/libraries | ELF .so                | Mach-O frameworks/libraries   |
| Distribution          | APK/AAB                              | IPA                        | Linux packages         | APP/DMG/PKG                   |
| Financial engine      | Same authoritative Rust architecture | Same                       | Same                   | Same                          |
| Financial truth       | Ledger Core                          | Ledger Core                | Ledger Core            | Ledger Core                   |

The Apple-specific integrations shared by iOS and macOS should reuse an existing common Apple platform abstraction where one exists.

A shared abstraction may be introduced after repository-wide reconciliation if it eliminates genuine duplication.

### PART XLV — EXPECTED FINAL SYSTEM CHARACTERISTICS

### 113\. Target macOS capabilities

Secure

App Sandbox, hardened runtime, protected credentials and verified native libraries.

Offline-first

Authorised financial operation without mandatory internet or Apple cloud services.

Hardware-assisted security

Optional Secure Enclave, Touch ID and compatible security tokens.

Power efficient

Adaptive execution for MacBooks and resource-constrained environments.

Resilient

Recovery from power failure, application crashes and interrupted operations.

Desktop-native

AppKit windows, native menus, Dock, Finder and compatible desktop services.

Scalable

Resource-aware execution on supported Apple Silicon and Intel hardware.

Privacy-first

Minimal permissions, protected storage and controlled data disclosure.

Sovereign

Support for offline, self-hosted and independently operated installations.

Independently verifiable

Signed artifacts, applicable notarisation, dependency inventories and provenance.

Interoperable

Approved document, scanner, printer and peripheral integration.

Accessible

VoiceOver, keyboard accessibility and supported system preferences.

Modular

Native capabilities without duplicating authoritative financial components.

Extensible

Additional Books and operating-system capabilities without wholesale native rewrites.

### PART XLVI — PERMANENT ARCHITECTURAL PRINCIPLE

### 114\. Responsibility separation

```text
macOS
    Hosts Vimbai and integrates with macOS.

iOS
    Hosts Vimbai and integrates with iOS.

Android
    Hosts Vimbai and integrates with Android.

Linux
    Hosts Vimbai and integrates with Linux.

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

Vimbai shall have one authoritative financial architecture, regardless of the operating system, device, Book type or distribution channel.

### PART XLVII — REPOSITORY VERIFICATION STATUS

### 115\. Inspection results and limitations

| Item                                 | Status                                   |
| ------------------------------------ | ---------------------------------------- |
| Repository access                    | Successful                               |
| Commit pinned                        | Yes                                      |
| Complete macOS directory inventory   | Verified                                 |
| AppDelegate.swift                    | Read in full                             |
| MainFlutterWindow.swift              | Read in full                             |
| Info.plist                           | Read in full                             |
| DebugProfile.entitlements            | Read in full                             |
| Release.entitlements                 | Read in full                             |
| AppInfo.xcconfig                     | Read in full                             |
| Debug.xcconfig                       | Read in full                             |
| Release.xcconfig                     | Read in full                             |
| Warnings.xcconfig                    | Read in full                             |
| Flutter configuration files          | Read in full                             |
| Generated plugin registrant          | Read in full                             |
| RunnerTests.swift                    | Read in full                             |
| Xcode project.pbxproj                | Read across all sections                 |
| Workspace contents                   | Read in full                             |
| .gitignore                           | Read in full                             |
| Existing icons                       | Inventoried, not visually inspected      |
| MainMenu.xib                         | Inventoried, detailed inspection pending |
| Shared Xcode scheme                  | Inventoried, detailed inspection pending |
| Complete Flutter dependency audit    | Pending                                  |
| Complete SQLite consumer audit       | Pending                                  |
| Complete Rust FFI audit              | Pending                                  |
| Complete local runtime audit         | Pending                                  |
| Complete repository governance audit | Pending                                  |
| macOS compilation                    | Not executed                             |
| Native security tests                | Not executed                             |
| End-to-end financial tests           | Not executed                             |
| Proposed expanded architecture       | Designed                                 |
| Proposed source files                | Not implemented                          |
| Repository modifications             | None                                     |
| D4 certification                     | Pending                                  |

The proposed directories, Apple framework integrations, distribution mechanisms and implementation phases are architectural decisions, not claims that these capabilities already exist.

### 116\. Immediate priorities

Based on the actual repository inspection, the highest-priority work is:

* Reconcile the existing `sqflite_darwin` integration with authoritative Rust persistence.

* Establish or verify the existing Rust local runtime interoperability boundary.

* Correct applicable release networking, file access and recording entitlement deficiencies.

* Establish Keychain-backed credential protection.

* Verify offline financial execution and recovery after process termination or power failure.

* Establish production signing, hardened runtime and applicable notarisation.

* Replace the existing empty native test example with executable verification.

* Establish verified Apple Silicon and Intel compatibility.

* Complete the repository-wide non-duplication audit before creating new native modules.

The existing macOS application provides a basic Flutter desktop foundation. The expanded architecture shall transform it into a secure, resilient and independently verifiable financial application host without creating another financial engine or compromising Vimbai's authoritative architecture.
