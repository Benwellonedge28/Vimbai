**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI iOS — COMPREHENSIVE SYSTEM DESIGN

### Native iOS and iPadOS application host, platform integration, security, offline execution, resilience, interoperability and distribution

| Attribute                    | Specification                                           |
| ---------------------------- | ------------------------------------------------------- |
| Repository                   | Benwellonedge28/Vimbai                                  |
| Target directory             | Vimbai/apps/flutter/ios/                                |
| Master design document       | IOS-DESIGN.md                                           |
| Normative specification      | IOS-CONTRACT.md                                         |
| Architectural classification | Native Apple platform host for Flutter                  |
| Target readiness             | D4                                                      |
| Development strategy         | Expand the existing implementation                      |
| Native platform language     | Swift                                                   |
| Financial engine             | Existing safe-Rust components                           |
| Operating systems            | iOS and iPadOS                                          |
| Operating model              | Offline-first, privacy-first, self-hosted and connected |
| Distribution                 | App Store and other authorised distribution mechanisms  |
| Inspected commit             | e682d7212c3d5471f45b2f9071c227af977be3ca                |

### PART I — EXISTING REPOSITORY INSPECTION

### 1\. Verified repository baseline

I accessed the actual Vimbai repository through the Repository Manager and retrieved the complete recursive inventory of [`apps/flutter/ios/`](https://github.com/Benwellonedge28/Vimbai/tree/e682d7212c3d5471f45b2f9071c227af977be3ca/apps/flutter/ios).

The existing structure includes an Xcode project, Xcode workspace, Flutter build configurations, native Swift application and scene delegates, application assets, storyboards and an existing test target.

### 1.1 Existing directory structure

```text
Vimbai/apps/flutter/ios/
├── .gitignore
├── Flutter/
│   ├── AppFrameworkInfo.plist
│   ├── Debug.xcconfig
│   └── Release.xcconfig
├── Runner.xcodeproj/
│   ├── project.pbxproj
│   ├── project.xcworkspace/
│   │   ├── contents.xcworkspacedata
│   │   └── xcshareddata/
│   │       ├── IDEWorkspaceChecks.plist
│   │       └── WorkspaceSettings.xcsettings
│   └── xcshareddata/
│       └── xcschemes/
│           └── Runner.xcscheme
├── Runner.xcworkspace/
│   ├── contents.xcworkspacedata
│   └── xcshareddata/
│       ├── IDEWorkspaceChecks.plist
│       └── WorkspaceSettings.xcsettings
├── Runner/
│   ├── AppDelegate.swift
│   ├── SceneDelegate.swift
│   ├── Info.plist
│   ├── Runner-Bridging-Header.h
│   ├── Assets.xcassets/
│   │   ├── AppIcon.appiconset/
│   │   │   ├── Contents.json
│   │   │   ├── Icon-App-1024x1024@1x.png
│   │   │   ├── Icon-App-20x20@1x.png
│   │   │   ├── Icon-App-20x20@2x.png
│   │   │   ├── Icon-App-20x20@3x.png
│   │   │   ├── Icon-App-29x29@1x.png
│   │   │   ├── Icon-App-29x29@2x.png
│   │   │   ├── Icon-App-29x29@3x.png
│   │   │   ├── Icon-App-40x40@1x.png
│   │   │   ├── Icon-App-40x40@2x.png
│   │   │   ├── Icon-App-40x40@3x.png
│   │   │   ├── Icon-App-60x60@2x.png
│   │   │   ├── Icon-App-60x60@3x.png
│   │   │   ├── Icon-App-76x76@1x.png
│   │   │   ├── Icon-App-76x76@2x.png
│   │   │   └── Icon-App-83.5x83.5@2x.png
│   │   └── LaunchImage.imageset/
│   │       ├── Contents.json
│   │       ├── LaunchImage.png
│   │       ├── LaunchImage@2x.png
│   │       ├── LaunchImage@3x.png
│   │       └── README.md
│   └── Base.lproj/
│       ├── LaunchScreen.storyboard
│       └── Main.storyboard
└── RunnerTests/
    └── RunnerTests.swift
```

### 1.2 Architectural classification

The existing `apps/flutter/ios/` directory is not a Rust crate. It is Vimbai's native iOS application host.

It shall provide integration with Apple's operating systems while delegating financial processing to the existing authoritative Vimbai components.

The expanded implementation must not become a separate iOS accounting engine, independent ledger, independent financial database or competing application interface.

The Android and iOS hosts should expose equivalent platform capabilities where possible, while respecting the different operating-system architectures.

### 2\. Existing native implementation

### 2.1 AppDelegate.swift

The current implementation is:

```swift
import Flutter
import UIKit

@main
@objc class AppDelegate: FlutterAppDelegate, FlutterImplicitEngineDelegate {
  override func application(
    _ application: UIApplication,
    didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?
  ) -> Bool {
    return super.application(application, didFinishLaunchingWithOptions: launchOptions)
  }

  func didInitializeImplicitFlutterEngine(_ engineBridge: FlutterImplicitEngineBridge) {
    GeneratedPluginRegistrant.register(with: engineBridge.pluginRegistry)
  }
}
```

This establishes that Vimbai already uses Flutter's implicit engine delegate integration and generated plugin registration.

The expanded implementation must preserve this mechanism rather than reverting to an older Flutter application lifecycle architecture.

### 2.2 SceneDelegate.swift

The existing scene delegate contains:

```swift
import Flutter
import UIKit

class SceneDelegate: FlutterSceneDelegate {

}
```

Vimbai already has the foundation for Apple's scene-based application lifecycle.

The existing delegate shall be expanded through specialised lifecycle coordinators rather than placing all native functionality inside the delegate itself.

### 2.3 Runner-Bridging-Header.h

The existing bridging header contains:

```objc
#import "GeneratedPluginRegistrant.h"
```

There is no custom Rust interoperability declaration in this inspected header.

The final native interoperability mechanism must be reconciled with the existing Rust FFI architecture before adding further declarations.

### 2.4 Existing Xcode configuration

I retrieved the complete 25,791-character `Runner.xcodeproj/project.pbxproj` and inspected its relevant build settings and target references.

| Configuration                         | Verified repository value                 |
| ------------------------------------- | ----------------------------------------- |
| Application bundle identifier         | com.vimbai.vimbaiMobileClient             |
| Test bundle identifier                | com.vimbai.vimbaiMobileClient.RunnerTests |
| iOS deployment target                 | 15.0                                      |
| Swift language setting                | 5.0                                       |
| Device families                       | iPhone and iPad                           |
| Application target                    | Runner                                    |
| Test target                           | RunnerTests                               |
| Test signing style                    | Automatic                                 |
| Project-level device signing identity | iPhone Developer                          |
| Bitcode                               | Disabled in application configurations    |
| Application metadata                  | Runner/Info.plist                         |
| Flutter build integration             | xcode_backend.sh                          |
| Flutter plugin integration            | Generated Swift Package                   |
| Native interoperability header        | Runner-Bridging-Header.h                  |

An important finding is that the existing Xcode project references:

```text
Flutter/ephemeral/Packages/FlutterGeneratedPluginSwiftPackage
```

This establishes an existing Swift Package Manager integration.

The design must therefore preserve Flutter's generated Swift package architecture. CocoaPods should not be introduced as a competing dependency system unless a demonstrated compatibility requirement makes it necessary.

### 2.5 Existing Info.plist configuration

The current application metadata includes:

* Display name: `Vimbai Mobile Client`.

* Internal bundle name: `vimbai_mobile_client`.

* Build version inherited from Flutter.

* Scene-based application lifecycle.

* Flutter scene delegate registration.

* Main and launch storyboards.

* Indirect input event support.

* Portrait and landscape orientation support.

* iPad orientation support.

* Multiple scenes explicitly disabled.

The inspected `Info.plist` does not currently declare camera or microphone usage descriptions, background execution modes or local network usage descriptions.

The final built application metadata must be inspected to determine whether any required declarations are supplied elsewhere during the build process.

### 2.6 Existing testing implementation

The current `RunnerTests.swift` contains:

```swift
import Flutter
import Testing
import UIKit

struct RunnerTests {

  func testExample() {
    // If you add code to the Runner application, consider adding tests here.
    // See https://developer.apple.com/xcode/swift-testing/ for more information about using
    // Swift Testing.
  }

}
```

The repository already contains a native test target and imports Swift Testing.

However, the existing example contains no assertions and is not annotated as a Swift Testing test.

It does not provide meaningful evidence of native application correctness.

### 3\. Repository findings

| ID       | Verified finding                                                                 | Priority |
| -------- | -------------------------------------------------------------------------------- | -------- |
| IOS-F001 | Native application delegate provides minimal Flutter hosting                     | High     |
| IOS-F002 | Existing scene delegate contains no custom lifecycle coordination                | High     |
| IOS-F003 | Multiple scenes are explicitly disabled                                          | Medium   |
| IOS-F004 | No custom Rust engine integration appears in the inspected native source         | Critical |
| IOS-F005 | No native Keychain integration appears in the inspected directory                | High     |
| IOS-F006 | No dedicated Secure Enclave integration exists in the inspected source           | High     |
| IOS-F007 | No dedicated native biometric integration exists                                 | High     |
| IOS-F008 | No camera usage description appears in the inspected Info.plist                  | High     |
| IOS-F009 | No microphone usage description appears in the inspected Info.plist              | High     |
| IOS-F010 | No background execution configuration appears in the inspected Info.plist        | High     |
| IOS-F011 | No local network usage description appears in the inspected Info.plist           | Medium   |
| IOS-F012 | No application privacy manifest appears in the directory inventory               | High     |
| IOS-F013 | No dedicated application entitlements file appears in the inventory              | High     |
| IOS-F014 | No dedicated native engine packaging structure exists                            | Critical |
| IOS-F015 | Existing test example contains no meaningful assertions                          | High     |
| IOS-F016 | No dedicated UI testing target appears in the inventory                          | High     |
| IOS-F017 | No dedicated native process-recovery architecture exists                         | High     |
| IOS-F018 | No dedicated native background execution implementation exists                   | High     |
| IOS-F019 | No dedicated native protected-storage integration exists                         | High     |
| IOS-F020 | No dedicated application extension architecture exists                           | Medium   |
| IOS-F021 | Production signing and provisioning require verification                         | Critical |
| IOS-F022 | Existing Swift Package Manager integration must be preserved                     | High     |
| IOS-F023 | No dedicated iOS distribution documentation exists                               | High     |
| IOS-F024 | No dedicated native performance benchmark structure exists                       | High     |
| IOS-F025 | No dedicated native security verification structure exists                       | High     |
| IOS-F026 | No dedicated iOS build provenance structure exists                               | High     |
| IOS-F027 | Application branding requires production reconciliation                          | Medium   |
| IOS-F028 | Existing Flutter plugins must be reconciled before native functionality is added | Critical |
| IOS-F029 | Existing deployment target requires compatibility assessment                     | High     |
| IOS-F030 | No dedicated iOS architecture documentation exists                               | High     |

These findings apply to the inspected iOS directory. They do not establish that equivalent capabilities are absent from Flutter plugins, Rust components or other repository directories.

### PART II — PURPOSE AND ARCHITECTURAL BOUNDARIES

### 4\. Fundamental purpose

The iOS application host shall provide a secure, efficient, resilient and interoperable execution environment for Vimbai on Apple mobile devices.

It shall support:

* iPhone and iPad.

* Resource-constrained and older supported devices.

* Modern Apple Silicon devices.

* Enterprise-managed devices.

* Completely offline operation where authorised.

* Intermittent connectivity.

* Self-hosted installations.

* Distributed and federated environments.

* Secure financial document capture.

* Native authentication capabilities.

* Protected local storage.

* Background processing within operating-system restrictions.

* Accessible and adaptive application presentation.

* Independently verifiable application releases.

Financial correctness shall remain independent of Swift, UIKit, Flutter and the Apple operating system.

### 5\. Architectural position

### Vimbai Flutter application

User interface, navigation and application workflows

### iOS and iPadOS native host

Application lifecycle

Scene management

Keychain

Secure Enclave

Local Authentication

BackgroundTasks

Data Protection

Platform channels

Device services

Native engine hosting

Apple frameworks

Application distribution

### Existing Rust interoperability boundary

Versioned interfaces, commands, responses and events

Local Runtime

Ledger Core

Accounting and domains

Security and identity

Database adapters

Synchronisation and events

### 6\. Non-duplication authority matrix

| Component          | Authoritative responsibility             | iOS responsibility                        |
| ------------------ | ---------------------------------------- | ----------------------------------------- |
| Flutter lib/       | User interface and application workflows | Apple platform integration                |
| ledger_core        | Financial recording and integrity        | Invoke authorised operations              |
| Ledger Services    | Ledger operations                        | Transport requests and results            |
| Accounting         | Accounting principles and processing     | Present authoritative results             |
| Common Money       | Exact monetary arithmetic                | Preserve monetary representation          |
| Common Currency    | Currency definitions                     | Regional presentation integration         |
| Common Calendar    | Financial calendar semantics             | Supply device calendar information        |
| Runtime            | Execution coordination                   | Supply operating-system lifecycle signals |
| Local Runtime      | Local application execution              | Host native engine                        |
| Database adapters  | Authoritative persistence                | Provide protected storage locations       |
| Security           | Security policies and decisions          | Apple-specific security capabilities      |
| Identity           | Identity establishment                   | Native authentication evidence            |
| RBAC               | Role-based access decisions              | Consume authorised decisions              |
| ABAC               | Attribute-based access decisions         | Supply permitted platform evidence        |
| Synchronisation    | Replication and reconciliation           | Schedule background execution             |
| Events             | Event generation and delivery            | Native event integration                  |
| Multimodal         | Recognition and interpretation           | Camera, microphone and document capture   |
| Documents          | Document processing                      | Native document access                    |
| Intelligence       | Financial intelligence                   | Supply device capabilities                |
| Notifications      | Notification policies                    | Native notification delivery              |
| Monetization       | Entitlements and commercial rules        | StoreKit integration where applicable     |
| Catalog            | Capability discovery                     | Consume capability metadata               |
| Contracts          | Technical interface definitions          | Implement platform-facing interfaces      |
| Developer platform | SDKs and development tools               | Consume approved interfaces               |
| Infrastructure     | Deployment infrastructure                | Apple application packaging               |
| XTASK              | Repository-wide verification             | iOS conformance integration               |

### PART III — COMPLETE EXPANDED DIRECTORY STRUCTURE

### 7\. Proposed master structure

```text
Vimbai/apps/flutter/ios/
├── .gitignore
├── README.md
├── AGENTS.md
├── IOS-DESIGN.md
├── IOS-CONTRACT.md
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
├── Runner/
├── Runner.xcodeproj/
├── Runner.xcworkspace/
├── RunnerTests/
├── RunnerUITests/
├── Extensions/
├── Configuration/
├── Native/
├── Signing/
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

All existing directories shall be preserved.

The new directories represent proposed architectural responsibilities. Optional capabilities should only become implementation modules after confirming that existing Flutter plugins do not already satisfy them.

### 8\. Expanded Runner structure

```text
Runner/
├── AppDelegate.swift
├── SceneDelegate.swift
├── Info.plist
├── Runner-Bridging-Header.h
├── Runner.entitlements
├── PrivacyInfo.xcprivacy
├── README.md
├── RUNNER-DESIGN.md
├── RUNNER-CONTRACT.md
│
├── Foundation/
├── Bootstrap/
├── Lifecycle/
├── Scenes/
├── Engine/
├── Bridge/
├── Execution/
├── Background/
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
├── Display/
├── Input/
├── Device/
├── Power/
├── Resources/
├── Commerce/
├── Enterprise/
├── ExtensionsIntegration/
├── Recovery/
├── Updates/
├── Diagnostics/
├── Compatibility/
│
├── Assets.xcassets/
├── Base.lproj/
└── Resources/
```

The Swift directory names represent platform modules, not independent financial services.

### PART IV — APPLICATION FOUNDATION AND BOOTSTRAP

### 9\. Foundation

All Swift structures below are relative to `Runner/` unless otherwise specified.

```text
Foundation/
├── PlatformContext.swift
├── PlatformResult.swift
├── PlatformError.swift
├── PlatformCapabilities.swift
├── PlatformConfiguration.swift
├── PlatformClock.swift
├── Identifiers/
│   ├── InstallationReference.swift
│   ├── InvocationReference.swift
│   └── SceneReference.swift
├── Contracts/
│   ├── PlatformContractVersion.swift
│   ├── CapabilityContract.swift
│   └── NativeResultContract.swift
└── Validation/
    ├── InputValidation.swift
    └── PlatformBoundaryValidation.swift
```

### Responsibilities

The foundation shall provide minimal Apple-platform integration primitives.

It shall not introduce alternative definitions for Money, currencies, financial instruments, accounting periods, Book identities or authoritative transaction identifiers.

### 10\. AppDelegate expansion

The existing `AppDelegate.swift` shall remain the application-level entry point.

Its responsibilities shall include:

* Flutter application hosting.

* Existing generated plugin registration.

* Application bootstrap delegation.

* Registration of approved background tasks.

* Application-level operating-system events.

* Native notification integration where required.

* Coordination of protected-data availability.

* Application-level resource management.

It shall not contain financial processing or become a monolithic application service.

### 11\. Bootstrap

```text
Bootstrap/
├── BootstrapCoordinator.swift
├── BootstrapState.swift
├── BootstrapResult.swift
├── BootstrapFailure.swift
├── Configuration/
│   ├── ConfigurationLoader.swift
│   └── ConfigurationValidation.swift
├── Environment/
│   ├── AppleEnvironment.swift
│   ├── RuntimeEnvironment.swift
│   └── StorageEnvironment.swift
├── Engine/
│   ├── EngineBootstrap.swift
│   └── EngineReadiness.swift
└── Recovery/
    ├── InterruptedBootstrap.swift
    └── BootstrapRecovery.swift
```

### 11.1 Startup sequence

iOS application launches

Initialise application coordinator

Discover supported platform capabilities

Check protected-data availability

Load compatible native engine

Restore authoritative runtime state

Register Flutter platform integrations

Restore authorised application session

Application ready

Startup shall not require communication with a central server for capabilities authorised to operate offline.

If protected storage is unavailable, the application shall enter an appropriate restricted state rather than exposing financial information.

### PART V — APPLICATION AND SCENE LIFECYCLE

### 12\. Lifecycle

```text
Lifecycle/
├── ApplicationLifecycle.swift
├── LifecycleCoordinator.swift
├── FlutterEngineLifecycle.swift
├── ProtectedDataLifecycle.swift
├── State/
│   ├── ForegroundState.swift
│   ├── BackgroundState.swift
│   ├── SuspendedState.swift
│   └── TerminationState.swift
├── Transitions/
│   ├── ForegroundTransition.swift
│   ├── BackgroundTransition.swift
│   └── SuspensionTransition.swift
└── Restoration/
    ├── ApplicationRestoration.swift
    ├── SessionRestoration.swift
    └── RuntimeRestoration.swift
```

iOS may suspend or terminate an application without providing sufficient time for graceful shutdown.

Financial integrity must not depend on application termination callbacks.

### 13\. Scene management

```text
Scenes/
├── SceneCoordinator.swift
├── SceneRegistry.swift
├── SceneContext.swift
├── SceneLifecycle.swift
├── Sessions/
│   ├── SceneSessionReference.swift
│   ├── SceneSessionRestoration.swift
│   └── SceneSessionIsolation.swift
├── Windows/
│   ├── WindowCoordinator.swift
│   ├── WindowConfiguration.swift
│   └── WindowPrivacy.swift
├── MultiWindow/
│   ├── MultiWindowCapabilities.swift
│   ├── MultiWindowCoordinator.swift
│   └── SceneEngineAttachment.swift
└── Recovery/
    ├── SceneRestoration.swift
    └── InterruptedSceneRecovery.swift
```

The existing `SceneDelegate.swift` shall delegate responsibilities to these components where necessary.

### 13.1 Multiple-window operation

The current repository explicitly disables multiple scenes.

Multiple-window support is therefore a proposed future capability, not an existing feature.

When implemented, users may work with different authorised Books or reports in separate iPad windows.

Conceptual iPad multi-window presentation with isolated Book contexts

Multiple scenes shall not create multiple uncontrolled writers to the same financial database.

The authoritative runtime must coordinate concurrent operations.

### PART VI — NATIVE RUST ENGINE INTEGRATION

### 14\. Engine hosting

```text
Engine/
├── NativeEngineHost.swift
├── NativeEngineLoader.swift
├── NativeEngineState.swift
├── NativeEngineCapabilities.swift
├── NativeEngineError.swift
├── Lifecycle/
│   ├── EngineInitialisation.swift
│   ├── EngineAttachment.swift
│   ├── EngineDetachment.swift
│   └── EngineShutdown.swift
├── Compatibility/
│   ├── EngineVersion.swift
│   ├── ABICompatibility.swift
│   ├── ContractCompatibility.swift
│   └── FeatureCompatibility.swift
├── Invocation/
│   ├── EngineInvocation.swift
│   ├── EngineResponse.swift
│   └── InvocationReference.swift
└── Recovery/
    ├── EngineFailure.swift
    ├── EngineRecovery.swift
    └── EngineAvailability.swift
```

The native engine host shall connect to the existing Rust local runtime through the repository's approved interoperability mechanism.

The actual Rust crate, exported symbols and library names must be verified before implementation.

### 15\. Native library packaging

```text
Native/
├── README.md
├── NATIVE-INTEGRATION-DESIGN.md
├── NATIVE-INTEGRATION-CONTRACT.md
├── engine-reference.md
├── ABI/
│   ├── supported-targets.toml
│   ├── exported-symbols.md
│   └── compatibility.md
├── Build/
│   ├── cross-compilation.md
│   ├── toolchain-reference.md
│   └── apple-sdk-integration.md
├── Headers/
│   └── README.md
├── Frameworks/
│   └── README.md
├── Packaging/
│   ├── xcframework-packaging.md
│   ├── static-linking.md
│   ├── native-artifact.schema.json
│   ├── symbol-management.md
│   └── artifact-integrity.md
└── Verification/
    ├── abi-conformance.md
    ├── symbol-verification.md
    ├── simulator-compatibility.md
    └── device-compatibility.md
```

### 15.1 Proposed Rust targets

| Rust target           | Purpose                               |
| --------------------- | ------------------------------------- |
| aarch64-apple-ios     | Physical ARM64 iPhone and iPad        |
| aarch64-apple-ios-sim | Apple Silicon simulator               |
| x86_64-apple-ios      | Intel-based simulator where supported |

An XCFramework may be used to package appropriate device and simulator variants of the existing Rust library.

The choice between static linking and an embedded framework must follow the actual FFI implementation and Apple platform requirements.

Native binaries shall be built from verified source rather than manually copied into the repository.

### 15.2 Interoperability safety

The native boundary shall establish:

* Explicit ownership of allocated memory.

* Compatible data layouts.

* Versioned exported interfaces.

* Defined thread-safety requirements.

* Error propagation.

* Cancellation semantics.

* Panic containment.

* Resource release.

* Callback lifetime management.

* Deterministic monetary serialization.

Swift and Rust exceptions or panics must not unwind across incompatible language boundaries.

The iOS host must not introduce another Rust financial engine.

### PART VII — FLUTTER PLATFORM BRIDGE

### 16\. Bridge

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
│   ├── EventSubscription.swift
│   └── EventCancellation.swift
└── Compatibility/
    ├── BridgeVersion.swift
    └── BridgeNegotiation.swift
```

The existing generated plugin registration shall be preserved.

Platform channels shall primarily expose Apple-specific capabilities.

If Flutter already communicates directly with Rust through Dart FFI, financial commands should continue using that authoritative interface instead of unnecessarily passing through Swift.

### PART VIII — CONCURRENCY AND EXECUTION

### 17\. Execution

```text
Execution/
├── PlatformExecutionCoordinator.swift
├── ExecutionContext.swift
├── ExecutionResult.swift
├── Dispatch/
│   ├── MainActorDispatcher.swift
│   ├── NativeInvocationDispatcher.swift
│   └── IODispatcher.swift
├── Concurrency/
│   ├── ActorIsolation.swift
│   ├── TaskOwnership.swift
│   └── ConcurrentInvocationBridge.swift
├── Cancellation/
│   ├── CancellationBridge.swift
│   └── CancellationResult.swift
└── Isolation/
    ├── SceneIsolation.swift
    └── InvocationIsolation.swift
```

### 17.1 Concurrency principles

Swift structured concurrency and actor isolation should be used where compatible with the existing toolchain.

| Execution category            | Responsibility                         |
| ----------------------------- | -------------------------------------- |
| UIKit interaction             | Main actor                             |
| Flutter channel communication | Required Flutter platform thread       |
| Native financial processing   | Authoritative runtime                  |
| File streaming                | Appropriate background execution       |
| Network operations            | Asynchronous integration               |
| Scene state                   | Isolated scene coordinator             |
| Financial concurrency         | Rust runtime and persistence authority |

The existing Swift 5 language setting shall be preserved until a controlled Swift concurrency migration is verified.

Swift 6 language mode should be assessed rather than enabled blindly.

### PART IX — BACKGROUND EXECUTION

### 18\. BackgroundTasks integration

```text
Background/
├── BackgroundCoordinator.swift
├── BackgroundTaskRegistry.swift
├── BackgroundExecutionPolicy.swift
├── Scheduling/
│   ├── BackgroundTaskScheduler.swift
│   ├── RefreshTaskRegistration.swift
│   ├── ProcessingTaskRegistration.swift
│   └── BackgroundTaskCancellation.swift
├── Tasks/
│   ├── SynchronisationTask.swift
│   ├── DeferredOperationTask.swift
│   ├── MaintenanceTask.swift
│   └── RecoveryTask.swift
├── Transfers/
│   ├── BackgroundTransferBridge.swift
│   ├── TransferSessionReference.swift
│   └── TransferCompletion.swift
├── Expiration/
│   ├── BackgroundExpirationHandler.swift
│   └── InterruptedBackgroundTask.swift
└── Recovery/
    ├── BackgroundTaskRestoration.swift
    └── BackgroundWorkResumption.swift
```

### 18.1 Apple execution restrictions

iOS does not guarantee unrestricted continuous background execution.

The host shall integrate with supported mechanisms such as:

| Apple capability                       | Proposed use                                    |
| -------------------------------------- | ----------------------------------------------- |
| BGAppRefreshTask                       | Eligible short refresh operations               |
| BGProcessingTask                       | Eligible deferred processing                    |
| Background URLSession                  | Supported upload and download operations        |
| Application background task assertions | Limited completion time for eligible operations |
| APNs background notifications          | Optional server-originated refresh signals      |

None of these mechanisms guarantees immediate or continuous execution.

The authoritative runtime must support interruption and resumption.

The application shall not misuse audio playback, location services or unrelated background modes to remain permanently active.

### PART X — SECURITY AND ZERO TRUST

### 19\. Security architecture

```text
Security/
├── AppleSecurityCoordinator.swift
├── SecurityCapabilities.swift
├── SecurityStatus.swift
├── Keychain/
│   ├── KeychainProvider.swift
│   ├── KeychainItemReference.swift
│   ├── KeychainAccessPolicy.swift
│   ├── KeychainAccessibility.swift
│   ├── KeychainAccessGroups.swift
│   ├── KeychainInvalidation.swift
│   └── KeychainDeletion.swift
├── SecureEnclave/
│   ├── SecureEnclaveCapabilities.swift
│   ├── SecureEnclaveKeyProvider.swift
│   ├── DeviceBoundKeyReference.swift
│   └── SecureEnclaveKeyInvalidation.swift
├── Credentials/
│   ├── ProtectedCredentialStore.swift
│   ├── CredentialReference.swift
│   ├── CredentialAccess.swift
│   └── CredentialInvalidation.swift
├── Authentication/
│   ├── LocalAuthenticationBridge.swift
│   ├── BiometricAuthentication.swift
│   ├── DevicePasscodeAuthentication.swift
│   ├── AuthenticationAvailability.swift
│   └── AuthenticationResult.swift
├── Integrity/
│   ├── ApplicationIntegrity.swift
│   ├── SigningIdentity.swift
│   ├── DeviceIntegritySignals.swift
│   ├── AppAttestBridge.swift
│   └── IntegrityEvidenceBridge.swift
├── Transport/
│   ├── TransportSecurityPolicy.swift
│   ├── CertificateTrust.swift
│   └── ConnectionSecurityStatus.swift
├── Presentation/
│   ├── SensitiveWindowPolicy.swift
│   ├── AppSwitcherProtection.swift
│   ├── ScreenCaptureObservation.swift
│   └── SensitiveClipboardPolicy.swift
└── Verification/
    ├── SecuritySelfCheck.swift
    └── SecurityDiagnostics.swift
```

### 20\. Keychain

Apple Keychain shall provide protected storage for approved credentials and device-bound key references.

### 20.1 Key accessibility policy

| Accessibility requirement     | Proposed application                        |
| ----------------------------- | ------------------------------------------- |
| Available only when unlocked  | Highly sensitive credentials                |
| Available after first unlock  | Explicitly authorised background operations |
| Device-only protection        | Credentials that must not migrate           |
| Passcode-dependent protection | High-assurance device-bound material        |
| Shared access groups          | Only approved application extensions        |

The exact accessibility class shall be selected according to the authoritative security policy.

Keychain shall not become a separate Book-key authority.

Existing Flutter cryptographic and storage implementations must be reconciled before migration.

### 21\. Secure Enclave

The Secure Enclave shall be used where supported and appropriate for approved hardware-protected asymmetric keys and cryptographic operations.

It shall not be treated as a general-purpose storage location for arbitrary financial databases or arbitrary imported encryption keys.

| Condition                   | Required behaviour                           |
| --------------------------- | -------------------------------------------- |
| Secure Enclave available    | Use approved supported key operations        |
| Secure Enclave unavailable  | Policy-approved fallback or safe refusal     |
| Device passcode changed     | Reconcile affected access controls           |
| Biometric enrolment changed | Apply configured key invalidation policy     |
| Device lost                 | Invoke authoritative identity recovery       |
| Key invalidated             | Controlled recovery without silent data loss |

### 22\. Face ID and Touch ID

Local Authentication shall provide evidence that the device user successfully completed an approved authentication challenge.

Successful biometric authentication shall not independently grant unrestricted access to all Books or organisations.

Biometrics may unlock an existing authorised session or protected key according to policy.

### 23\. Device integrity

App Attest and other supported device integrity capabilities may provide additional evidence to connected installations.

They shall not become mandatory dependencies for all offline operation.

A jailbroken device is not automatically proof of a particular attack, and an ordinary device is not automatically trustworthy.

Authoritative security policy shall determine the treatment of integrity evidence.

### PART XI — IDENTITY, PRIVACY AND PERMISSIONS

### 24\. Identity

```text
Identity/
├── DeviceIdentityBridge.swift
├── InstallationIdentityBridge.swift
├── IdentityEvidenceBridge.swift
├── Authentication/
│   ├── NativeAuthenticationRequest.swift
│   ├── NativeAuthenticationResponse.swift
│   └── AuthenticationSessionBridge.swift
├── Sessions/
│   ├── SessionLifecycleBridge.swift
│   ├── SessionInvalidation.swift
│   └── DeviceLockSignal.swift
└── Recovery/
    ├── DeviceReenrolment.swift
    └── IdentityRecoveryBridge.swift
```

Identity integration shall consume the authoritative identity architecture.

The iOS application shall not establish a separate identity system.

### 25\. Privacy

```text
Privacy/
├── PrivacyCoordinator.swift
├── DataDisclosurePolicy.swift
├── Consent/
│   ├── ConsentReference.swift
│   └── PermissionDisclosure.swift
├── Presentation/
│   ├── SensitiveSceneProtection.swift
│   ├── AppSwitcherRedaction.swift
│   └── NotificationRedaction.swift
├── Tracking/
│   └── TrackingPolicy.swift
├── Diagnostics/
│   ├── DiagnosticRedaction.swift
│   └── DiagnosticConsent.swift
└── Deletion/
    ├── LocalDataDeletionBridge.swift
    └── TemporaryDataCleanup.swift
```

Vimbai shall not introduce advertising tracking, persistent device fingerprinting or unnecessary behavioural monitoring.

### 25.1 Screen privacy

Sensitive financial information should be obscured when the application enters the app switcher.

Screen recording and mirroring may be detected through supported operating-system capabilities.

The architecture must not promise universal screenshot prevention because iOS does not provide a general supported mechanism to prevent all screenshots of ordinary application content.

### 26\. Permission management

```text
Permissions/
├── PermissionCoordinator.swift
├── PermissionRegistry.swift
├── PermissionRequest.swift
├── PermissionResult.swift
├── PermissionAvailability.swift
├── Capabilities/
│   ├── CameraPermission.swift
│   ├── MicrophonePermission.swift
│   ├── PhotoLibraryPermission.swift
│   ├── NotificationPermission.swift
│   ├── LocalNetworkPermission.swift
│   └── BiometricCapability.swift
└── Recovery/
    ├── PermissionDenied.swift
    ├── PermissionRevoked.swift
    └── PermissionSettingsBridge.swift
```

| Capability    | Policy                                          |
| ------------- | ----------------------------------------------- |
| Camera        | Request when capture is invoked                 |
| Microphone    | Request when audio capture is invoked           |
| Photos        | Prefer system photo picker                      |
| Documents     | Prefer system document picker                   |
| Face ID       | Request only when configured                    |
| Notifications | Request when applicable                         |
| Local network | Request for applicable self-hosted connectivity |
| Contacts      | Not requested by default                        |
| Location      | Not requested by default                        |
| Bluetooth     | Only for demonstrated functionality             |
| Tracking      | Not required by this architecture               |
| Health data   | Not required                                    |
| Calendars     | Not requested by default                        |

Permission denial shall disable the affected capability without disabling unrelated financial operations.

### PART XII — PROTECTED STORAGE AND DATA PROTECTION

### 27\. Storage

```text
Storage/
├── AppleStorageCoordinator.swift
├── StorageCapabilities.swift
├── StorageStatus.swift
├── Paths/
│   ├── ApplicationSupportPaths.swift
│   ├── DocumentsPaths.swift
│   ├── CachePaths.swift
│   ├── TemporaryPaths.swift
│   └── ExportPaths.swift
├── DataProtection/
│   ├── FileProtectionPolicy.swift
│   ├── ProtectedDataAvailability.swift
│   ├── ProtectedStorageBridge.swift
│   └── StorageUnlockState.swift
├── Documents/
│   ├── SecurityScopedResource.swift
│   ├── DocumentAccessReference.swift
│   ├── CoordinatedFileAccess.swift
│   └── DocumentStreamAccess.swift
├── AppGroups/
│   ├── AppGroupCapabilities.swift
│   ├── SharedContainerAccess.swift
│   └── SharedContainerPolicy.swift
├── Capacity/
│   ├── AvailableStorage.swift
│   ├── StoragePressure.swift
│   └── LowStorageSignal.swift
├── Cleanup/
│   ├── TemporaryFileCleanup.swift
│   └── CacheCleanup.swift
└── Recovery/
    ├── StorageUnavailable.swift
    ├── InterruptedFileOperation.swift
    └── StorageRecoveryBridge.swift
```

### 28\. Apple Data Protection

The iOS host shall use appropriate Apple file-protection classes for sensitive local data.

| Protection class                    | Intended consideration                              |
| ----------------------------------- | --------------------------------------------------- |
| Complete protection                 | Sensitive data requiring unlocked device            |
| Complete unless open                | Approved operations involving already-open files    |
| Complete until first authentication | Authorised background processing after first unlock |
| No additional file protection       | Avoid for sensitive financial information           |

The authoritative storage architecture shall determine the appropriate protection policy.

Protection must include applicable database files, journals, write-ahead logs, temporary files and exports.

### 29\. Storage authority

The iOS host shall not implement another SQLite database containing authoritative financial records.

| Storage category             | Authority                                   |
| ---------------------------- | ------------------------------------------- |
| Committed financial records  | Ledger Core and database adapters           |
| Financial domain records     | Authoritative domain persistence            |
| Flutter presentation cache   | Flutter application                         |
| Protected credentials        | Approved Keychain integration               |
| Device-bound key operations  | Approved security provider                  |
| Temporary captured documents | Native platform storage                     |
| Exported reports             | Authorised document export                  |
| Preferences                  | Existing application preference integration |

### 30\. Backup and restoration

```text
Storage/Backup/
├── BackupExclusionPolicy.swift
├── BackupEligibility.swift
├── BackupMetadataBridge.swift
├── RestoreDetection.swift
└── RestoreCompatibility.swift
```

Automatic device backups must not unintentionally disclose protected financial databases or device-bound credentials.

The application shall distinguish:

* Operating-system backup.

* Vimbai-authorised financial backup.

* User-exported documents.

* Reconstructable application caches.

* Device-bound cryptographic material.

iCloud shall not be a mandatory dependency for Vimbai's local financial operation.

### PART XIII — CONNECTIVITY AND SELF-HOSTING

### 31\. Connectivity

```text
Connectivity/
├── ConnectivityBridge.swift
├── NetworkCapabilitiesBridge.swift
├── NetworkState.swift
├── NetworkChangeObserver.swift
├── Constraints/
│   ├── ExpensiveNetwork.swift
│   ├── ConstrainedNetwork.swift
│   └── NetworkAvailability.swift
├── LocalNetwork/
│   ├── LocalNetworkCapabilities.swift
│   ├── LocalNetworkPermissionBridge.swift
│   └── ServiceDiscoveryBridge.swift
├── Security/
│   ├── SecureConnectionContext.swift
│   └── TrustConfigurationBridge.swift
└── Recovery/
    ├── ConnectivityLoss.swift
    └── ConnectivityRestoration.swift
```

Apple's Network framework and `NWPathMonitor` may be used where existing Flutter connectivity integrations do not already satisfy the requirements.

### 32\. App Transport Security

App Transport Security shall remain enabled.

Self-hosting must not require globally disabling transport security.

Supported trust arrangements may include:

| Environment                   | Trust requirement                     |
| ----------------------------- | ------------------------------------- |
| Public HTTPS                  | Approved public certificate trust     |
| Enterprise network            | Authorised enterprise trust           |
| Private certificate authority | Explicitly configured scoped trust    |
| VPN-connected installation    | Approved secure network configuration |
| Offline operation             | No network dependency                 |

Any narrowly scoped exception must be justified, documented and verified.

The existing `Info.plist` does not declare a global ATS exception. This should be preserved.

### PART XIV — OFFLINE OPERATION AND SYNCHRONISATION

### 33\. Offline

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

Offline operation shall be implemented through the authoritative local runtime.

The iOS host shall not introduce an independent offline financial ledger or transaction reconciliation algorithm.

### 34\. Synchronisation

```text
Synchronisation/
├── SynchronisationBridge.swift
├── SynchronisationScheduler.swift
├── SynchronisationStatus.swift
├── Triggers/
│   ├── ConnectivityTrigger.swift
│   ├── ForegroundTrigger.swift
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

The host shall schedule eligible synchronisation operations and report operating-system constraints.

Conflict resolution, replica consistency, ledger reconciliation and synchronisation authority remain outside the iOS directory.

### PART XV — NOTIFICATIONS

### 35\. Native notifications

```text
Notifications/
├── AppleNotificationBridge.swift
├── NotificationCoordinator.swift
├── NotificationCapabilities.swift
├── Registration/
│   ├── NotificationPermissionBridge.swift
│   ├── NotificationCategoryRegistry.swift
│   └── RemoteNotificationRegistration.swift
├── Delivery/
│   ├── LocalNotificationDelivery.swift
│   ├── RemoteNotificationBridge.swift
│   ├── NotificationUpdate.swift
│   └── NotificationCancellation.swift
├── Actions/
│   ├── NotificationActionHandler.swift
│   └── NotificationActionValidation.swift
├── Privacy/
│   ├── LockScreenVisibility.swift
│   └── NotificationContentRedaction.swift
└── Recovery/
    ├── NotificationRegistrationRecovery.swift
    └── NotificationTokenInvalidation.swift
```

Apple Push Notification service integration shall be optional for connected functionality.

Offline financial operations shall not depend on APNs availability.

Sensitive balances, transaction descriptions and personal information shall not appear in notification payloads or locked-screen notifications by default.

Notification actions must not bypass authoritative financial authorisation.

### PART XVI — MULTIMODAL CAPTURE AND STREAMING

### 36\. Native capture

```text
Capture/
├── CaptureCoordinator.swift
├── CaptureCapabilities.swift
├── CaptureResult.swift
├── Camera/
│   ├── CameraCaptureBridge.swift
│   ├── CameraAvailability.swift
│   ├── CameraSession.swift
│   └── CameraInterruption.swift
├── Images/
│   ├── PhotoPickerBridge.swift
│   ├── ImageMetadata.swift
│   └── ImageStreamAccess.swift
├── Audio/
│   ├── AudioCaptureBridge.swift
│   ├── AudioSessionCoordinator.swift
│   ├── AudioAvailability.swift
│   └── AudioInterruption.swift
├── Video/
│   ├── VideoCaptureBridge.swift
│   └── VideoStreamAccess.swift
├── Documents/
│   ├── DocumentScannerBridge.swift
│   └── ScannedDocumentAccess.swift
└── Temporary/
    ├── CaptureTemporaryStorage.swift
    └── CaptureCleanup.swift
```

Existing Flutter camera, image selection and recording plugins must be reused where suitable.

Additional Apple framework integration may be justified for capabilities such as document scanning, streaming and advanced capture.

### 37\. Multimodal authority

Camera

Audio

Document scan

### Apple capture and streaming integration

AVFoundation, PhotosUI and supported document frameworks

### Authoritative multimodal components

OCR, extraction, recognition and interpretation

### Flutter review and confirmation

### Authorised financial processing

Apple Vision capabilities may be exposed as optional recognition providers if the multimodal architecture explicitly supports them.

The iOS host shall not own OCR interpretation, accounting classification or financial recognition rules.

### PART XVII — DOCUMENTS, SHARING AND PRINTING

### 38\. Documents

```text
Documents/
├── DocumentCoordinator.swift
├── DocumentSelection.swift
├── DocumentCreation.swift
├── DocumentMetadata.swift
├── Types/
│   ├── UniformTypeBridge.swift
│   └── DocumentTypeCapabilities.swift
├── Access/
│   ├── DocumentPickerBridge.swift
│   ├── SecurityScopedAccess.swift
│   ├── CoordinatedDocumentAccess.swift
│   └── DocumentPermission.swift
├── Streaming/
│   ├── DocumentInputStream.swift
│   └── DocumentOutputStream.swift
└── Recovery/
    ├── DocumentUnavailable.swift
    └── InterruptedDocumentAccess.swift
```

The native host shall support approved document selection from the Files application and compatible document providers.

Large documents should be streamed rather than loaded entirely into memory.

### 39\. Sharing

```text
Sharing/
├── ShareCoordinator.swift
├── ShareRequest.swift
├── ShareResult.swift
├── Outgoing/
│   ├── ActivityViewControllerBridge.swift
│   ├── TemporaryShareDocument.swift
│   └── SharePermission.swift
├── Incoming/
│   ├── IncomingShareHandler.swift
│   ├── IncomingContentValidation.swift
│   └── IncomingContentReview.swift
└── Cleanup/
    └── SharedContentCleanup.swift
```

Receiving a document through the Apple share sheet must not automatically commit it to the ledger.

The document must pass the applicable review, validation and authorisation processes.

### 40\. Printing

```text
Printing/
├── PrintCoordinator.swift
├── PrintRequest.swift
├── PrintResult.swift
├── AirPrintBridge.swift
└── PrintDocumentAccess.swift
```

Reporting and document components shall generate the authoritative financial report.

The iOS host shall only integrate with Apple's printing facilities.

### PART XVIII — LINKS AND EXTERNAL APPLICATION ENTRY

### 41\. Links

```text
Links/
├── LinkCoordinator.swift
├── LinkValidation.swift
├── UniversalLinks.swift
├── URLSchemeBridge.swift
├── UserActivityBridge.swift
├── Routing/
│   ├── LinkRoutingBridge.swift
│   ├── SceneRoutingBridge.swift
│   └── AuthenticationRouting.swift
└── Security/
    ├── UntrustedLinkHandling.swift
    └── LinkScopeValidation.swift
```

Universal Links should be preferred where appropriate.

Custom URL schemes must not be treated as authenticated communication channels.

Incoming URLs and user activities shall be validated before routing.

Privileged operations must still pass authoritative security checks.

### PART XIX — ACCESSIBILITY, LOCALISATION AND DISPLAY

### 42\. Accessibility

```text
Accessibility/
├── AccessibilityCapabilities.swift
├── AccessibilitySettingsBridge.swift
├── VoiceOverBridge.swift
├── DynamicTypeBridge.swift
├── ReducedMotionBridge.swift
├── ContrastSettingsBridge.swift
├── SwitchControlBridge.swift
└── AccessibilityDiagnostics.swift
```

Vimbai shall support applicable Apple accessibility capabilities.

Flutter remains responsible for accessible application semantics and presentation.

### 43\. Localisation

```text
Localisation/
├── AppleLocaleBridge.swift
├── LocaleChangeObserver.swift
├── TimeZoneBridge.swift
├── CalendarSettingsBridge.swift
├── LayoutDirectionBridge.swift
└── RegionalSettingsBridge.swift
```

Device localisation shall affect presentation, not authoritative financial truth.

A device's region or calendar setting shall not automatically determine the accounting jurisdiction or financial calendar of a Book.

### 44\. Display

```text
Display/
├── DisplayCapabilities.swift
├── WindowMetricsBridge.swift
├── SafeAreaBridge.swift
├── Orientation/
│   ├── OrientationBridge.swift
│   └── ConfigurationChangeBridge.swift
├── Adaptive/
│   ├── IPadLayoutBridge.swift
│   ├── SplitViewBridge.swift
│   ├── StageManagerBridge.swift
│   └── ExternalDisplayBridge.swift
└── Appearance/
    ├── SystemThemeBridge.swift
    ├── StatusBarBridge.swift
    └── TraitCollectionBridge.swift
```

The host shall support different screen sizes, safe areas, orientations and supported iPad multitasking environments.

### 45\. Input

```text
Input/
├── InputCapabilities.swift
├── KeyboardBridge.swift
├── KeyboardShortcutBridge.swift
├── PointerBridge.swift
├── ApplePencilBridge.swift
├── ScribbleBridge.swift
├── TextInputBridge.swift
└── ClipboardBridge.swift
```

Native input integration shall be introduced according to demonstrated application requirements.

Apple Pencil input may support annotations, handwriting capture and document interaction without introducing another handwriting-recognition authority.

### PART XX — DEVICE, POWER AND RESOURCE MANAGEMENT

### 46\. Device capabilities

```text
Device/
├── DeviceCapabilities.swift
├── DeviceProfile.swift
├── HardwareCapabilities.swift
├── OperatingSystemCapabilities.swift
├── Architecture/
│   ├── ArchitectureDetection.swift
│   └── NativeLibraryCompatibility.swift
└── Configuration/
    ├── DeviceConfiguration.swift
    └── ConfigurationChangeObserver.swift
```

Device capability discovery shall collect only information necessary for supported functionality.

### 47\. Power management

```text
Power/
├── PowerCoordinator.swift
├── BatteryState.swift
├── ChargingState.swift
├── LowPowerMode.swift
├── ThermalState.swift
├── PowerConstraintBridge.swift
├── Scheduling/
│   ├── PowerAwareWork.swift
│   └── DeferredWorkPolicy.swift
└── Recovery/
    └── PowerRestorationSignal.swift
```

### 47.1 Adaptive execution

| Device condition       | Required behaviour                              |
| ---------------------- | ----------------------------------------------- |
| Normal operation       | Standard execution                              |
| Low Power Mode         | Reduce discretionary background processing      |
| Low battery            | Prioritise essential user operations            |
| Charging               | Permit eligible deferred processing             |
| Elevated thermal state | Reduce optional intensive workloads             |
| Critical thermal state | Safely suspend affected discretionary workloads |
| Constrained network    | Reduce optional large transfers                 |
| Memory pressure        | Release reconstructable resources               |
| Storage pressure       | Defer unnecessary storage-intensive operations  |

Vimbai shall remain suitable for users with limited charging opportunities and intermittent electricity.

Financial integrity shall never be sacrificed to reduce power consumption.

### 48\. Resource management

```text
Resources/
├── ResourceCoordinator.swift
├── ResourceCapabilities.swift
├── ResourcePressure.swift
├── Memory/
│   ├── MemoryPressureObserver.swift
│   ├── MemoryWarningBridge.swift
│   └── ReconstructableCacheRelease.swift
├── Processing/
│   ├── ProcessingCapacity.swift
│   └── ProcessingConstraintBridge.swift
├── Storage/
│   ├── StoragePressureObserver.swift
│   └── StorageConstraintBridge.swift
└── Adaptation/
    ├── ResourceProfile.swift
    └── RuntimeResourceSignal.swift
```

The iOS host shall not impose arbitrary universal limits on the number of Books, accounts, organisations or transactions.

Resource limits shall reflect actual hardware capabilities, operating-system restrictions and configurable safeguards.

### PART XXI — NATIVE COMMERCIAL INTEGRATION

### 49\. StoreKit integration

```text
Commerce/
├── CommercePlatformBridge.swift
├── CommerceCapabilities.swift
├── StoreKit/
│   ├── StoreKitCoordinator.swift
│   ├── ProductReferenceBridge.swift
│   ├── ProductAvailability.swift
│   ├── PurchaseRequest.swift
│   ├── PurchaseResult.swift
│   ├── TransactionEvidenceBridge.swift
│   ├── TransactionObservation.swift
│   └── RestorePurchases.swift
├── Entitlements/
│   ├── EntitlementEvidenceBridge.swift
│   └── EntitlementRefreshSignal.swift
└── Recovery/
    ├── InterruptedPurchase.swift
    └── PurchaseOutcomeResolution.swift
```

This directory shall contain only Apple-specific commercial platform integration.

It shall not own subscription prices, Book pricing, feature allocation, commercial policies or entitlement authority.

| Responsibility                           | Owner                         |
| ---------------------------------------- | ----------------------------- |
| Book-specific commercial policy          | Monetization                  |
| Subscription tier definitions            | Monetization                  |
| Feature entitlement decisions            | Monetization                  |
| Native StoreKit interaction              | iOS host                      |
| Purchase evidence                        | Apple integration             |
| Authoritative entitlement reconciliation | Approved application services |

Adding a Book type shall not require rewriting the StoreKit integration.

Platform distribution requirements must be verified against the applicable Apple policies before implementation.

### PART XXII — ENTERPRISE AND MANAGED DEVICES

### 50\. Enterprise

```text
Enterprise/
├── EnterpriseCapabilities.swift
├── ManagedConfigurationBridge.swift
├── ManagedApplicationStatus.swift
├── Configuration/
│   ├── EnterpriseEndpointConfiguration.swift
│   ├── EnterpriseTrustConfiguration.swift
│   └── ManagedRestrictions.swift
├── Security/
│   ├── ManagedCredentialBridge.swift
│   ├── EnterprisePolicyEvidence.swift
│   └── ManagedDataBoundary.swift
└── Distribution/
    ├── ManagedInstallationContext.swift
    └── DistributionCapabilityBridge.swift
```

The iOS host shall support appropriate managed application configurations.

Vimbai shall not become an independent mobile device management platform.

Enterprise administrators shall not automatically receive access to unrelated personal Books.

### PART XXIII — APPLE APPLICATION EXTENSIONS

### 51\. Proposed extension structure

```text
Extensions/
├── README.md
├── EXTENSIONS-DESIGN.md
├── EXTENSIONS-CONTRACT.md
├── Shared/
│   ├── ExtensionContext.swift
│   ├── ExtensionCapability.swift
│   ├── ExtensionRequest.swift
│   └── ExtensionSecurityBoundary.swift
├── ShareExtension/
│   ├── Info.plist
│   ├── ShareExtension.entitlements
│   ├── ShareViewController.swift
│   ├── IncomingDocumentBridge.swift
│   └── ExtensionCompletion.swift
├── WidgetExtension/
│   ├── Info.plist
│   ├── WidgetExtension.entitlements
│   ├── VimbaiWidgetBundle.swift
│   ├── WidgetTimelineProvider.swift
│   └── WidgetPrivacy.swift
├── NotificationServiceExtension/
│   ├── Info.plist
│   ├── NotificationService.swift
│   └── NotificationRedaction.swift
└── AppIntents/
    ├── AppIntentRegistry.swift
    ├── OpenVimbaiIntent.swift
    ├── OpenBookIntent.swift
    └── CaptureDocumentIntent.swift
```

These are optional future capabilities. No corresponding extension targets were present in the inspected repository inventory.

### 51.1 Potential native integrations

Home-screen widgets

Privacy-preserving shortcuts and authorised summaries.

Share extension

Receive documents from other applications for review.

Shortcuts and App Intents

Authorised shortcuts to open Books and capture documents.

Notification extension

Controlled processing and redaction of supported notifications.

Application extensions shall not maintain separate authoritative financial databases.

They shall communicate through approved scoped interfaces or stage user-authorised inputs for processing by the main application.

Sensitive financial information shall not be exposed through widgets, Siri suggestions or shared containers by default.

### 52\. Extension integration

```text
Runner/ExtensionsIntegration/
├── ExtensionCoordinator.swift
├── ExtensionRegistry.swift
├── SharedContainerBridge.swift
├── IncomingExtensionRequest.swift
├── ExtensionRequestValidation.swift
├── ExtensionAuthorisationBridge.swift
└── ExtensionCleanup.swift
```

Extensions must respect their own memory, execution-time and sandbox restrictions.

### PART XXIV — RESILIENCE AND RECOVERY

### 53\. Recovery

```text
Recovery/
├── AppleRecoveryCoordinator.swift
├── RecoveryState.swift
├── RecoveryResult.swift
├── Process/
│   ├── ProcessTerminationRecovery.swift
│   ├── InterruptedSessionRecovery.swift
│   └── ApplicationStateRestoration.swift
├── Scenes/
│   ├── SceneRestoration.swift
│   └── InterruptedSceneRecovery.swift
├── Engine/
│   ├── NativeEngineRecovery.swift
│   └── EngineAvailabilityRecovery.swift
├── Storage/
│   ├── StorageRecoveryBridge.swift
│   └── ProtectedDataRestoration.swift
├── Operations/
│   ├── PendingOperationReference.swift
│   ├── OperationOutcomeResolution.swift
│   └── InterruptedOperationRecovery.swift
└── Diagnostics/
    ├── RecoveryEvidence.swift
    └── RecoveryFailure.swift
```

### 54\. Financial operation recovery

The application shall never assume that a transaction failed merely because iOS suspended or terminated the process before a response was received.

Only the authoritative financial engine determines the committed outcome.

### 55\. Updates

```text
Updates/
├── UpdateCoordinator.swift
├── InstalledVersion.swift
├── UpdateAvailability.swift
├── Compatibility/
│   ├── EngineUpdateCompatibility.swift
│   ├── ContractUpdateCompatibility.swift
│   └── DataCompatibilityBridge.swift
├── Installation/
│   ├── UpdatePreparation.swift
│   ├── UpdateCompletion.swift
│   └── InterruptedUpdate.swift
└── Recovery/
    ├── UpdateRecovery.swift
    └── RollbackEligibility.swift
```

Updates shall preserve existing Book identities and authoritative financial records.

Database migrations shall remain the responsibility of existing storage components.

The application must not download and execute arbitrary replacement native engine code outside approved platform distribution mechanisms.

### PART XXV — DIAGNOSTICS AND COMPATIBILITY

### 56\. Diagnostics

```text
Diagnostics/
├── AppleDiagnostics.swift
├── DiagnosticEvent.swift
├── DiagnosticResult.swift
├── Logging/
│   ├── PlatformLogger.swift
│   ├── LogRedaction.swift
│   └── LogPolicy.swift
├── Metrics/
│   ├── MetricKitBridge.swift
│   ├── PerformanceMetrics.swift
│   └── ResourceMetrics.swift
├── Failures/
│   ├── NativeFailureReport.swift
│   ├── ApplicationFailureReport.swift
│   └── EngineFailureBridge.swift
├── Health/
│   ├── PlatformHealth.swift
│   ├── EngineHealthBridge.swift
│   └── StorageHealthBridge.swift
└── Export/
    ├── DiagnosticExport.swift
    └── DiagnosticConsent.swift
```

Apple unified logging and MetricKit may be used for appropriate platform diagnostics.

Production logs shall not contain private keys, authentication tokens, unredacted financial records or captured document contents.

### 57\. Compatibility

```text
Compatibility/
├── AppleCompatibility.swift
├── OSVersionCapabilities.swift
├── FeatureAvailability.swift
├── Platform/
│   ├── BackgroundExecutionCompatibility.swift
│   ├── PermissionCompatibility.swift
│   ├── StorageCompatibility.swift
│   └── NotificationCompatibility.swift
├── Devices/
│   ├── HardwareCompatibility.swift
│   ├── IPadCompatibility.swift
│   └── SimulatorCompatibility.swift
└── Engine/
    ├── NativeABICompatibility.swift
    └── EngineContractCompatibility.swift
```

The existing deployment target is iOS 15.0.

That target shall not be increased without evaluating Flutter, Rust, plugin, security and actual user-device compatibility requirements.

Newer platform capabilities should be conditionally enabled where practical.

### PART XXVI — APPLE APPLICATION CONFIGURATION

### 58\. Info.plist expansion

The existing `Runner/Info.plist` shall remain the primary application metadata source.

Proposed declarations shall be introduced only when their corresponding capabilities are implemented.

| Configuration key                   | Purpose                                        |
| ----------------------------------- | ---------------------------------------------- |
| CFBundleDisplayName                 | Approved application branding                  |
| NSCameraUsageDescription            | Camera capture disclosure                      |
| NSMicrophoneUsageDescription        | Audio capture disclosure                       |
| NSFaceIDUsageDescription            | Face ID disclosure                             |
| NSPhotoLibraryUsageDescription      | Where direct photo-library access is necessary |
| NSPhotoLibraryAddUsageDescription   | Where saving to the photo library is supported |
| NSLocalNetworkUsageDescription      | Applicable local network access                |
| NSBonjourServices                   | Approved local service discovery               |
| BGTaskSchedulerPermittedIdentifiers | Registered background tasks                    |
| UIBackgroundModes                   | Justified background capabilities              |
| CFBundleURLTypes                    | Approved URL schemes                           |
| UIApplicationSceneManifest          | Scene lifecycle configuration                  |

Usage descriptions must accurately explain why Vimbai requires each capability.

Unused permission declarations shall not be added merely because they appear in this design.

### 59\. Entitlements

```text
Runner/
├── Runner.entitlements
└── PrivacyInfo.xcprivacy

Configuration/
└── Entitlements/
    ├── README.md
    ├── development.md
    ├── production.md
    ├── keychain-access-groups.md
    ├── associated-domains.md
    ├── app-groups.md
    └── push-notifications.md
```

Entitlements shall be limited to capabilities actually required and authorised.

Development and production entitlement differences must be explicitly verified.

### 60\. Privacy manifest

`PrivacyInfo.xcprivacy` shall accurately document applicable Apple privacy manifest declarations.

The final packaged application must reconcile:

* Application privacy declarations.

* Third-party SDK privacy manifests.

* Required-reason API usage.

* Data collection practices.

* Tracking declarations.

* App Store privacy disclosures.

A privacy manifest is not a substitute for actual privacy-preserving behaviour.

### PART XXVII — APPLICATION RESOURCES

### 61\. Expanded assets

```text
Runner/Assets.xcassets/
├── Contents.json
├── AppIcon.appiconset/
│   ├── Contents.json
│   └── Existing and approved icon assets
├── LaunchImage.imageset/
│   ├── Contents.json
│   ├── LaunchImage.png
│   ├── LaunchImage@2x.png
│   ├── LaunchImage@3x.png
│   └── README.md
├── LaunchBackground.colorset/
│   └── Contents.json
└── AccentColor.colorset/
    └── Contents.json
```

Existing icons and launch assets shall be preserved until approved branding assets replace them.

### 62\. Storyboards and localisation resources

```text
Runner/
├── Base.lproj/
│   ├── LaunchScreen.storyboard
│   └── Main.storyboard
└── Resources/
    ├── Localisation/
    │   ├── README.md
    │   └── Localizable.xcstrings
    ├── Configuration/
    │   └── README.md
    └── Licences/
        └── README.md
```

Native resources shall contain only platform-specific assets and configuration.

Flutter remains the primary application presentation layer.

### PART XXVIII — FLUTTER AND XCODE BUILD ENGINEERING

### 63\. Flutter build configuration

```text
Flutter/
├── AppFrameworkInfo.plist
├── Debug.xcconfig
├── Release.xcconfig
├── Profile.xcconfig
└── README.md
```

The existing `Debug.xcconfig` and `Release.xcconfig` both include `Generated.xcconfig`.

That generated configuration mechanism shall be preserved.

Generated Flutter files shall not become manually maintained authoritative sources.

### 64\. Xcode configuration

```text
Configuration/
├── README.md
├── Build/
│   ├── Common.xcconfig
│   ├── Debug.xcconfig
│   ├── Profile.xcconfig
│   └── Release.xcconfig
├── Toolchains/
│   ├── xcode.md
│   ├── swift.md
│   ├── flutter.md
│   ├── rust.md
│   └── apple-sdk.md
├── SDK/
│   ├── deployment-target-policy.md
│   └── compatibility-matrix.md
├── Environments/
│   ├── development.md
│   ├── testing.md
│   └── production.md
├── Dependencies/
│   ├── swift-package-policy.md
│   ├── dependency-resolution.md
│   └── dependency-verification.md
└── Entitlements/
```

The final configuration hierarchy shall avoid conflicting build settings between Xcode, Flutter and generated configuration files.

### 65\. Swift Package Manager

The existing generated Swift package integration shall remain the primary mechanism for compatible Flutter plugins.

Dependency resolution shall establish:

* Approved dependency sources.

* Version compatibility.

* Reproducible dependency resolution.

* Integrity verification.

* Licence compatibility.

* Vulnerability assessment.

* Generated-file ownership.

* Dependency update procedures.

CocoaPods shall only be introduced where an unavoidable compatibility requirement is demonstrated.

### 66\. Xcode project and workspace

```text
Runner.xcodeproj/
├── project.pbxproj
├── project.xcworkspace/
│   ├── contents.xcworkspacedata
│   └── xcshareddata/
│       ├── IDEWorkspaceChecks.plist
│       └── WorkspaceSettings.xcsettings
└── xcshareddata/
    └── xcschemes/
        ├── Runner.xcscheme
        └── Additional approved schemes

Runner.xcworkspace/
├── contents.xcworkspacedata
└── xcshareddata/
    ├── IDEWorkspaceChecks.plist
    └── WorkspaceSettings.xcsettings
```

Adding Swift files must include correct Xcode target membership.

The existing Xcode project shall be expanded rather than replaced without justification.

### PART XXIX — SIGNING AND PROVISIONING

### 67\. Signing

```text
Signing/
├── README.md
├── SIGNING-DESIGN.md
├── SIGNING-CONTRACT.md
├── Identity/
│   ├── bundle-identifier.md
│   ├── development-team.md
│   └── signing-continuity.md
├── Certificates/
│   ├── development-certificates.md
│   ├── distribution-certificates.md
│   └── certificate-rotation.md
├── Provisioning/
│   ├── development-provisioning.md
│   ├── distribution-provisioning.md
│   ├── entitlement-reconciliation.md
│   └── profile-verification.md
├── Verification/
│   ├── code-signature-verification.md
│   ├── embedded-framework-verification.md
│   └── extension-signing-verification.md
└── Recovery/
    ├── expired-certificate.md
    ├── compromised-certificate.md
    └── provisioning-failure.md
```

The existing bundle identifier is:

```text
com.vimbai.vimbaiMobileClient
```

It shall not be changed without verifying its relationship to the registered Apple application identity, existing installations, entitlements and Keychain access.

Production certificates, private keys, provisioning credentials and App Store Connect credentials shall not be committed to the repository.

### PART XXX — APPLICATION DISTRIBUTION

### 68\. Distribution

```text
Distribution/
├── README.md
├── DISTRIBUTION-DESIGN.md
├── DISTRIBUTION-CONTRACT.md
├── AppStore/
│   ├── application-registration.md
│   ├── archive-generation.md
│   ├── submission-process.md
│   ├── privacy-disclosures.md
│   ├── review-verification.md
│   └── release-management.md
├── TestFlight/
│   ├── internal-testing.md
│   ├── external-testing.md
│   └── beta-release-verification.md
├── Enterprise/
│   ├── managed-distribution.md
│   ├── custom-app-distribution.md
│   └── eligibility.md
├── Alternative/
│   ├── distribution-eligibility.md
│   ├── regional-restrictions.md
│   └── platform-requirements.md
└── Releases/
    ├── release-manifest.schema.json
    ├── release-checklist.md
    └── release-provenance.md
```

Unlike Android, iOS does not generally permit unrestricted installation of arbitrary application packages.

Alternative distribution shall only be supported where applicable Apple requirements, regional rules and distribution eligibility permit it.

Self-hosting Vimbai's backend must remain independent of the application distribution channel.

### 69\. Release artifacts

| Artifact           | Purpose                                       |
| ------------------ | --------------------------------------------- |
| .xcarchive         | Archived application build                    |
| .ipa               | Exported application package where applicable |
| .xcframework       | Native library distribution                   |
| .dSYM              | Controlled symbolication and diagnostics      |
| SBOM               | Software dependency inventory                 |
| SHA-256 manifest   | Artifact integrity verification               |
| Build provenance   | Source and toolchain traceability             |
| Privacy report     | Application disclosure verification           |
| Entitlement report | Capability and signing verification           |

Independent verification should distinguish locally generated artifacts from any artifacts subsequently processed or re-signed by Apple.

### PART XXXI — ROOT-LEVEL SPECIFICATIONS

### 70\. Compatibility specifications

```text
Compatibility/
├── README.md
├── IOS-COMPATIBILITY.md
├── Platform/
│   ├── supported-ios-versions.md
│   ├── supported-ipados-versions.md
│   ├── permissions.md
│   └── operating-system-restrictions.md
├── Hardware/
│   ├── supported-architectures.md
│   ├── device-profiles.md
│   └── display-profiles.md
├── Toolchains/
│   ├── flutter-xcode-matrix.md
│   └── rust-apple-sdk-matrix.md
└── Consumers/
    ├── native-engine.md
    └── flutter-application.md
```

### 71\. Security specifications

```text
Security/
├── README.md
├── IOS-SECURITY-CONTRACT.md
├── ThreatModel/
│   ├── trust-boundaries.md
│   ├── malicious-applications.md
│   ├── device-compromise.md
│   ├── credential-theft.md
│   ├── malicious-links.md
│   ├── extension-isolation.md
│   └── supply-chain.md
├── Controls/
│   ├── keychain.md
│   ├── secure-enclave.md
│   ├── data-protection.md
│   ├── transport-security.md
│   ├── application-signing.md
│   └── permission-minimisation.md
└── Verification/
    ├── entitlement-verification.md
    ├── signature-verification.md
    └── sensitive-data-verification.md
```

### 72\. Privacy specifications

```text
Privacy/
├── README.md
├── IOS-PRIVACY-CONTRACT.md
├── data-inventory.md
├── privacy-manifest.md
├── required-reason-apis.md
├── permission-disclosures.md
├── local-data-protection.md
├── backup-exclusions.md
├── diagnostic-disclosure.md
├── notification-privacy.md
├── extension-privacy.md
└── distribution-disclosures.md
```

### 73\. Performance specifications

```text
Performance/
├── README.md
├── PERFORMANCE-CONTRACT.md
├── Startup/
│   ├── cold-start.md
│   ├── warm-start.md
│   └── engine-initialisation.md
├── Responsiveness/
│   ├── main-thread.md
│   ├── frame-performance.md
│   └── native-invocation.md
├── Resources/
│   ├── memory.md
│   ├── storage.md
│   ├── battery.md
│   └── thermal.md
└── Workloads/
    ├── offline-accounting.md
    ├── document-import.md
    ├── large-book.md
    └── synchronisation.md
```

Performance requirements shall be derived from reproducible measurements across supported device classes.

### PART XXXII — TESTING ARCHITECTURE

### 74\. Expand existing RunnerTests

```text
RunnerTests/
├── RunnerTests.swift
├── Foundation/
│   └── PlatformResultTests.swift
├── Bootstrap/
│   └── BootstrapCoordinatorTests.swift
├── Lifecycle/
│   └── LifecycleCoordinatorTests.swift
├── Scenes/
│   └── SceneIsolationTests.swift
├── Engine/
│   ├── EngineCompatibilityTests.swift
│   └── EngineInvocationTests.swift
├── Bridge/
│   ├── RequestValidationTests.swift
│   └── ErrorMappingTests.swift
├── Security/
│   ├── KeychainIntegrationTests.swift
│   ├── SecurityPolicyTests.swift
│   └── CredentialProtectionTests.swift
├── Permissions/
│   └── PermissionPolicyTests.swift
├── Storage/
│   ├── StoragePathTests.swift
│   └── FileProtectionTests.swift
├── Background/
│   ├── BackgroundSchedulingTests.swift
│   └── BackgroundExpirationTests.swift
├── Recovery/
│   └── OperationRecoveryTests.swift
├── Commerce/
│   └── PurchaseEvidenceTests.swift
├── Privacy/
│   └── DataRedactionTests.swift
└── Diagnostics/
    └── LogRedactionTests.swift
```

The existing Swift Testing integration shall be preserved and converted into meaningful executable tests.

### 75\. Proposed UI testing target

```text
RunnerUITests/
├── RunnerUITests.swift
├── Startup/
│   └── ApplicationStartupTests.swift
├── Lifecycle/
│   ├── BackgroundRestorationTests.swift
│   └── ProcessRestorationTests.swift
├── Offline/
│   └── OfflineStartupTests.swift
├── Security/
│   ├── AuthenticationIntegrationTests.swift
│   └── SensitivePresentationTests.swift
├── Documents/
│   └── DocumentSelectionTests.swift
├── Recovery/
│   └── InterruptedOperationTests.swift
├── Accessibility/
│   └── AccessibilityIntegrationTests.swift
└── IPad/
    ├── AdaptiveLayoutTests.swift
    └── MultiWindowTests.swift
```

UI automation may use XCTest/XCUITest while native unit testing uses the appropriate Swift Testing facilities.

### 76\. Test authority matrix

| Test category              | Authoritative location          |
| -------------------------- | ------------------------------- |
| Ledger correctness         | Ledger Core                     |
| Financial arithmetic       | Common Money                    |
| Accounting rules           | Accounting domain               |
| Transaction durability     | Database adapters               |
| Runtime concurrency        | Runtime                         |
| Flutter widgets            | Flutter tests                   |
| Native lifecycle           | RunnerTests and RunnerUITests   |
| Keychain integration       | Native device tests             |
| Secure Enclave             | Supported physical-device tests |
| Background execution       | Native integration tests        |
| Native library loading     | Engine integration tests        |
| Mobile financial operation | Coordinated end-to-end tests    |

Physical-device testing is mandatory for capabilities that simulators cannot faithfully reproduce.

### PART XXXIII — VERIFICATION, EVIDENCE AND BENCHMARKS

### 77\. Verification

```text
Verification/
├── README.md
├── VERIFICATION-DESIGN.md
├── Build/
│   ├── toolchain-verification.md
│   ├── dependency-verification.md
│   └── reproducible-builds.md
├── Configuration/
│   ├── info-plist-verification.md
│   ├── entitlement-verification.md
│   └── privacy-manifest-verification.md
├── Native/
│   ├── abi-verification.md
│   ├── native-library-verification.md
│   └── engine-compatibility.md
├── Security/
│   ├── signing-verification.md
│   ├── credential-verification.md
│   └── storage-protection.md
├── Distribution/
│   ├── archive-verification.md
│   ├── ipa-verification.md
│   └── installation-verification.md
└── Readiness/
    ├── acceptance-criteria.md
    └── readiness-report.schema.json
```

### 78\. Evidence

```text
Evidence/
├── README.md
├── evidence.schema.json
├── Build/
│   └── build-evidence.schema.json
├── Tests/
│   └── test-evidence.schema.json
├── Devices/
│   └── device-test-matrix.schema.json
├── Security/
│   └── security-evidence.schema.json
├── Privacy/
│   └── privacy-evidence.schema.json
└── Releases/
    └── release-evidence.schema.json
```

### 79\. Benchmarks

```text
Benchmarks/
├── README.md
├── methodology.md
├── Workloads/
│   ├── cold-start.md
│   ├── native-engine-loading.md
│   ├── transaction-entry.md
│   ├── statement-generation.md
│   ├── document-streaming.md
│   └── background-synchronisation.md
├── DeviceProfiles/
│   ├── older-supported-iphone.md
│   ├── standard-iphone.md
│   ├── standard-ipad.md
│   └── high-capacity-ipad.md
└── Results/
    └── benchmark-result.schema.json
```

### 80\. Fixtures

```text
Fixtures/
├── README.md
├── PropertyLists/
├── Entitlements/
├── PlatformMessages/
├── EngineResponses/
├── SyntheticDocuments/
├── LifecycleEvents/
├── BackgroundEvents/
├── RecoveryScenarios/
└── Compatibility/
```

All fixtures shall use synthetic data and test-only credentials.

### PART XXXIV — TOOLING AND DOCUMENTATION

### 81\. Tooling

```text
Tooling/
├── README.md
├── Build/
│   ├── ios-build.md
│   ├── native-build.md
│   ├── simulator-build.md
│   └── offline-build.md
├── Inspection/
│   ├── application-inspection.md
│   ├── framework-inspection.md
│   ├── entitlement-inspection.md
│   └── archive-inspection.md
├── Verification/
│   ├── dependency-verification.md
│   ├── signature-verification.md
│   └── release-verification.md
└── Integration/
    ├── xtask-integration.md
    └── ci-integration.md
```

Existing Xcode, Flutter, Swift Package Manager, Cargo and XTASK tooling shall be reused.

### 82\. Documentation

```text
Docs/
├── README.md
├── Architecture/
│   ├── overview.md
│   ├── native-host.md
│   ├── flutter-boundary.md
│   ├── rust-boundary.md
│   └── authority-boundaries.md
├── Development/
│   ├── environment-setup.md
│   ├── simulator-development.md
│   ├── physical-device-testing.md
│   └── adding-platform-capabilities.md
├── Security/
│   ├── keychain-integration.md
│   ├── secure-enclave-integration.md
│   ├── credential-protection.md
│   └── release-security.md
├── Deployment/
│   ├── app-store.md
│   ├── testflight.md
│   └── managed-distribution.md
├── Operations/
│   ├── updates.md
│   ├── recovery.md
│   └── diagnostics.md
└── Troubleshooting/
    ├── build-failure.md
    ├── signing-failure.md
    ├── native-library-failure.md
    ├── permission-failure.md
    └── application-startup-failure.md
```

### PART XXXV — END-TO-END FINANCIAL OPERATION

### 83\. Local transaction execution

User enters transaction

Flutter presentation

Validate application request

Application orchestration

Invoke compatible local engine

Native interoperability boundary

Verify identity and authority

Security and identity

Apply financial rules

Accounting and applicable domains

Commit authoritative financial records

Ledger Core and database adapters

Update financial projections

Accounting and reporting

Return committed result

Runtime

Display updated financial position

Flutter presentation

Users shall be able to access applicable statements and financial reports based on committed financial state without waiting for arbitrary month-end or year-end processing.

The iOS host shall accurately communicate the status of financial projections and processing.

### 84\. Financial guarantees

| Guarantee      | iOS integration obligation                                            |
| -------------- | --------------------------------------------------------------------- |
| Atomicity      | Do not split authoritative transactions into unsafe native operations |
| Consistency    | Preserve authoritative validation                                     |
| Isolation      | Maintain separate authorised Book contexts                            |
| Durability     | Do not depend on application memory                                   |
| Immutability   | Do not modify committed records directly                              |
| Determinism    | Preserve canonical request and response representations               |
| Idempotency    | Preserve authoritative operation references                           |
| Traceability   | Propagate approved correlation identifiers                            |
| Recoverability | Reconcile interrupted operation outcomes                              |

The guarantees themselves remain owned by the authoritative financial engine.

### 85\. Book independence

The iOS host shall remain independent of individual Book types.

The proposed initial Book types include Personal, Household, Community, Sole Trader and Company.

Additional Books shall reuse the same native platform integration.

Adding a new Book must not require rewriting the iOS host unless the new Book genuinely introduces a new operating-system capability.

### PART XXXVI — MANDATORY ARCHITECTURAL INVARIANTS

### 86\. Normative requirements

| ID      | Invariant                                                         |
| ------- | ----------------------------------------------------------------- |
| IOS-001 | Preserve existing Flutter application hosting                     |
| IOS-002 | Preserve existing implicit Flutter engine integration             |
| IOS-003 | Preserve generated plugin registration                            |
| IOS-004 | Preserve application identity unless migration is approved        |
| IOS-005 | Do not implement a second ledger                                  |
| IOS-006 | Do not implement a second accounting engine                       |
| IOS-007 | Do not implement independent financial arithmetic                 |
| IOS-008 | Preserve exact monetary representations                           |
| IOS-009 | Native engine interfaces shall be versioned                       |
| IOS-010 | Native libraries shall have verifiable provenance                 |
| IOS-011 | Native ABI compatibility shall be verified                        |
| IOS-012 | Existing Flutter plugins shall be reused where suitable           |
| IOS-013 | Authorised local operation shall support offline startup          |
| IOS-014 | Financial integrity shall not depend on internet availability     |
| IOS-015 | Financial integrity shall not depend on scene survival            |
| IOS-016 | Financial integrity shall not depend on process survival          |
| IOS-017 | Interrupted operations shall be recoverable                       |
| IOS-018 | Process termination shall not cause duplicate posting             |
| IOS-019 | Request acceptance shall not imply financial commitment           |
| IOS-020 | Authoritative authorisation shall not be bypassed                 |
| IOS-021 | Biometric success shall not imply unrestricted access             |
| IOS-022 | Keychain access shall follow approved policies                    |
| IOS-023 | Secure Enclave capabilities shall be accurately represented       |
| IOS-024 | Production credentials shall not appear in logs                   |
| IOS-025 | Production credentials shall not appear in source control         |
| IOS-026 | Production signing shall be independently verified                |
| IOS-027 | Entitlements shall be minimised                                   |
| IOS-028 | Permissions shall be minimised                                    |
| IOS-029 | Permission denial shall not disable unrelated functionality       |
| IOS-030 | Sensitive data shall receive appropriate file protection          |
| IOS-031 | Sensitive data shall not be unintentionally backed up             |
| IOS-032 | App switcher disclosure shall be controlled                       |
| IOS-033 | Sensitive notification content shall be protected                 |
| IOS-034 | External links shall be treated as untrusted input                |
| IOS-035 | ATS shall not be globally disabled                                |
| IOS-036 | Self-hosting shall preserve certificate verification              |
| IOS-037 | Background execution shall respect Apple restrictions             |
| IOS-038 | Background task expiration shall be handled safely                |
| IOS-039 | Main-thread blocking shall be minimised                           |
| IOS-040 | Large documents shall support streaming                           |
| IOS-041 | Temporary sensitive data shall be cleaned up                      |
| IOS-042 | Book isolation shall be preserved                                 |
| IOS-043 | Organisation isolation shall be preserved                         |
| IOS-044 | Scene isolation shall be preserved                                |
| IOS-045 | Device locale shall not change financial truth                    |
| IOS-046 | Device time shall not override authoritative transaction ordering |
| IOS-047 | Low battery shall not compromise financial integrity              |
| IOS-048 | Thermal pressure shall not compromise financial integrity         |
| IOS-049 | Memory pressure shall not cause financial record loss             |
| IOS-050 | Storage exhaustion shall be handled safely                        |
| IOS-051 | Updates shall preserve authoritative financial data               |
| IOS-052 | Incompatible downgrades shall be prevented from corrupting data   |
| IOS-053 | Diagnostic data shall be appropriately redacted                   |
| IOS-054 | Device capability discovery shall minimise data collection        |
| IOS-055 | Resource profiles shall be configurable                           |
| IOS-056 | Build dependencies shall be verifiable                            |
| IOS-057 | Release artifacts shall be independently verifiable               |
| IOS-058 | Distribution shall preserve approved signing identity             |
| IOS-059 | New Books shall not require wholesale native rewrites             |
| IOS-060 | Application extensions shall not own financial truth              |
| IOS-061 | Do not duplicate synchronisation algorithms                       |
| IOS-062 | Do not duplicate OCR interpretation                               |
| IOS-063 | Do not duplicate reporting engines                                |
| IOS-064 | Do not duplicate database adapters                                |
| IOS-065 | Do not duplicate runtime scheduling authority                     |
| IOS-066 | Do not duplicate commercial entitlement authority                 |
| IOS-067 | Privacy declarations shall reflect actual behaviour               |
| IOS-068 | Physical-device capabilities shall receive device testing         |
| IOS-069 | Readiness claims shall have executable evidence                   |
| IOS-070 | No placeholder implementation shall be represented as complete    |

### PART XXXVII — IMPLEMENTATION ROADMAP

### 87\. Ordered implementation phases

| Phase | Required work                                             |
| ----- | --------------------------------------------------------- |
| 1     | Reconcile repository governance                           |
| 2     | Inventory existing Flutter platform integrations          |
| 3     | Inspect Rust local runtime                                |
| 4     | Inspect existing Rust FFI architecture                    |
| 5     | Reconcile Apple application identity                      |
| 6     | Verify Xcode and Flutter compatibility                    |
| 7     | Verify Swift Package Manager integration                  |
| 8     | Establish master iOS design documents                     |
| 9     | Establish responsibility boundaries                       |
| 10    | Verify production signing                                 |
| 11    | Establish dependency verification                         |
| 12    | Establish build configuration hierarchy                   |
| 13    | Verify deployment target compatibility                    |
| 14    | Verify final application metadata                         |
| 15    | Establish privacy manifest                                |
| 16    | Establish entitlement governance                          |
| 17    | Establish permission governance                           |
| 18    | Establish transport security                              |
| 19    | Establish protected storage policy                        |
| 20    | Establish bootstrap coordination                          |
| 21    | Establish application lifecycle coordination              |
| 22    | Establish scene lifecycle coordination                    |
| 23    | Establish native engine packaging                         |
| 24    | Establish XCFramework or approved alternative integration |
| 25    | Establish ABI compatibility verification                  |
| 26    | Establish Flutter-native bridge                           |
| 27    | Establish engine lifecycle integration                    |
| 28    | Establish concurrency boundaries                          |
| 29    | Establish Keychain integration                            |
| 30    | Establish applicable Secure Enclave integration           |
| 31    | Reconcile existing Flutter cryptography                   |
| 32    | Reconcile persistence authority                           |
| 33    | Establish biometric integration                           |
| 34    | Establish identity evidence integration                   |
| 35    | Establish protected-data lifecycle                        |
| 36    | Establish process termination recovery                    |
| 37    | Establish interrupted-operation reconciliation            |
| 38    | Establish offline startup                                 |
| 39    | Establish background task integration                     |
| 40    | Establish synchronisation scheduling                      |
| 41    | Establish connectivity integration                        |
| 42    | Establish self-hosted connectivity                        |
| 43    | Reconcile existing capture plugins                        |
| 44    | Establish document scanning integration                   |
| 45    | Establish streaming document access                       |
| 46    | Establish document import and export                      |
| 47    | Establish notification integration                        |
| 48    | Establish notification privacy                            |
| 49    | Establish sharing and printing                            |
| 50    | Establish Universal Link validation                       |
| 51    | Establish accessibility integration                       |
| 52    | Establish adaptive iPad integration                       |
| 53    | Assess multiple-scene support                             |
| 54    | Establish device capability discovery                     |
| 55    | Establish power and thermal integration                   |
| 56    | Establish memory and storage pressure handling            |
| 57    | Establish applicable StoreKit integration                 |
| 58    | Establish enterprise-managed configuration                |
| 59    | Assess application extension requirements                 |
| 60    | Establish update compatibility                            |
| 61    | Establish native diagnostics                              |
| 62    | Expand existing RunnerTests                               |
| 63    | Establish RunnerUITests                                   |
| 64    | Establish physical-device verification                    |
| 65    | Establish process interruption tests                      |
| 66    | Establish native engine conformance tests                 |
| 67    | Establish offline financial operation tests               |
| 68    | Establish end-to-end financial integration tests          |
| 69    | Establish security and privacy verification               |
| 70    | Establish performance benchmarks                          |
| 71    | Establish signed archive generation                       |
| 72    | Establish TestFlight verification                         |
| 73    | Establish App Store release verification                  |
| 74    | Establish artifact provenance                             |
| 75    | Establish independent release verification                |
| 76    | Complete per-file documentation                           |
| 77    | Assess D4 readiness                                       |

Optional modules shall be implemented only when their prerequisites and actual use cases are established.

No existing working functionality shall be removed without approved migration and verification.

### PART XXXVIII — D4 READINESS ASSESSMENT

### 88\. Proposed component-specific readiness gates

iOS readiness assessment

### 0 / 37

### 0%

Repository governance reconciled

Existing Flutter plugins inventoried

Application identity verified

Xcode and Flutter compatibility verified

Swift Package Manager integration verified

Production signing verified

Provisioning verified

Dependencies verified

Application metadata verified

Entitlements verified

Privacy manifest verified

Permission minimisation verified

Transport security verified

Protected storage verified

Native engine loading verified

ABI compatibility verified

Flutter bridge conformance verified

Keychain integration verified

Applicable Secure Enclave integration verified

Persistence authority reconciled

Offline startup verified

Process termination recovery verified

Financial operation idempotency verified

Background execution verified

Synchronisation integration verified

Document streaming verified

Notification privacy verified

External link security verified

Accessibility verified

Resource-constrained operation verified

Application update safety verified

Physical-device testing complete

End-to-end financial integration verified

Release artifact integrity verified

Independent evidence available

Per-file documentation complete

Repository-wide D4 criteria satisfied

Reset assessment

This checklist is a proposed verification instrument, not a measured repository readiness score.

D4 certification remains subject to the authoritative repository-wide readiness criteria.

### PART XXXIX — ACCEPTANCE SCENARIOS

### 89\. Mandatory verification scenarios

| Scenario                              | Expected outcome                               |
| ------------------------------------- | ---------------------------------------------- |
| Launch without internet               | Authorised local capabilities remain available |
| Record transaction offline            | Authoritative local engine processes it        |
| iOS terminates process during posting | Outcome recovered without duplicate posting    |
| Application enters background         | Authoritative operations remain safe           |
| Background task expires               | Work safely interrupted or reconciled          |
| Device locks during processing        | Protected-data policy enforced                 |
| Device unlocks                        | Eligible operations resume safely              |
| Camera permission denied              | Unrelated accounting remains available         |
| Microphone permission revoked         | Audio capture disabled safely                  |
| Keychain item unavailable             | Explicit protected-state handling              |
| Secure Enclave key invalidated        | Controlled recovery                            |
| Face ID enrolment changes             | Applicable authentication policy enforced      |
| Low Power Mode enabled                | Optional workloads reduced                     |
| Thermal pressure increases            | Discretionary processing reduced               |
| Storage exhausted                     | No ledger corruption                           |
| Memory pressure occurs                | Reconstructable resources released             |
| Connectivity lost                     | Authoritative synchronisation recovery         |
| Device locale changes                 | Financial values remain unchanged              |
| Device time zone changes              | Historical financial semantics preserved       |
| Malicious URL received                | Safely rejected or routed                      |
| Unauthorised Book access attempted    | Authoritative access decision enforced         |
| App switcher opened                   | Sensitive presentation protected               |
| Application updated                   | Compatible financial records preserved         |
| Incompatible engine loaded            | Explicit compatibility failure                 |
| Large document imported               | Streamed processing                            |
| Self-hosted server configured         | Approved secure connection                     |
| Sensitive notification received       | Disclosure appropriately restricted            |
| Share extension receives document     | Document staged for authorised review          |
| Multiple scenes access same Book      | Runtime concurrency authority preserved        |
| New Book type added                   | Native host remains reusable                   |
| Signed release archive produced       | Signature and provenance verifiable            |

### PART XL — PER-FILE DOCUMENTATION STANDARD

### 90\. Mandatory documentation

Every authored Swift file, Xcode configuration, entitlement specification, privacy declaration and test shall identify its applicable responsibilities.

| Documentation field | Requirement                                     |
| ------------------- | ----------------------------------------------- |
| Purpose             | Why the file exists                             |
| Authority           | What the file owns                              |
| Boundaries          | What the file must not implement                |
| Dependencies        | Approved dependencies                           |
| Inputs              | Accepted information                            |
| Outputs             | Produced results                                |
| Lifecycle           | Initialisation and termination behaviour        |
| Concurrency         | Threading and actor isolation                   |
| Security            | Trust boundaries                                |
| Privacy             | Data handling restrictions                      |
| Failure             | Expected failure conditions                     |
| Recovery            | Restoration behaviour                           |
| Compatibility       | Supported platform and engine requirements      |
| Verification        | Associated executable tests                     |
| Provenance          | Applicable design and implementation references |

Generated files may reference shared authoritative documentation.

### PART XLI — EXPECTED FINAL SYSTEM CHARACTERISTICS

### 91\. Target iOS capabilities

Secure

Keychain, appropriate hardware-protected keys, protected storage and verified application signing.

Offline-first

Authorised local financial processing without mandatory internet access.

Power efficient

Adaptive execution according to power, thermal and resource conditions.

Resilient

Recovery from suspension, process termination and interrupted operations.

Modular

Native platform integration without duplication of financial engines.

Adaptive

Support for iPhone, iPad and approved multitasking environments.

Privacy-first

Minimal permissions, controlled disclosures and protected financial information.

Interoperable

Support for local, self-hosted and connected installations.

Independently verifiable

Verified dependencies, signed artifacts and build provenance.

Extensible

Additional Books and capabilities without rewriting the native host.

Accessible

Integration with applicable Apple accessibility capabilities.

Resource-aware

Efficient native execution coordinated with the authoritative runtime.

### PART XLII — ANDROID AND iOS ARCHITECTURAL PARITY

### 92\. Cross-platform responsibility alignment

| Capability               | Android                              | iOS                                |
| ------------------------ | ------------------------------------ | ---------------------------------- |
| Native language          | Kotlin                               | Swift                              |
| Application host         | FlutterActivity                      | FlutterAppDelegate                 |
| Window lifecycle         | Activity                             | Scene                              |
| Protected credentials    | Android Keystore integration         | Keychain                           |
| Hardware-protected keys  | Hardware-backed Keystore             | Secure Enclave                     |
| Biometrics               | BiometricPrompt                      | Local Authentication               |
| Background scheduling    | WorkManager                          | BackgroundTasks                    |
| Native library packaging | ABI-specific libraries               | XCFramework or approved linking    |
| File selection           | Storage Access Framework             | Document picker                    |
| Image selection          | Photo picker                         | PhotosUI                           |
| Notifications            | Android notifications                | UserNotifications                  |
| Remote notifications     | Optional provider integration        | APNs                               |
| Printing                 | Android printing                     | AirPrint                           |
| Commercial integration   | Applicable Android store integration | StoreKit                           |
| Enterprise management    | Managed configurations               | Managed application configurations |
| Application package      | APK/AAB                              | IPA/archive                        |
| Financial engine         | Existing Rust engine                 | Same existing Rust engine          |
| Financial truth          | Ledger Core                          | Same Ledger Core                   |

Both platforms shall expose equivalent application capabilities through shared contracts where practical.

Platform-specific limitations shall be accurately communicated rather than hidden behind unsupported abstractions.

### PART XLIII — PERMANENT ARCHITECTURAL PRINCIPLE

### 93\. Responsibility separation

```text
iOS and iPadOS
    Host Vimbai and integrate with Apple operating systems.

Android
    Hosts Vimbai and integrates with Android.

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

Vimbai should have one authoritative financial architecture, not separate financial engines for every operating system.

The same financial correctness guarantees should apply regardless of whether a user operates Vimbai from an iPhone, Android phone, iPad, desktop computer, self-hosted server or distributed installation.

### PART XLIV — REPOSITORY VERIFICATION STATUS

### 94\. Inspection results and limitations

| Item                                           | Status                                         |
| ---------------------------------------------- | ---------------------------------------------- |
| Repository access                              | Successful                                     |
| Commit pinned                                  | Yes                                            |
| Complete iOS directory inventory               | Verified                                       |
| AppDelegate.swift                              | Read in full                                   |
| SceneDelegate.swift                            | Read in full                                   |
| Info.plist                                     | Read in full                                   |
| Runner-Bridging-Header.h                       | Read in full                                   |
| RunnerTests.swift                              | Read in full                                   |
| Xcode project                                  | Retrieved in full; relevant settings inspected |
| Flutter build configurations                   | Read in full                                   |
| AppFrameworkInfo.plist                         | Read in full                                   |
| iOS .gitignore                                 | Read in full                                   |
| Main workspace definition                      | Read in full                                   |
| Existing image resources                       | Inventoried                                    |
| Storyboard contents                            | Not individually inspected                     |
| Complete Flutter plugin audit at pinned commit | Pending                                        |
| Complete Rust FFI audit                        | Pending                                        |
| Complete local runtime audit                   | Pending                                        |
| Complete repository governance audit           | Pending                                        |
| Apple application registration verification    | Pending                                        |
| Production signing verification                | Pending                                        |
| Proposed expanded architecture                 | Designed                                       |
| Proposed source files                          | Not implemented                                |
| Xcode build execution                          | Not performed                                  |
| Physical-device testing                        | Not performed                                  |
| Repository modifications                       | None                                           |
| D4 certification                               | Pending                                        |

The proposed directory names, Swift modules, application extensions, native engine packaging, security integrations and implementation sequence are architectural design decisions. They are not claims that these capabilities already exist.

The design deliberately preserves the existing scene-based Flutter lifecycle, generated Swift Package Manager integration, Xcode project, workspace and native testing target.

The immediate priority is to establish the authoritative Rust engine integration, verify Apple signing and provisioning, protect local financial data, and demonstrate end-to-end offline financial operation before expanding optional Apple-specific capabilities.
