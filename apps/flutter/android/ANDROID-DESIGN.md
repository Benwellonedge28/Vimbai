**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI ANDROID — COMPREHENSIVE SYSTEM DESIGN

### Native Android application host, platform integration, offline execution, security, resilience, interoperability and distribution

| Attribute                    | Specification                                                                  |
| ---------------------------- | ------------------------------------------------------------------------------ |
| Repository                   | Benwellonedge28/Vimbai                                                         |
| Target directory             | Vimbai/apps/flutter/android/                                                   |
| Master design document       | ANDROID-DESIGN.md                                                              |
| Normative specification      | ANDROID-CONTRACT.md                                                            |
| Architectural classification | Android-native Flutter application host                                        |
| Target readiness             | D4                                                                             |
| Development strategy         | Expand the existing structure                                                  |
| Native platform language     | Kotlin                                                                         |
| Financial engine             | Existing safe-Rust components                                                  |
| Operating model              | Offline-first, privacy-first, self-hosted and connected                        |
| Scalability                  | Resource-constrained mobile devices through enterprise-managed Android devices |
| Inspected commit             | 0d4b750f12afc9e3d48dc2c9b73d8a505621226c                                       |

### PART I — EXISTING REPOSITORY INSPECTION

### 1\. Verified repository baseline

I accessed the actual Vimbai repository through the Repository Manager and retrieved the complete recursive inventory of [`apps/flutter/android/`](https://github.com/Benwellonedge28/Vimbai/tree/0d4b750f12afc9e3d48dc2c9b73d8a505621226c/apps/flutter/android).

Existing files

### 19

Existing subdirectories

### 21

Native Kotlin source files

### 1

Android manifest files

### 3

### 1.1 Existing directory structure

```text
Vimbai/apps/flutter/android/
├── .gitignore
├── build.gradle.kts
├── gradle.properties
├── settings.gradle.kts
├── gradle/
│   └── wrapper/
│       └── gradle-wrapper.properties
└── app/
    ├── build.gradle.kts
    └── src/
        ├── debug/
        │   └── AndroidManifest.xml
        ├── profile/
        │   └── AndroidManifest.xml
        └── main/
            ├── AndroidManifest.xml
            ├── kotlin/
            │   └── com/
            │       └── vimbai/
            │           └── vimbai_mobile_client/
            │               └── MainActivity.kt
            └── res/
                ├── drawable/
                │   └── launch_background.xml
                ├── drawable-v21/
                │   └── launch_background.xml
                ├── mipmap-mdpi/
                │   └── ic_launcher.png
                ├── mipmap-hdpi/
                │   └── ic_launcher.png
                ├── mipmap-xhdpi/
                │   └── ic_launcher.png
                ├── mipmap-xxhdpi/
                │   └── ic_launcher.png
                ├── mipmap-xxxhdpi/
                │   └── ic_launcher.png
                ├── values/
                │   └── styles.xml
                └── values-night/
                    └── styles.xml
```

### 1.2 Architectural classification

The existing Android directory is not a Rust crate. It is the native Android host project for Vimbai's Flutter application.

Its responsibilities shall include Android application lifecycle, operating-system integration, native security capabilities, device services, native engine connectivity, packaging, signing and distribution.

It must not become a second accounting engine, ledger, database implementation, synchronisation engine or independent Flutter application.

### 2\. Existing Android implementation

I read the native activity, all three Android manifests, Gradle configuration, wrapper configuration, `.gitignore`, Flutter `pubspec.yaml` and Flutter application entry point at the same pinned commit.

### 2.1 Existing build configuration

| Configuration                 | Verified repository value                    |
| ----------------------------- | -------------------------------------------- |
| Application ID                | com.vimbai.vimbai_mobile_client              |
| Android namespace             | com.vimbai.vimbai_mobile_client              |
| Android Gradle Plugin         | 9.3.1                                        |
| Gradle distribution           | 9.5.0-all                                    |
| Kotlin plugin declaration     | 2.4.20                                       |
| Java compatibility            | Java 17                                      |
| Kotlin JVM target             | JVM 17                                       |
| Flutter application version   | 1.0.0+1                                      |
| Dart SDK constraint           | >=3.8.0 <4.0.0                               |
| Compile SDK                   | Inherited from Flutter                       |
| Minimum SDK                   | Inherited from Flutter                       |
| Target SDK                    | Inherited from Flutter                       |
| NDK version                   | Inherited from Flutter                       |
| Release signing               | Currently configured with debug signing keys |
| AndroidX                      | Enabled                                      |
| Flutter embedding             | Version 2                                    |
| Gradle JVM heap configuration | 8 GB                                         |

These are values declared in the repository. Their mutual compatibility and successful build execution have not yet been verified.

### 2.2 Existing native activity

The current `MainActivity.kt` contains only:

```kotlin
package com.vimbai.vimbai_mobile_client

import io.flutter.embedding.android.FlutterActivity

class MainActivity : FlutterActivity()
```

This is a minimal Flutter host.

There is no custom native application lifecycle coordinator, native Rust engine bridge, Android Keystore integration or Android background execution implementation in the inspected Android source directory.

Some platform functionality may already be supplied through Flutter plugins. Those plugins must be reconciled before introducing custom implementations.

### 2.3 Existing Android manifest

The main manifest currently provides:

* Flutter application registration.

* Launcher activity registration.

* Exported launcher activity.

* `singleTop` launch mode.

* Hardware acceleration.

* Configuration change handling.

* Flutter launch and normal themes.

* Flutter embedding metadata.

* Android text-processing package visibility.

The debug and profile manifests explicitly declare internet permission.

The main manifest does not explicitly declare internet permission. The final merged release manifest must therefore be inspected before determining whether release builds possess the network access required by the application.

### 2.4 Existing Flutter dependencies relevant to Android

The parent Flutter application already declares the following dependencies.

| Existing dependency | Responsibility                          |
| ------------------- | --------------------------------------- |
| shared_preferences  | Local preferences                       |
| http                | HTTP communication                      |
| connectivity_plus   | Connectivity observation                |
| decimal             | Decimal representation and calculations |
| intl                | Internationalisation and formatting     |
| image_picker        | Camera and image selection              |
| record              | Audio recording                         |
| sqflite             | Local SQLite persistence                |
| path_provider       | Platform storage paths                  |
| provider            | Dependency injection                    |
| uuid                | Identifier generation                   |
| pointycastle        | Cryptographic operations                |
| path                | Filesystem path manipulation            |
| json_annotation     | Model serialization                     |

These existing dependencies establish important non-duplication boundaries.

For example, introducing another native camera picker, connectivity observer or SQLite implementation without first assessing the existing Flutter plugin would unnecessarily increase complexity.

### 2.5 Existing Flutter application entry point

The inspected `apps/flutter/lib/main.dart` currently:

* Creates an authentication service.

* Configures API requests to refresh authentication sessions.

* Checks login status during application startup.

* Returns users to the login page when their session ends.

* Starts the Flutter application and its navigation structure.

The Android host shall integrate with this existing lifecycle rather than implementing a separate login flow or navigation system.

### 3\. Repository findings

| ID       | Finding                                                                                                    | Priority |
| -------- | ---------------------------------------------------------------------------------------------------------- | -------- |
| AND-F001 | Release builds currently use debug signing                                                                 | Critical |
| AND-F002 | Native Android implementation is limited to a minimal Flutter activity                                     | High     |
| AND-F003 | No native Rust library packaging configuration appears in the inspected directory                          | High     |
| AND-F004 | No dedicated Android Keystore integration appears in the native source                                     | High     |
| AND-F005 | Release internet permission requires merged-manifest verification                                          | High     |
| AND-F006 | No explicit application backup rules appear in the main manifest                                           | Critical |
| AND-F007 | No explicit network security configuration appears in the main manifest                                    | High     |
| AND-F008 | Application label remains vimbai_mobile_client                                                             | Medium   |
| AND-F009 | No native unit test directory exists in the inspected inventory                                            | High     |
| AND-F010 | No Android instrumentation test directory exists                                                           | High     |
| AND-F011 | No dedicated native crash-recovery coordination exists in this directory                                   | High     |
| AND-F012 | No explicit native background work coordination exists                                                     | High     |
| AND-F013 | No dedicated Android process-death recovery implementation exists                                          | High     |
| AND-F014 | No dedicated Android permission governance structure exists                                                | High     |
| AND-F015 | No explicit release shrinking and obfuscation configuration appears in the inspected app build file        | Medium   |
| AND-F016 | Gradle JVM configuration may be unsuitable for constrained development machines                            | Medium   |
| AND-F017 | No Gradle distribution checksum is declared in the inspected wrapper properties                            | High     |
| AND-F018 | Gradle wrapper scripts and JAR are ignored and absent from the inspected inventory                         | Medium   |
| AND-F019 | No dedicated Android build provenance structure exists                                                     | High     |
| AND-F020 | No dedicated ABI compatibility verification structure exists                                               | High     |
| AND-F021 | No Android-specific accessibility test structure exists                                                    | High     |
| AND-F022 | No dedicated battery and thermal management integration exists in the native source                        | Medium   |
| AND-F023 | No dedicated Android release documentation exists in the inspected directory                               | High     |
| AND-F024 | No dedicated Android enterprise deployment specifications exist                                            | Medium   |
| AND-F025 | Existing Flutter cryptography and persistence responsibilities require reconciliation with the Rust engine | Critical |

These findings concern the inspected Android directory and selected parent Flutter files. They do not establish that every corresponding capability is absent elsewhere in the repository or in Flutter plugin dependencies.

### PART II — PURPOSE AND ARCHITECTURAL BOUNDARIES

### 4\. Fundamental purpose

The Android application host shall provide a secure, efficient and resilient execution environment for Vimbai on Android devices.

It shall support:

* Smartphones and tablets.

* Foldable devices.

* Android-based desktop environments.

* Resource-constrained devices.

* Enterprise-managed devices.

* Devices with intermittent internet connectivity.

* Completely offline installations.

* Self-hosted Vimbai installations.

* Connected and federated environments.

* Long-running financial operations subject to Android operating-system restrictions.

* Secure document capture, storage, import and export.

* Local financial processing through the authoritative Rust engine.

The Android host must remain lightweight. Financial correctness shall not depend on the Android operating system, Kotlin implementation or Flutter presentation layer.

### 5\. Architectural position

### Vimbai Flutter application

Presentation, navigation, user interaction and application workflows

### Android native host

Application lifecycle

Platform channels

Android Keystore

Device capabilities

Background work

Permissions

Native engine loading

Storage integration

Power management

Android system services

### Existing Rust interoperability boundary

Versioned commands, results, events and native engine interfaces

Local Runtime

Ledger Core

Accounting and domains

Security and identity

Database adapters

Synchronisation and events

The Android host is a platform integration layer, not an alternative implementation of Vimbai.

### 6\. Non-duplication authority matrix

| Component          | Authoritative responsibility             | Android responsibility                       |
| ------------------ | ---------------------------------------- | -------------------------------------------- |
| Flutter lib/       | User interface and application workflows | Native platform integration                  |
| ledger_core        | Financial recording and integrity        | Invoke authorised operations                 |
| Ledger Services    | Ledger operations                        | Transport requests and results               |
| Accounting         | Accounting processing                    | Display and communicate results              |
| Common Money       | Exact monetary arithmetic                | Preserve exact wire representation           |
| Common Currency    | Currency definitions                     | Device localisation integration              |
| Runtime            | Execution and resource coordination      | Android lifecycle and resource signals       |
| Local Runtime      | Local application execution              | Native loading and hosting                   |
| Database adapters  | Financial persistence                    | Supply protected filesystem locations        |
| Security           | Security decisions                       | Android-specific security capabilities       |
| Identity           | Identity establishment                   | Native authentication facilities             |
| RBAC and ABAC      | Access decisions                         | Pass authoritative identity context          |
| Synchronisation    | Replication and reconciliation           | Schedule permitted background execution      |
| Events             | Event production and delivery            | Android event and notification integration   |
| Multimodal         | Recognition and interpretation           | Camera, microphone and file capture          |
| Documents          | Document processing                      | Android document selection and sharing       |
| Intelligence       | Financial intelligence                   | Device capability information                |
| Notifications      | Notification policies                    | Native notification delivery                 |
| Monetization       | Entitlement decisions                    | Platform-specific integration where required |
| Catalog            | Capability discovery                     | Consume applicable capability metadata       |
| Contracts          | Technical interface definitions          | Implement the Android-facing interface       |
| Infrastructure     | Deployment infrastructure                | Android application deployment               |
| Developer platform | SDKs and development tooling             | Android host consumption                     |
| XTASK              | Repository verification                  | Android build and conformance integration    |

### PART III — COMPLETE EXPANDED DIRECTORY STRUCTURE

### 7\. Proposed Android master structure

```text
Vimbai/apps/flutter/android/
├── .gitignore
├── README.md
├── AGENTS.md
├── ANDROID-DESIGN.md
├── ANDROID-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── AUTHORITY-MATRIX.md
├── SECURITY.md
├── PRIVACY.md
├── COMPATIBILITY.md
├── CHANGELOG.md
├── BUILD.md
├── RELEASE.md
├── VERIFICATION.md
├── IMPLEMENTATION-STATUS.md
│
├── build.gradle.kts
├── settings.gradle.kts
├── gradle.properties
├── gradlew
├── gradlew.bat
│
├── gradle/
├── app/
├── build-logic/
├── configuration/
├── native/
├── distribution/
├── signing/
├── compatibility/
├── security/
├── privacy/
├── performance/
├── verification/
├── evidence/
├── benchmarks/
├── fixtures/
├── tooling/
└── docs/
```

The wrapper scripts and JAR shall be restored or reproducibly provisioned according to the repository's approved build policy.

No separate Android financial engine, Android-specific ledger or independent Rust workspace shall be introduced.

### 8\. Native application structure

```text
app/
├── build.gradle.kts
├── proguard-rules.pro
├── README.md
├── APP-DESIGN.md
├── APP-CONTRACT.md
└── src/
    ├── main/
    │   ├── AndroidManifest.xml
    │   ├── kotlin/
    │   │   └── com/
    │   │       └── vimbai/
    │   │           └── vimbai_mobile_client/
    │   │               ├── MainActivity.kt
    │   │               ├── VimbaiApplication.kt
    │   │               ├── foundation/
    │   │               ├── bootstrap/
    │   │               ├── lifecycle/
    │   │               ├── engine/
    │   │               ├── bridge/
    │   │               ├── execution/
    │   │               ├── background/
    │   │               ├── security/
    │   │               ├── identity/
    │   │               ├── privacy/
    │   │               ├── permissions/
    │   │               ├── storage/
    │   │               ├── connectivity/
    │   │               ├── offline/
    │   │               ├── synchronisation/
    │   │               ├── notifications/
    │   │               ├── capture/
    │   │               ├── documents/
    │   │               ├── sharing/
    │   │               ├── printing/
    │   │               ├── intents/
    │   │               ├── links/
    │   │               ├── accessibility/
    │   │               ├── localisation/
    │   │               ├── display/
    │   │               ├── input/
    │   │               ├── device/
    │   │               ├── power/
    │   │               ├── resources/
    │   │               ├── enterprise/
    │   │               ├── recovery/
    │   │               ├── updates/
    │   │               ├── diagnostics/
    │   │               └── compatibility/
    │   ├── res/
    │   └── assets/
    ├── debug/
    ├── profile/
    ├── release/
    ├── test/
    └── androidTest/
```

All additions are proposed target files and directories. Existing Flutter plugins shall be reused wherever they satisfy the requirements.

### PART IV — APPLICATION FOUNDATION AND BOOTSTRAP

### 9\. Foundation

All Kotlin directory structures below are relative to:

```text
app/src/main/kotlin/com/vimbai/vimbai_mobile_client/
```

```text
foundation/
├── PlatformContext.kt
├── PlatformResult.kt
├── PlatformError.kt
├── PlatformCapabilities.kt
├── PlatformConfiguration.kt
├── PlatformClock.kt
├── identifiers/
│   ├── RequestReference.kt
│   └── InstallationReference.kt
├── contracts/
│   ├── PlatformContractVersion.kt
│   ├── CapabilityContract.kt
│   └── NativeResultContract.kt
└── validation/
    ├── InputValidation.kt
    └── PlatformBoundaryValidation.kt
```

The foundation shall contain Android-specific integration primitives.

It shall not duplicate common financial types, identifiers, jurisdiction definitions, calendars or mathematical functions already owned by authoritative components.

### 10\. MainActivity

The existing `MainActivity.kt` shall remain the application entry activity.

Its responsibilities shall be limited to:

* Flutter activity hosting.

* Activity lifecycle delegation.

* Native plugin registration where required.

* Activity result integration.

* Validated incoming intent handling.

* Window and display integration.

* Secure presentation controls.

It shall not execute financial calculations, directly manipulate ledger records or implement synchronisation algorithms.

### 11\. Application lifecycle owner

```text
VimbaiApplication.kt
```

A proposed application-level coordinator shall initialise only process-wide Android services that require application scope.

It shall not hold an Activity reference or expose global mutable financial state.

### 12\. Bootstrap

```text
bootstrap/
├── BootstrapCoordinator.kt
├── BootstrapState.kt
├── BootstrapResult.kt
├── BootstrapFailure.kt
├── configuration/
│   ├── ConfigurationLoader.kt
│   └── ConfigurationValidation.kt
├── environment/
│   ├── AndroidEnvironment.kt
│   ├── RuntimeEnvironment.kt
│   └── StorageEnvironment.kt
├── engine/
│   ├── EngineBootstrap.kt
│   └── EngineReadiness.kt
└── recovery/
    ├── InterruptedBootstrap.kt
    └── BootstrapRecovery.kt
```

### 12.1 Startup sequence

Startup shall not require a successful connection to a central server for capabilities authorised to operate offline.

### PART V — ANDROID LIFECYCLE AND PROCESS MANAGEMENT

### 13\. Lifecycle

```text
lifecycle/
├── ApplicationLifecycle.kt
├── ActivityLifecycle.kt
├── ProcessLifecycle.kt
├── FlutterEngineLifecycle.kt
├── LifecycleCoordinator.kt
├── state/
│   ├── ForegroundState.kt
│   ├── BackgroundState.kt
│   ├── SuspendedState.kt
│   └── TerminationState.kt
├── transitions/
│   ├── ForegroundTransition.kt
│   ├── BackgroundTransition.kt
│   └── ConfigurationTransition.kt
└── restoration/
    ├── ActivityRestoration.kt
    ├── ProcessRestoration.kt
    └── RuntimeRestoration.kt
```

The lifecycle architecture shall account for Android destroying and recreating activities or terminating the entire application process.

Financial correctness must not depend on receiving a graceful shutdown callback.

### 14\. Execution

```text
execution/
├── PlatformExecutionCoordinator.kt
├── ExecutionContext.kt
├── ExecutionResult.kt
├── dispatch/
│   ├── MainThreadDispatcher.kt
│   ├── NativeInvocationDispatcher.kt
│   └── IoDispatcher.kt
├── cancellation/
│   ├── CancellationBridge.kt
│   └── CancellationResult.kt
└── isolation/
    ├── ActivityIsolation.kt
    └── InvocationIsolation.kt
```

The Android execution layer shall dispatch platform operations without implementing another general-purpose runtime scheduler.

Expensive native engine operations shall not block the Android main thread.

### PART VI — NATIVE RUST ENGINE INTEGRATION

### 15\. Engine hosting

```text
engine/
├── NativeEngineHost.kt
├── NativeEngineLoader.kt
├── NativeEngineState.kt
├── NativeEngineCapabilities.kt
├── NativeEngineException.kt
├── lifecycle/
│   ├── EngineInitialisation.kt
│   ├── EngineAttachment.kt
│   ├── EngineDetachment.kt
│   └── EngineShutdown.kt
├── compatibility/
│   ├── EngineVersion.kt
│   ├── AbiCompatibility.kt
│   ├── ContractCompatibility.kt
│   └── FeatureCompatibility.kt
├── invocation/
│   ├── EngineInvocation.kt
│   ├── EngineResponse.kt
│   └── InvocationReference.kt
└── recovery/
    ├── EngineFailure.kt
    ├── EngineRestart.kt
    └── EngineRecovery.kt
```

The native host shall load the existing Rust application engine through an approved interoperability boundary.

The actual Rust library name, exported functions and target crate must be established by inspecting the Rust runtime and FFI architecture before implementation.

### 16\. Flutter platform bridge

```text
bridge/
├── BridgeCoordinator.kt
├── BridgeRegistration.kt
├── BridgeCapabilities.kt
├── channels/
│   ├── ChannelRegistry.kt
│   ├── MethodChannelHandler.kt
│   ├── EventChannelHandler.kt
│   └── ChannelLifecycle.kt
├── requests/
│   ├── RequestDecoder.kt
│   ├── RequestValidation.kt
│   └── RequestDispatch.kt
├── responses/
│   ├── ResponseEncoder.kt
│   ├── ResponseDelivery.kt
│   └── ErrorMapping.kt
├── events/
│   ├── NativeEventBridge.kt
│   ├── EventSubscription.kt
│   └── EventCancellation.kt
└── compatibility/
    ├── BridgeVersion.kt
    └── BridgeNegotiation.kt
```

Flutter platform channels shall primarily handle Android-specific services.

Where an existing Flutter-to-Rust FFI boundary already exists, financial commands should use that boundary rather than being unnecessarily copied through Dart, Kotlin and Rust.

### 17\. Native build and ABI packaging

```text
native/
├── README.md
├── NATIVE-INTEGRATION-DESIGN.md
├── NATIVE-INTEGRATION-CONTRACT.md
├── engine-reference.md
├── abi/
│   ├── supported-targets.toml
│   ├── compatibility.md
│   └── exported-symbols.md
├── build/
│   ├── toolchain-reference.md
│   ├── ndk-configuration.md
│   └── cross-compilation.md
├── packaging/
│   ├── library-manifest.schema.json
│   ├── dependency-validation.md
│   ├── symbol-management.md
│   └── artifact-integrity.md
└── verification/
    ├── library-loading.md
    ├── abi-conformance.md
    └── native-memory-safety.md
```

Proposed Android ABI support shall be assessed against actual device requirements.

| Android ABI | Corresponding Rust target | Proposed applicability                   |
| ----------- | ------------------------- | ---------------------------------------- |
| arm64-v8a   | aarch64-linux-android     | Primary modern mobile architecture       |
| armeabi-v7a | armv7-linux-androideabi   | Older compatible devices where justified |
| x86_64      | x86_64-linux-android      | Emulators and compatible devices         |
| x86         | i686-linux-android        | Optional legacy compatibility            |

Native libraries shall be generated into Gradle-managed build directories and packaged for the appropriate ABI.

The repository shall not maintain manually copied, untraceable native binaries.

Native packaging verification shall include supported memory page sizes, exported symbols, dependency resolution, architecture compatibility and release library integrity.

### PART VII — BACKGROUND EXECUTION AND OFFLINE OPERATION

### 18\. Background work

```text
background/
├── BackgroundWorkCoordinator.kt
├── BackgroundWorkRegistry.kt
├── BackgroundWorkPolicy.kt
├── scheduling/
│   ├── WorkScheduler.kt
│   ├── WorkConstraints.kt
│   ├── UniqueWorkRegistration.kt
│   └── WorkCancellation.kt
├── workers/
│   ├── SynchronisationWorker.kt
│   ├── DeferredOperationWorker.kt
│   ├── MaintenanceWorker.kt
│   └── RecoveryWorker.kt
├── foreground/
│   ├── ForegroundOperationService.kt
│   ├── ForegroundOperationNotification.kt
│   └── ForegroundServicePolicy.kt
└── recovery/
    ├── InterruptedWork.kt
    └── WorkResumption.kt
```

Android WorkManager or an existing compatible Flutter integration should be reused for persistent, deferrable background work.

Foreground services shall only be used for operations permitted by Android's foreground-service rules.

The application shall not attempt to bypass operating-system background execution restrictions.

### 19\. Offline operation

```text
offline/
├── OfflineEnvironment.kt
├── OfflineCapabilityBridge.kt
├── OfflineAvailability.kt
├── LocalExecutionBridge.kt
├── deferred/
│   ├── DeferredExecutionSignal.kt
│   └── DeferredExecutionStatus.kt
└── restoration/
    ├── OfflineStartup.kt
    └── OfflineRecovery.kt
```

The Android host shall allow the existing local runtime to operate without internet access.

It shall not implement a separate offline transaction queue containing another copy of financial truth.

### 20\. Synchronisation

```text
synchronisation/
├── SynchronisationBridge.kt
├── SynchronisationScheduler.kt
├── SynchronisationStatus.kt
├── triggers/
│   ├── ConnectivityTrigger.kt
│   ├── ForegroundTrigger.kt
│   └── UserInitiatedTrigger.kt
├── constraints/
│   ├── NetworkConstraints.kt
│   ├── BatteryConstraints.kt
│   └── StorageConstraints.kt
└── recovery/
    ├── InterruptedSynchronisation.kt
    └── SynchronisationResumption.kt
```

The Android implementation shall provide scheduling and operating-system signals.

Conflict detection, replica consistency, ledger reconciliation and synchronisation authority remain with the authoritative Rust and application components.

### PART VIII — SECURITY AND ZERO TRUST

### 21\. Native security architecture

```text
security/
├── AndroidSecurityCoordinator.kt
├── SecurityCapabilities.kt
├── SecurityStatus.kt
├── keystore/
│   ├── AndroidKeystoreProvider.kt
│   ├── KeyAliasReference.kt
│   ├── KeyGenerationPolicy.kt
│   ├── KeyProtectionCapabilities.kt
│   ├── KeyInvalidation.kt
│   └── KeyDeletion.kt
├── credentials/
│   ├── ProtectedCredentialStore.kt
│   ├── CredentialReference.kt
│   ├── CredentialAccess.kt
│   └── CredentialInvalidation.kt
├── authentication/
│   ├── BiometricAuthentication.kt
│   ├── DeviceCredentialAuthentication.kt
│   ├── AuthenticationAvailability.kt
│   └── AuthenticationResult.kt
├── integrity/
│   ├── ApplicationIntegrity.kt
│   ├── SigningIdentity.kt
│   ├── DeviceIntegritySignals.kt
│   └── IntegrityEvidenceBridge.kt
├── transport/
│   ├── NetworkSecurityPolicy.kt
│   ├── CertificateTrust.kt
│   └── ConnectionSecurityStatus.kt
├── presentation/
│   ├── SensitiveWindowPolicy.kt
│   ├── RecentAppsProtection.kt
│   └── SensitiveClipboardPolicy.kt
└── verification/
    ├── SecuritySelfCheck.kt
    └── SecurityDiagnostics.kt
```

### 21.1 Android Keystore

Android Keystore shall protect appropriate device-bound cryptographic keys and credentials.

Where supported, hardware-backed key protection may be used.

The architecture must account for:

| Condition                            | Required behaviour                                  |
| ------------------------------------ | --------------------------------------------------- |
| Hardware-backed Keystore available   | Use according to authoritative policy               |
| Hardware-backed Keystore unavailable | Explicitly supported fallback or safe refusal       |
| Device credentials changed           | Reconcile affected key access                       |
| Key invalidated                      | Enter controlled recovery                           |
| Device lost                          | Apply established identity and recovery policies    |
| Application reinstalled              | Do not assume previous device keys remain available |

Android Keystore shall not become a second Book-key authority.

The existing Flutter cryptographic implementation and Rust security components must be reconciled before migrating key management.

### 21.2 Biometrics

Biometric authentication shall provide local device authentication evidence.

A successful fingerprint or face authentication shall not automatically grant access to every Book, organisation or financial operation.

Authorisation remains subject to authoritative security decisions.

### 21.3 Rooted devices and device integrity

Device integrity signals may contribute to risk assessment.

The Android host shall not assume that a rooted device is necessarily compromised or that a non-rooted device is necessarily trustworthy.

Access restrictions must be based on explicit security policies and supported evidence.

### PART IX — IDENTITY, PRIVACY AND PERMISSIONS

### 22\. Identity integration

```text
identity/
├── DeviceIdentityBridge.kt
├── InstallationIdentityBridge.kt
├── IdentityEvidenceBridge.kt
├── authentication/
│   ├── NativeAuthenticationRequest.kt
│   └── NativeAuthenticationResponse.kt
├── sessions/
│   ├── SessionLifecycleBridge.kt
│   ├── SessionInvalidation.kt
│   └── DeviceLockSignal.kt
└── recovery/
    ├── DeviceReenrolment.kt
    └── IdentityRecoveryBridge.kt
```

The existing Flutter authentication service shall remain the application authentication integration point until an approved architectural migration establishes another authoritative boundary.

### 23\. Privacy

```text
privacy/
├── PrivacyCoordinator.kt
├── DataDisclosurePolicy.kt
├── permissions/
│   ├── ConsentReference.kt
│   └── PermissionDisclosure.kt
├── presentation/
│   ├── SensitiveScreenProtection.kt
│   └── NotificationRedaction.kt
├── diagnostics/
│   ├── DiagnosticRedaction.kt
│   └── DiagnosticConsent.kt
└── deletion/
    ├── LocalDataDeletionBridge.kt
    └── TemporaryDataCleanup.kt
```

The Android application shall not collect device identifiers, location, contacts, media or usage information merely because the operating system makes those capabilities available.

### 24\. Permission management

```text
permissions/
├── PermissionCoordinator.kt
├── PermissionRegistry.kt
├── PermissionRequest.kt
├── PermissionResult.kt
├── PermissionAvailability.kt
├── capabilities/
│   ├── CameraPermission.kt
│   ├── MicrophonePermission.kt
│   ├── NotificationPermission.kt
│   └── BiometricCapability.kt
└── recovery/
    ├── PermissionDenied.kt
    ├── PermissionRevoked.kt
    └── PermissionSettingsBridge.kt
```

### 24.1 Proposed permission policy

| Capability              | Policy                                             |
| ----------------------- | -------------------------------------------------- |
| Internet                | Available for supported connected functionality    |
| Network state           | Only where connectivity observation requires it    |
| Camera                  | Request when user invokes camera capture           |
| Microphone              | Request when user invokes audio capture            |
| Notifications           | Request when user enables applicable notifications |
| Biometrics              | Use when supported and explicitly configured       |
| Media files             | Prefer system photo picker                         |
| Documents               | Prefer Storage Access Framework                    |
| Contacts                | Not requested by default                           |
| Location                | Not requested by default                           |
| SMS                     | Not requested by default                           |
| Call logs               | Not requested                                      |
| Broad filesystem access | Avoid                                              |
| Background location     | Not required by this design                        |

Permission denial shall disable the affected capability without unnecessarily disabling unrelated financial operations.

### PART X — STORAGE AND DATA PROTECTION

### 25\. Android storage integration

```text
storage/
├── AndroidStorageCoordinator.kt
├── StorageCapabilities.kt
├── StorageStatus.kt
├── paths/
│   ├── PrivateDataPaths.kt
│   ├── CachePaths.kt
│   ├── TemporaryPaths.kt
│   └── ExportPaths.kt
├── protected/
│   ├── ProtectedStorageBridge.kt
│   ├── StorageAccessPolicy.kt
│   └── StorageUnlockState.kt
├── documents/
│   ├── DocumentUriAccess.kt
│   ├── PersistedUriPermissions.kt
│   └── DocumentStreamAccess.kt
├── capacity/
│   ├── AvailableStorage.kt
│   ├── LowStorageSignal.kt
│   └── StoragePressure.kt
├── cleanup/
│   ├── TemporaryFileCleanup.kt
│   └── CacheCleanup.kt
└── recovery/
    ├── StorageUnavailable.kt
    ├── InterruptedFileOperation.kt
    └── StorageRecoveryBridge.kt
```

### 25.1 Storage authority

The existing Flutter application declares `sqflite` and per-Book database path support.

The final architecture must reconcile that persistence with the Rust database adapters and local runtime.

The target shall distinguish:

| Storage category            | Authority                                    |
| --------------------------- | -------------------------------------------- |
| Committed financial records | Authoritative ledger and database components |
| Financial domain records    | Authoritative domain persistence             |
| Flutter presentation cache  | Flutter application                          |
| Device-bound credentials    | Approved protected storage integration       |
| Temporary media             | Android platform storage                     |
| Exported documents          | User-authorised export mechanism             |
| Application preferences     | Flutter or Android preference integration    |

The Android host shall not introduce another authoritative SQLite ledger.

### 25.2 Backup protection

Financial databases, sensitive credentials, temporary documents and device-bound key material shall not be unintentionally transferred through Android automatic backup or device-transfer mechanisms.

Explicit backup and restoration shall use Vimbai's authorised backup architecture.

Android backup rules must be tested rather than assumed to cover every operating-system version and device manufacturer.

### PART XI — CONNECTIVITY AND SELF-HOSTING

### 26\. Connectivity

```text
connectivity/
├── ConnectivityBridge.kt
├── NetworkCapabilitiesBridge.kt
├── NetworkState.kt
├── NetworkChangeObserver.kt
├── constraints/
│   ├── MeteredNetwork.kt
│   ├── RestrictedNetwork.kt
│   └── RoamingState.kt
├── security/
│   ├── SecureConnectionContext.kt
│   └── TrustConfigurationBridge.kt
└── recovery/
    ├── ConnectivityLoss.kt
    └── ConnectivityRestoration.kt
```

The existing `connectivity_plus` dependency shall be evaluated before adding native connectivity observation.

An available network connection shall not automatically mean that a Vimbai server is reachable.

### 27\. Self-hosted connectivity requirements

Android shall support connection to authorised self-hosted installations without embedding a mandatory central production server address.

The host shall support applicable network configurations, including:

* Public HTTPS endpoints.

* Private enterprise networks.

* Local network installations.

* VPN-connected installations.

* User-authorised private certificate authorities.

* Offline local execution.

Certificate verification must not be globally disabled to accommodate self-hosting.

Private trust configurations shall be explicitly scoped and securely managed.

### PART XII — MULTIMODAL CAPTURE AND DOCUMENT INTEGRATION

### 28\. Native capture

```text
capture/
├── CaptureCoordinator.kt
├── CaptureCapabilities.kt
├── CaptureResult.kt
├── camera/
│   ├── CameraCaptureBridge.kt
│   ├── CameraAvailability.kt
│   └── CameraResult.kt
├── images/
│   ├── ImageSelectionBridge.kt
│   ├── ImageMetadata.kt
│   └── ImageStreamAccess.kt
├── audio/
│   ├── AudioCaptureBridge.kt
│   ├── AudioAvailability.kt
│   └── AudioInterruption.kt
├── video/
│   ├── VideoCaptureBridge.kt
│   └── VideoStreamAccess.kt
└── temporary/
    ├── CaptureTemporaryStorage.kt
    └── CaptureCleanup.kt
```

The existing `image_picker` and `record` dependencies should remain the default integration mechanisms where suitable.

Custom native capture code shall only be introduced for demonstrated capability gaps.

### 29\. Multimodal responsibility boundary

Camera

Audio

Documents

### Android capture and stream access

### Existing multimodal and OCR components

Recognition, extraction, interpretation and validation

### Flutter review and confirmation

### Authorised financial processing

Domain validation and ledger commitment

Captured documents, spoken instructions and recognised text must not bypass financial validation or authorisation.

### 30\. Documents

```text
documents/
├── DocumentCoordinator.kt
├── DocumentSelection.kt
├── DocumentCreation.kt
├── DocumentMetadata.kt
├── access/
│   ├── ContentUriReader.kt
│   ├── ContentUriWriter.kt
│   └── DocumentPermission.kt
├── streaming/
│   ├── DocumentInputStream.kt
│   └── DocumentOutputStream.kt
└── recovery/
    ├── DocumentUnavailable.kt
    └── InterruptedDocumentAccess.kt
```

The Android Storage Access Framework shall be preferred for user-selected files.

Large files should be streamed rather than copied entirely into Kotlin or Dart memory.

### PART XIII — NOTIFICATIONS, SHARING AND PRINTING

### 31\. Notifications

```text
notifications/
├── AndroidNotificationBridge.kt
├── NotificationChannelRegistry.kt
├── NotificationCapabilities.kt
├── delivery/
│   ├── LocalNotificationDelivery.kt
│   ├── NotificationUpdate.kt
│   └── NotificationCancellation.kt
├── actions/
│   ├── NotificationActionHandler.kt
│   └── NotificationIntentValidation.kt
├── privacy/
│   ├── LockScreenVisibility.kt
│   └── NotificationContentRedaction.kt
└── permissions/
    └── NotificationPermissionBridge.kt
```

Notification policy and business event generation remain outside the Android host.

Sensitive balances, transaction descriptions and personal information shall not appear on a locked screen by default.

### 32\. Sharing

```text
sharing/
├── ShareCoordinator.kt
├── ShareRequest.kt
├── ShareResult.kt
├── outgoing/
│   ├── AndroidShareSheet.kt
│   ├── TemporaryShareUri.kt
│   └── SharePermission.kt
├── incoming/
│   ├── IncomingShareHandler.kt
│   ├── IncomingContentValidation.kt
│   └── IncomingContentReview.kt
└── cleanup/
    └── SharedContentCleanup.kt
```

Sharing shall use scoped content URIs and temporary access grants.

Receiving a document through another application must not automatically import it into authoritative financial records.

### 33\. Printing

```text
printing/
├── PrintCoordinator.kt
├── PrintRequest.kt
├── PrintResult.kt
├── AndroidPrintBridge.kt
└── PrintDocumentAccess.kt
```

The reporting and document components shall generate the authoritative report.

Android shall only provide integration with the system printing framework.

### PART XIV — INTENTS, DEEP LINKS AND APPLICATION ENTRY

### 34\. Intents

```text
intents/
├── IntentCoordinator.kt
├── IntentRegistry.kt
├── IntentValidation.kt
├── handlers/
│   ├── LauncherIntentHandler.kt
│   ├── DocumentIntentHandler.kt
│   ├── ShareIntentHandler.kt
│   └── NotificationIntentHandler.kt
└── security/
    ├── UntrustedIntentHandling.kt
    └── IntentScopeValidation.kt
```

All external intents shall be treated as untrusted input.

An incoming intent must not directly initiate a privileged financial operation.

### 35\. Links

```text
links/
├── AppLinkCoordinator.kt
├── AppLinkValidation.kt
├── VerifiedAppLinks.kt
├── LinkRoutingBridge.kt
└── UnauthorisedLinkHandling.kt
```

Verified Android App Links may be supported for approved application domains.

Flutter remains responsible for internal application navigation.

### PART XV — ACCESSIBILITY, LOCALISATION AND DISPLAY

### 36\. Accessibility

```text
accessibility/
├── AccessibilityCapabilities.kt
├── AccessibilitySettingsBridge.kt
├── AssistiveTechnologyBridge.kt
├── FontScaleBridge.kt
├── ReducedMotionBridge.kt
└── AccessibilityDiagnostics.kt
```

Vimbai shall support applicable Android accessibility facilities, including screen readers, enlarged text, keyboard navigation and assistive input.

Flutter remains responsible for accessible semantics and the application interface.

### 37\. Localisation

```text
localisation/
├── AndroidLocaleBridge.kt
├── LocaleChangeObserver.kt
├── TimeZoneBridge.kt
├── LayoutDirectionBridge.kt
└── RegionalSettingsBridge.kt
```

Android locale settings may influence presentation but must not alter authoritative financial values.

A device's selected region shall not automatically determine the accounting jurisdiction of every Book.

### 38\. Display

```text
display/
├── DisplayCapabilities.kt
├── WindowMetricsBridge.kt
├── WindowInsetsBridge.kt
├── EdgeToEdgeConfiguration.kt
├── orientation/
│   ├── OrientationBridge.kt
│   └── ConfigurationChangeBridge.kt
├── adaptive/
│   ├── FoldableDeviceBridge.kt
│   ├── MultiWindowBridge.kt
│   └── ExternalDisplayBridge.kt
└── appearance/
    ├── SystemThemeBridge.kt
    └── SystemBarsBridge.kt
```

The host shall support Android window configurations without forcing a single screen size or orientation.

### 39\. Input

```text
input/
├── InputCapabilities.kt
├── KeyboardBridge.kt
├── PointerBridge.kt
├── StylusBridge.kt
├── TextInputBridge.kt
└── ClipboardBridge.kt
```

Support shall be introduced according to actual device capabilities and user requirements.

### PART XVI — DEVICE, POWER AND RESOURCE MANAGEMENT

### 40\. Device capabilities

```text
device/
├── DeviceCapabilities.kt
├── DeviceProfile.kt
├── HardwareCapabilities.kt
├── OperatingSystemCapabilities.kt
├── architecture/
│   ├── AbiDetection.kt
│   └── NativeLibraryCompatibility.kt
├── sensors/
│   └── CapabilityDiscovery.kt
└── configuration/
    ├── DeviceConfiguration.kt
    └── ConfigurationChangeObserver.kt
```

Device discovery shall use the minimum information required to operate correctly.

Persistent hardware fingerprinting shall not be introduced merely for analytics.

### 41\. Power management

```text
power/
├── PowerCoordinator.kt
├── BatteryState.kt
├── ChargingState.kt
├── BatterySaverState.kt
├── ThermalState.kt
├── PowerConstraintBridge.kt
├── scheduling/
│   ├── PowerAwareWork.kt
│   └── DeferredWorkPolicy.kt
└── recovery/
    └── PowerRestorationSignal.kt
```

### 41.1 Adaptive operating profiles

| Device condition          | Proposed behaviour                                  |
| ------------------------- | --------------------------------------------------- |
| Normal power availability | Standard execution                                  |
| Battery saver enabled     | Reduce discretionary background work                |
| Low battery               | Prioritise essential user operations                |
| Device charging           | Permit eligible deferred work                       |
| Thermal pressure          | Reduce optional resource-intensive processing       |
| Metered network           | Defer nonessential large transfers where configured |
| Low available storage     | Suspend unnecessary caching and large imports       |
| Memory pressure           | Release reconstructable resources                   |

This is particularly important for Vimbai users operating with intermittent electricity, limited charging opportunities and constrained mobile hardware.

Financial integrity shall never be sacrificed to reduce battery consumption.

### 42\. Resource management

```text
resources/
├── ResourceCoordinator.kt
├── ResourceCapabilities.kt
├── ResourcePressure.kt
├── memory/
│   ├── MemoryPressureObserver.kt
│   ├── TrimMemoryBridge.kt
│   └── ReconstructableCacheRelease.kt
├── processing/
│   ├── ProcessingCapacity.kt
│   └── ProcessingConstraintBridge.kt
├── storage/
│   ├── StoragePressureObserver.kt
│   └── StorageConstraintBridge.kt
└── adaptation/
    ├── ResourceProfile.kt
    └── RuntimeResourceSignal.kt
```

Android shall communicate resource constraints to the authoritative runtime.

It shall not introduce hardcoded universal limits on the number of Books, organisations, accounts, transactions or financial records.

Actual capacity remains bounded by available device resources and configured operational safeguards.

### PART XVII — ENTERPRISE AND MANAGED DEVICES

### 43\. Enterprise integration

```text
enterprise/
├── EnterpriseCapabilities.kt
├── ManagedConfigurationBridge.kt
├── ManagedDeviceStatus.kt
├── configuration/
│   ├── EnterpriseEndpointConfiguration.kt
│   ├── EnterpriseTrustConfiguration.kt
│   └── ManagedRestrictions.kt
├── profiles/
│   ├── WorkProfileDetection.kt
│   └── ProfileIsolation.kt
└── security/
    ├── ManagedCredentialBridge.kt
    └── EnterprisePolicyEvidence.kt
```

The Android host shall support appropriate enterprise-managed configurations without assuming that Vimbai itself is a mobile device management system.

Organisation administrators must not gain access to unrelated personal Books simply because the application is installed on a managed device.

### PART XVIII — RESILIENCE AND RECOVERY

### 44\. Recovery

```text
recovery/
├── AndroidRecoveryCoordinator.kt
├── RecoveryState.kt
├── RecoveryResult.kt
├── process/
│   ├── ProcessDeathRecovery.kt
│   ├── InterruptedSessionRecovery.kt
│   └── ApplicationStateRestoration.kt
├── engine/
│   ├── NativeEngineRecovery.kt
│   └── EngineAvailabilityRecovery.kt
├── storage/
│   ├── StorageRecoveryBridge.kt
│   └── StorageAccessRestoration.kt
├── operations/
│   ├── PendingOperationReference.kt
│   ├── OperationOutcomeResolution.kt
│   └── InterruptedOperationRecovery.kt
└── diagnostics/
    ├── RecoveryEvidence.kt
    └── RecoveryFailure.kt
```

### 44.1 Financial operation recovery

Consider a user recording a transaction immediately before Android terminates the application process.

The Android host must never infer that a transaction failed simply because it did not receive the response.

The ledger and runtime determine whether the transaction was committed.

### 45\. Updates

```text
updates/
├── UpdateCoordinator.kt
├── InstalledVersion.kt
├── UpdateAvailability.kt
├── compatibility/
│   ├── EngineUpdateCompatibility.kt
│   ├── ContractUpdateCompatibility.kt
│   └── DataCompatibilityBridge.kt
├── installation/
│   ├── UpdatePreparation.kt
│   ├── UpdateCompletion.kt
│   └── InterruptedUpdate.kt
└── recovery/
    ├── UpdateRecovery.kt
    └── RollbackEligibility.kt
```

Application updates shall preserve financial records and existing Book identities.

Database migrations remain the responsibility of authoritative storage components.

An application downgrade shall not be permitted to corrupt data written by a newer incompatible version.

### PART XIX — DIAGNOSTICS AND COMPATIBILITY

### 46\. Diagnostics

```text
diagnostics/
├── AndroidDiagnostics.kt
├── DiagnosticEvent.kt
├── DiagnosticResult.kt
├── logging/
│   ├── PlatformLogger.kt
│   ├── LogRedaction.kt
│   └── LogPolicy.kt
├── failures/
│   ├── NativeFailureReport.kt
│   ├── ApplicationFailureReport.kt
│   └── EngineFailureBridge.kt
├── health/
│   ├── PlatformHealth.kt
│   ├── EngineHealthBridge.kt
│   └── StorageHealthBridge.kt
└── export/
    ├── DiagnosticExport.kt
    └── DiagnosticConsent.kt
```

Production diagnostics shall not include authentication tokens, private keys, unredacted financial records or document contents.

Remote diagnostic transmission shall follow explicit privacy policy and user consent requirements.

### 47\. Android compatibility

```text
compatibility/
├── AndroidCompatibility.kt
├── ApiLevelCapabilities.kt
├── FeatureAvailability.kt
├── platform/
│   ├── BackgroundExecutionCompatibility.kt
│   ├── PermissionCompatibility.kt
│   ├── StorageCompatibility.kt
│   └── NotificationCompatibility.kt
├── devices/
│   ├── HardwareCompatibility.kt
│   └── VendorBehaviourCompatibility.kt
└── engine/
    ├── NativeAbiCompatibility.kt
    └── EngineContractCompatibility.kt
```

Compatibility checks shall be based on supported capabilities and actual platform requirements rather than unnecessarily excluding entire device categories.

### PART XX — ANDROID MANIFEST AND RESOURCES

### 48\. Manifest architecture

The existing three manifests shall be preserved and expanded.

```text
app/src/
├── main/
│   └── AndroidManifest.xml
├── debug/
│   └── AndroidManifest.xml
├── profile/
│   └── AndroidManifest.xml
└── release/
    └── AndroidManifest.xml
```

The release-specific manifest is proposed and should only contain necessary release overrides.

The merged release manifest shall be verified for:

| Requirement             | Target                                    |
| ----------------------- | ----------------------------------------- |
| Application identity    | Stable application ID                     |
| Application label       | Approved Vimbai branding                  |
| Launcher activity       | Explicitly exported                       |
| Internal activities     | Non-exported unless required              |
| Internal services       | Non-exported unless required              |
| Content providers       | Scoped and non-exported where appropriate |
| Network access          | Explicitly justified                      |
| Cleartext communication | Disabled by default                       |
| Backup                  | Explicit sensitive-data exclusions        |
| Permissions             | Minimum necessary                         |
| Deep links              | Validated and verified                    |
| Debuggable status       | Disabled for production                   |
| Foreground services     | Correct declared types where used         |

### 49\. Expanded resources

```text
app/src/main/res/
├── drawable/
│   ├── launch_background.xml
│   ├── ic_launcher_foreground.xml
│   └── ic_notification.xml
├── drawable-v21/
│   └── launch_background.xml
├── drawable-night/
│   └── launch_background.xml
├── mipmap-mdpi/
│   └── ic_launcher.png
├── mipmap-hdpi/
│   └── ic_launcher.png
├── mipmap-xhdpi/
│   └── ic_launcher.png
├── mipmap-xxhdpi/
│   └── ic_launcher.png
├── mipmap-xxxhdpi/
│   └── ic_launcher.png
├── mipmap-anydpi-v26/
│   ├── ic_launcher.xml
│   └── ic_launcher_round.xml
├── values/
│   ├── styles.xml
│   ├── strings.xml
│   ├── colors.xml
│   └── dimensions.xml
├── values-night/
│   ├── styles.xml
│   └── colors.xml
├── values-v31/
│   └── styles.xml
└── xml/
    ├── network_security_config.xml
    ├── backup_rules.xml
    ├── data_extraction_rules.xml
    ├── file_paths.xml
    └── managed_configurations.xml
```

Additional language-specific resources shall be generated or maintained according to the authoritative localisation architecture.

Flutter application icons, illustrations, fonts and user interface assets shall remain in the appropriate shared application asset locations.

### PART XXI — GRADLE AND BUILD ENGINEERING

### 50\. Gradle expansion

```text
gradle/
├── wrapper/
│   ├── gradle-wrapper.properties
│   └── gradle-wrapper.jar
├── libs.versions.toml
├── verification-metadata.xml
└── README.md
```

Dependency versions shall be centrally governed where practical.

The existing Flutter Gradle integration must remain compatible with the selected Android Gradle Plugin, Kotlin, Java and Gradle versions.

### 51\. Build logic

```text
build-logic/
├── README.md
├── settings.gradle.kts
├── build.gradle.kts
└── src/
    ├── main/
    │   └── kotlin/
    │       ├── AndroidApplicationConvention.kt
    │       ├── AndroidSecurityConvention.kt
    │       ├── NativePackagingConvention.kt
    │       ├── ReleaseVerificationConvention.kt
    │       └── DependencyVerificationConvention.kt
    └── test/
```

A separate Gradle convention build should only be introduced when the existing Gradle files become sufficiently complex to justify it.

It shall not replace Flutter's existing build integration.

### 52\. Build configuration

```text
configuration/
├── README.md
├── sdk/
│   ├── sdk-policy.md
│   └── compatibility-matrix.md
├── toolchains/
│   ├── java.md
│   ├── kotlin.md
│   ├── gradle.md
│   ├── flutter.md
│   ├── rust.md
│   └── ndk.md
├── profiles/
│   ├── constrained-build.md
│   ├── standard-build.md
│   └── ci-build.md
├── environments/
│   ├── development.md
│   ├── testing.md
│   └── production.md
└── dependencies/
    ├── dependency-policy.md
    └── dependency-verification.md
```

### 52.1 Resource-aware development

The current Gradle JVM configuration declares an 8 GB maximum heap and 4 GB maximum metaspace.

The expanded build architecture shall support configurable development profiles instead of requiring every developer to use that configuration.

| Build profile | Purpose                                            |
| ------------- | -------------------------------------------------- |
| Constrained   | Lower-memory development environments              |
| Standard      | Ordinary development workstations                  |
| CI            | Reproducible automated builds                      |
| Release       | Fully verified production artifacts                |
| Offline       | Builds from previously verified local dependencies |

The actual resource values shall be established through build measurements.

### PART XXII — APPLICATION SIGNING AND DISTRIBUTION

### 53\. Signing

```text
signing/
├── README.md
├── SIGNING-DESIGN.md
├── SIGNING-CONTRACT.md
├── policies/
│   ├── debug-signing.md
│   ├── release-signing.md
│   ├── key-rotation.md
│   └── key-recovery.md
├── configuration/
│   └── signing.properties.example
├── verification/
│   ├── certificate-verification.md
│   ├── signature-verification.md
│   └── signing-continuity.md
└── recovery/
    ├── lost-upload-key.md
    └── compromised-key.md
```

The existing debug signing configuration is a production release blocker.

Production release builds must fail if the required approved release-signing configuration is unavailable.

Keystores, passwords and private signing keys shall never be committed to the repository.

### 54\. Distribution

```text
distribution/
├── README.md
├── DISTRIBUTION-DESIGN.md
├── DISTRIBUTION-CONTRACT.md
├── google-play/
│   ├── release-process.md
│   ├── application-identity.md
│   ├── app-bundle.md
│   ├── testing-tracks.md
│   └── policy-verification.md
├── direct/
│   ├── signed-apk.md
│   ├── artifact-verification.md
│   └── installation.md
├── enterprise/
│   ├── managed-distribution.md
│   └── private-deployment.md
├── offline/
│   ├── offline-installation.md
│   └── offline-artifact-verification.md
└── releases/
    ├── release-manifest.schema.json
    ├── release-checklist.md
    └── release-provenance.md
```

The architecture shall support both Google Play distribution and authorised direct distribution, consistent with Vimbai's distribution objectives.

The existing application ID should not be changed without assessing its relationship to the registered application identity, existing installations and signing continuity.

### 54.1 Distribution artifacts

| Artifact             | Purpose                                       |
| -------------------- | --------------------------------------------- |
| AAB                  | Google Play application distribution          |
| APK                  | Direct or authorised enterprise installation  |
| ABI-specific APK     | Smaller architecture-specific installation    |
| Universal APK        | Optional broad-compatible direct distribution |
| Native debug symbols | Controlled crash analysis                     |
| Mapping files        | Controlled release diagnostics                |
| SBOM                 | Software dependency inventory                 |
| SHA-256 manifest     | Artifact integrity verification               |
| Build provenance     | Traceability to source and toolchains         |

Signing identity must be reconciled across distribution channels if users are expected to update seamlessly between them.

### PART XXIII — ROOT-LEVEL ANDROID SPECIFICATIONS

### 55\. Compatibility documentation

```text
compatibility/
├── README.md
├── ANDROID-COMPATIBILITY.md
├── platform/
│   ├── supported-api-levels.md
│   ├── permissions.md
│   └── operating-system-restrictions.md
├── hardware/
│   ├── supported-architectures.md
│   ├── memory-profiles.md
│   └── display-profiles.md
├── toolchains/
│   ├── flutter-gradle-matrix.md
│   └── rust-ndk-matrix.md
└── consumers/
    ├── native-engine.md
    └── flutter-application.md
```

### 56\. Security specifications

```text
security/
├── README.md
├── ANDROID-SECURITY-CONTRACT.md
├── threat-model/
│   ├── trust-boundaries.md
│   ├── malicious-applications.md
│   ├── device-compromise.md
│   ├── credential-theft.md
│   ├── malicious-intents.md
│   └── supply-chain.md
├── controls/
│   ├── keystore.md
│   ├── protected-storage.md
│   ├── network-security.md
│   ├── application-signing.md
│   └── permission-minimisation.md
└── verification/
    ├── manifest-verification.md
    ├── component-exposure.md
    └── sensitive-data-verification.md
```

### 57\. Privacy specifications

```text
privacy/
├── README.md
├── ANDROID-PRIVACY-CONTRACT.md
├── data-inventory.md
├── permission-disclosures.md
├── local-data-protection.md
├── backup-exclusions.md
├── diagnostic-disclosure.md
├── notification-privacy.md
└── distribution-disclosures.md
```

### 58\. Performance specifications

```text
performance/
├── README.md
├── PERFORMANCE-CONTRACT.md
├── startup/
│   ├── cold-start.md
│   ├── warm-start.md
│   └── engine-initialisation.md
├── responsiveness/
│   ├── main-thread.md
│   ├── frame-performance.md
│   └── native-invocation.md
├── resources/
│   ├── memory.md
│   ├── storage.md
│   ├── battery.md
│   └── thermal.md
└── workloads/
    ├── offline-accounting.md
    ├── document-import.md
    ├── large-book.md
    └── synchronisation.md
```

Performance requirements shall be established from measured workloads, not unsupported promises of unlimited throughput.

### PART XXIV — TESTING ARCHITECTURE

### 59\. Native unit tests

```text
app/src/test/
└── kotlin/
    └── com/
        └── vimbai/
            └── vimbai_mobile_client/
                ├── foundation/
                │   └── PlatformResultTest.kt
                ├── bootstrap/
                │   └── BootstrapCoordinatorTest.kt
                ├── bridge/
                │   ├── RequestValidationTest.kt
                │   └── ErrorMappingTest.kt
                ├── engine/
                │   └── EngineCompatibilityTest.kt
                ├── lifecycle/
                │   └── LifecycleCoordinatorTest.kt
                ├── permissions/
                │   └── PermissionPolicyTest.kt
                ├── security/
                │   └── SecurityPolicyTest.kt
                ├── storage/
                │   └── StoragePathTest.kt
                ├── background/
                │   └── WorkConstraintsTest.kt
                ├── recovery/
                │   └── OperationRecoveryTest.kt
                └── diagnostics/
                    └── LogRedactionTest.kt
```

### 60\. Android instrumentation tests

```text
app/src/androidTest/
└── kotlin/
    └── com/
        └── vimbai/
            └── vimbai_mobile_client/
                ├── startup/
                │   └── ApplicationStartupTest.kt
                ├── engine/
                │   ├── NativeLibraryLoadingTest.kt
                │   └── EngineInvocationTest.kt
                ├── lifecycle/
                │   ├── ActivityRecreationTest.kt
                │   └── ProcessRestorationTest.kt
                ├── security/
                │   ├── KeystoreIntegrationTest.kt
                │   ├── CredentialProtectionTest.kt
                │   └── IntentIsolationTest.kt
                ├── storage/
                │   ├── ProtectedStorageTest.kt
                │   └── DocumentAccessTest.kt
                ├── offline/
                │   └── OfflineStartupTest.kt
                ├── background/
                │   └── BackgroundWorkTest.kt
                ├── notifications/
                │   └── NotificationPrivacyTest.kt
                ├── recovery/
                │   └── InterruptedOperationTest.kt
                └── accessibility/
                    └── NativeAccessibilityTest.kt
```

### 61\. Test responsibility boundaries

| Test category                   | Authoritative location                    |
| ------------------------------- | ----------------------------------------- |
| Ledger mathematical correctness | Ledger Core tests                         |
| Accounting correctness          | Accounting domain tests                   |
| Financial arithmetic            | Common Money tests                        |
| Database transaction guarantees | Database adapter tests                    |
| Runtime execution               | Runtime tests                             |
| Flutter widgets and navigation  | Flutter tests                             |
| Android lifecycle               | Android instrumentation tests             |
| Android Keystore                | Android instrumentation tests             |
| Native library loading          | Android integration tests                 |
| End-to-end mobile operation     | Coordinated application integration tests |

Android tests shall verify the integration of existing financial guarantees without reimplementing the financial test engines.

### PART XXV — VERIFICATION, EVIDENCE AND BENCHMARKS

### 62\. Verification

```text
verification/
├── README.md
├── VERIFICATION-DESIGN.md
├── build/
│   ├── toolchain-verification.md
│   ├── dependency-verification.md
│   └── reproducible-builds.md
├── manifests/
│   ├── debug-manifest.md
│   ├── profile-manifest.md
│   └── release-manifest.md
├── native/
│   ├── abi-verification.md
│   ├── native-library-verification.md
│   └── engine-compatibility.md
├── security/
│   ├── signing-verification.md
│   ├── permission-verification.md
│   └── storage-protection.md
├── distribution/
│   ├── apk-verification.md
│   ├── aab-verification.md
│   └── installation-verification.md
└── readiness/
    ├── acceptance-criteria.md
    └── readiness-report.schema.json
```

### 63\. Evidence

```text
evidence/
├── README.md
├── evidence.schema.json
├── build/
│   └── build-evidence.schema.json
├── tests/
│   └── test-evidence.schema.json
├── devices/
│   └── device-test-matrix.schema.json
├── security/
│   └── security-evidence.schema.json
└── releases/
    └── release-evidence.schema.json
```

### 64\. Benchmarks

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
│   └── background-synchronisation.md
├── device-profiles/
│   ├── constrained-device.md
│   ├── standard-device.md
│   └── enterprise-device.md
└── results/
    └── benchmark-result.schema.json
```

### 65\. Fixtures

```text
fixtures/
├── README.md
├── manifests/
├── intents/
├── permissions/
├── platform-messages/
├── engine-responses/
├── synthetic-documents/
├── lifecycle-events/
├── recovery-scenarios/
└── compatibility/
```

All fixtures shall use synthetic data and test-only credentials.

### PART XXVI — TOOLING AND DOCUMENTATION

### 66\. Tooling

```text
tooling/
├── README.md
├── build/
│   ├── android-build.md
│   ├── native-build.md
│   └── offline-build.md
├── inspection/
│   ├── merged-manifest.md
│   ├── apk-inspection.md
│   └── native-library-inspection.md
├── verification/
│   ├── dependency-verification.md
│   └── release-verification.md
└── integration/
    ├── xtask-integration.md
    └── ci-integration.md
```

Existing Gradle, Flutter, Cargo and XTASK tooling shall be reused.

The Android directory shall not introduce a competing repository-wide build system.

### 67\. Documentation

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
│   ├── constrained-development.md
│   ├── debugging.md
│   └── adding-platform-capabilities.md
├── security/
│   ├── keystore-integration.md
│   ├── credential-protection.md
│   └── release-security.md
├── deployment/
│   ├── google-play.md
│   ├── direct-installation.md
│   ├── enterprise-installation.md
│   └── offline-installation.md
├── operations/
│   ├── updates.md
│   ├── recovery.md
│   └── diagnostics.md
└── troubleshooting/
    ├── build-failure.md
    ├── native-library-failure.md
    ├── permission-failure.md
    ├── storage-failure.md
    └── application-startup-failure.md
```

### PART XXVII — FINANCIAL OPERATION END-TO-END DESIGN

### 68\. Local financial transaction execution

User enters a transaction

Flutter presentation

Validate application request

Application orchestration

Invoke compatible local engine

Native interoperability boundary

Verify identity and authority

Security and identity components

Apply financial rules

Accounting and applicable domains

Commit authoritative financial records

Ledger Core and storage adapters

Update applicable financial projections

Accounting and reporting

Return committed result

Runtime and application interface

Display updated financial position

Flutter presentation

Users shall be able to access financial statements and reports based on committed financial state without requiring arbitrary month-end processing delays.

The Android host shall communicate processing status accurately where projections are not yet complete.

It shall never fabricate a balance or assume a successful posting.

### 69\. Book independence

The Android host shall remain Book-type agnostic.

The proposed initial Book types include Personal, Household, Community, Sole Trader and Company.

Adding a new Book type should not require modifications to Android-native code unless the new Book genuinely requires an additional Android-specific capability.

Book applicability, membership, entitlements and financial behaviour shall be provided by authoritative components.

### PART XXVIII — MANDATORY ARCHITECTURAL INVARIANTS

### 70\. Normative requirements

| ID      | Invariant                                                           |
| ------- | ------------------------------------------------------------------- |
| AND-001 | Preserve the existing Flutter application architecture              |
| AND-002 | Preserve application identity unless migration is approved          |
| AND-003 | Android shall not implement a second ledger                         |
| AND-004 | Android shall not implement a second accounting engine              |
| AND-005 | Android shall not implement independent financial arithmetic        |
| AND-006 | Android shall preserve exact monetary representations               |
| AND-007 | Native engine interfaces shall be versioned                         |
| AND-008 | Native libraries shall have verifiable provenance                   |
| AND-009 | Native ABI compatibility shall be verified                          |
| AND-010 | Existing Flutter plugins shall be reused where suitable             |
| AND-011 | Application startup shall support authorised offline operation      |
| AND-012 | Local financial integrity shall not depend on internet availability |
| AND-013 | Financial integrity shall not depend on Activity survival           |
| AND-014 | Financial integrity shall not depend on process survival            |
| AND-015 | Process termination shall not cause duplicate financial posting     |
| AND-016 | Interrupted operation outcomes shall be reconciled                  |
| AND-017 | Request acceptance shall not imply financial commitment             |
| AND-018 | Android shall not bypass authoritative authorisation                |
| AND-019 | Biometric authentication shall not imply unrestricted authority     |
| AND-020 | Client-provided identity assertions shall not be trusted            |
| AND-021 | Device-bound keys shall receive appropriate protection              |
| AND-022 | Production credentials shall not appear in logs                     |
| AND-023 | Production credentials shall not appear in source control           |
| AND-024 | Release builds shall not use debug signing                          |
| AND-025 | Release builds shall not be debuggable                              |
| AND-026 | External intents shall be validated                                 |
| AND-027 | Internal components shall not be unnecessarily exported             |
| AND-028 | Permissions shall be minimised                                      |
| AND-029 | Permission denial shall not disable unrelated functionality         |
| AND-030 | Sensitive data shall not be unintentionally backed up               |
| AND-031 | Sensitive notification content shall be protected                   |
| AND-032 | Cleartext networking shall not be enabled globally                  |
| AND-033 | Self-hosting shall not require disabling certificate verification   |
| AND-034 | Background execution shall respect Android restrictions             |
| AND-035 | Background work shall be recoverable                                |
| AND-036 | Main-thread blocking shall be minimised                             |
| AND-037 | Large documents shall support streaming                             |
| AND-038 | Temporary sensitive data shall be cleaned up                        |
| AND-039 | Book isolation shall be preserved                                   |
| AND-040 | Organisation isolation shall be preserved                           |
| AND-041 | Device locale shall not change financial truth                      |
| AND-042 | Device time shall not override authoritative transaction ordering   |
| AND-043 | Low battery shall not compromise financial integrity                |
| AND-044 | Memory pressure shall not cause financial record loss               |
| AND-045 | Storage exhaustion shall be reported safely                         |
| AND-046 | Updates shall preserve financial data                               |
| AND-047 | Incompatible downgrades shall be prevented                          |
| AND-048 | Diagnostic data shall be appropriately redacted                     |
| AND-049 | Device capability detection shall minimise data collection          |
| AND-050 | Android shall support configurable resource profiles                |
| AND-051 | Build dependencies shall be verifiable                              |
| AND-052 | Release artifacts shall be independently verifiable                 |
| AND-053 | Application distribution shall preserve signing continuity          |
| AND-054 | New Book types shall not require wholesale native rewrites          |
| AND-055 | Android shall not duplicate synchronisation algorithms              |
| AND-056 | Android shall not duplicate OCR and multimodal interpretation       |
| AND-057 | Android shall not duplicate reporting engines                       |
| AND-058 | Android shall not duplicate runtime scheduling authority            |
| AND-059 | Android shall not duplicate database adapters                       |
| AND-060 | Readiness claims shall be supported by executable evidence          |

### PART XXIX — IMPLEMENTATION ROADMAP

### 71\. Ordered implementation phases

| Phase | Required work                                             |
| ----- | --------------------------------------------------------- |
| 1     | Inspect repository-wide Android and Flutter governance    |
| 2     | Inventory all existing Flutter platform integrations      |
| 3     | Inspect existing Rust local runtime                       |
| 4     | Inspect existing Rust interoperability and FFI boundaries |
| 5     | Reconcile Android application identity                    |
| 6     | Verify current Flutter and Gradle toolchain compatibility |
| 7     | Establish Android master design documents                 |
| 8     | Establish responsibility boundaries                       |
| 9     | Correct release signing                                   |
| 10    | Establish reproducible Gradle wrapper provisioning        |
| 11    | Establish dependency verification                         |
| 12    | Establish configurable build profiles                     |
| 13    | Verify merged Android manifests                           |
| 14    | Establish permission governance                           |
| 15    | Establish network security configuration                  |
| 16    | Establish backup and data-transfer protection             |
| 17    | Establish application lifecycle integration               |
| 18    | Establish bootstrap coordination                          |
| 19    | Establish native engine packaging                         |
| 20    | Establish ABI compatibility verification                  |
| 21    | Establish Flutter-native platform bridge                  |
| 22    | Establish engine lifecycle integration                    |
| 23    | Establish Android Keystore integration                    |
| 24    | Reconcile existing Flutter cryptography                   |
| 25    | Reconcile Flutter and Rust persistence authority          |
| 26    | Establish protected storage integration                   |
| 27    | Establish native authentication integration               |
| 28    | Establish identity evidence integration                   |
| 29    | Establish process-death recovery                          |
| 30    | Establish interrupted-operation reconciliation            |
| 31    | Establish offline startup                                 |
| 32    | Establish background work coordination                    |
| 33    | Establish synchronisation scheduling                      |
| 34    | Establish connectivity integration                        |
| 35    | Establish self-hosted connection support                  |
| 36    | Reconcile camera and image plugins                        |
| 37    | Reconcile audio capture plugins                           |
| 38    | Establish streaming document access                       |
| 39    | Establish document import and export integration          |
| 40    | Establish native notification integration                 |
| 41    | Establish notification privacy                            |
| 42    | Establish sharing and printing integration                |
| 43    | Establish intent and App Link validation                  |
| 44    | Establish accessibility integration                       |
| 45    | Establish adaptive display integration                    |
| 46    | Establish device capability discovery                     |
| 47    | Establish power and thermal integration                   |
| 48    | Establish memory and storage pressure handling            |
| 49    | Establish enterprise-managed configuration                |
| 50    | Establish update compatibility                            |
| 51    | Establish native diagnostics                              |
| 52    | Establish unit tests                                      |
| 53    | Establish instrumentation tests                           |
| 54    | Establish process interruption tests                      |
| 55    | Establish native engine conformance tests                 |
| 56    | Establish offline financial operation tests               |
| 57    | Establish end-to-end financial integration tests          |
| 58    | Establish Android security verification                   |
| 59    | Establish performance benchmarks                          |
| 60    | Establish signed APK and AAB generation                   |
| 61    | Establish direct distribution verification                |
| 62    | Establish Google Play release verification                |
| 63    | Establish artifact provenance                             |
| 64    | Establish independent release verification                |
| 65    | Complete per-file documentation                           |
| 66    | Assess D4 readiness                                       |

Every phase shall preserve existing working functionality.

No failing code shall be published merely to satisfy an implementation milestone.

### PART XXX — D4 READINESS ASSESSMENT

### 72\. Proposed Android readiness gates

Android readiness checklist

### 0 / 31

### 0%

Repository governance reconciled

Existing Flutter integrations inventoried

Application identity verified

Toolchain compatibility verified

Release signing corrected

Dependency verification established

Merged manifests verified

Permission minimisation verified

Network security verified

Backup protection verified

Native engine loading verified

ABI compatibility verified

Flutter bridge conformance verified

Keystore protection verified

Persistence authority reconciled

Offline startup verified

Process-death recovery verified

Financial operation idempotency verified

Background execution verified

Synchronisation integration verified

Document streaming verified

Notification privacy verified

Intent security verified

Accessibility verified

Resource-constrained operation verified

Application update safety verified

End-to-end financial integration verified

APK and AAB integrity verified

Independent evidence available

Per-file documentation complete

Repository-wide D4 criteria satisfied

Reset assessment

This is a proposed component-specific assessment checklist. It is not a verified readiness score or official D4 certification.

### PART XXXI — ACCEPTANCE SCENARIOS

### 73\. Mandatory end-to-end verification scenarios

| Scenario                                 | Expected outcome                                              |
| ---------------------------------------- | ------------------------------------------------------------- |
| Start application without internet       | Authorised local capabilities remain available                |
| Record a transaction offline             | Authoritative local engine processes it                       |
| Terminate application during posting     | Outcome recovered without duplicate posting                   |
| Rotate device during processing          | Operation state remains recoverable                           |
| Receive duplicate background work        | Financial operations are not duplicated                       |
| Revoke camera permission                 | Camera unavailable; unrelated accounting remains functional   |
| Revoke microphone permission             | Audio capture unavailable; unrelated operations continue      |
| Exhaust available storage                | Safe refusal or recovery without ledger corruption            |
| Experience memory pressure               | Reconstructable resources released safely                     |
| Lose connectivity during synchronisation | Synchronisation resumes according to authoritative protocol   |
| Enter battery saver mode                 | Optional background work reduced                              |
| Change device locale                     | Canonical financial values remain unchanged                   |
| Change device time zone                  | Historical financial records remain consistent                |
| Receive malicious intent                 | Input rejected or safely handled                              |
| Attempt unauthorised Book access         | Authoritative access decision enforced                        |
| Invalidate Android Keystore key          | Controlled recovery rather than silent data loss              |
| Install an application update            | Existing financial records remain accessible where compatible |
| Attempt incompatible downgrade           | Unsafe access or migration prevented                          |
| Import a large document                  | Streamed processing without unnecessary memory exhaustion     |
| Connect to self-hosted installation      | Connection uses approved trust configuration                  |
| Receive sensitive notification           | Locked-screen disclosure appropriately restricted             |
| Load incompatible native library         | Explicit compatibility failure                                |
| Generate signed release artifact         | Signature and provenance independently verifiable             |
| Add another Book type                    | Existing Android host remains reusable                        |
| Operate on a constrained device          | Resource adaptation without financial integrity compromise    |

### PART XXXII — PER-FILE DOCUMENTATION STANDARD

### 74\. Documentation requirements

Every authored Kotlin source file, Gradle configuration, manifest, resource specification and test shall identify its applicable responsibilities.

| Documentation field | Requirement                                    |
| ------------------- | ---------------------------------------------- |
| Purpose             | Why the file exists                            |
| Authority           | What the file owns                             |
| Boundaries          | What it must not implement                     |
| Dependencies        | Approved platform and application dependencies |
| Inputs              | Accepted information                           |
| Outputs             | Produced results                               |
| Lifecycle           | Initialisation and termination behaviour       |
| Concurrency         | Threading and execution requirements           |
| Security            | Trust boundaries and safeguards                |
| Privacy             | Data handling restrictions                     |
| Failure             | Expected failure conditions                    |
| Recovery            | Applicable restoration behaviour               |
| Compatibility       | Android and engine requirements                |
| Verification        | Associated tests                               |
| Provenance          | Relevant implementation and design references  |

Generated files may reference shared authoritative documentation rather than creating unnecessary duplicate documents.

### PART XXXIII — EXPECTED FINAL SYSTEM CHARACTERISTICS

### 75\. Target Android capabilities

Secure

Protected credentials, scoped permissions, verified signing and explicit trust boundaries.

Offline-first

Authorised local financial operation without mandatory internet access.

Power efficient

Adaptive execution based on battery, thermal and device constraints.

Resilient

Recovery from Android process termination, interrupted operations and connectivity loss.

Modular

Native platform integration without duplication of financial engines.

Device adaptable

Support for constrained smartphones, tablets and managed Android devices.

Privacy-first

Minimum permissions, protected storage and controlled data disclosure.

Interoperable

Compatible integration with local, self-hosted and connected installations.

Independently verifiable

Signed application artifacts, dependency verification and build provenance.

Extensible

Additional Books, domains and capabilities without rewriting the Android host.

### PART XXXIV — FINAL ARCHITECTURAL PRINCIPLE

### 76\. Permanent responsibility separation

```text
Android
    Hosts and integrates with the operating system.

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

The expanded Android host should enable Vimbai to become a powerful mobile financial application without making its financial correctness dependent on Android.

Vimbai's authoritative financial engine should remain reusable across Android, iOS, desktop, servers, offline installations and distributed infrastructure.

### PART XXXV — REPOSITORY VERIFICATION STATUS

### 77\. Inspection results and limitations

| Item                                         | Status                                  |
| -------------------------------------------- | --------------------------------------- |
| Repository access                            | Successful                              |
| Commit pinned                                | Yes                                     |
| Complete Android directory inventory         | Verified                                |
| Native Kotlin source                         | Read in full                            |
| Main Android manifest                        | Read in full                            |
| Debug and profile manifests                  | Read in full                            |
| Gradle configuration files                   | Read in full                            |
| Gradle wrapper properties                    | Read in full                            |
| Android .gitignore                           | Read in full                            |
| Flutter pubspec.yaml                         | Read in full                            |
| Flutter lib/main.dart                        | Read in full                            |
| Parent Flutter README                        | Absent at inspected path                |
| Existing image and style resources           | Inventoried, not individually inspected |
| Complete Flutter plugin implementation audit | Pending                                 |
| Complete Rust runtime and FFI audit          | Pending                                 |
| Complete repository governance audit         | Pending                                 |
| Proposed expanded architecture               | Designed                                |
| Proposed individual files                    | Not yet implemented                     |
| Android build execution                      | Not performed                           |
| Android device testing                       | Not performed                           |
| Repository modifications                     | None                                    |
| D4 certification                             | Pending                                 |

The proposed Kotlin modules, native integration boundaries, Gradle conventions and Android resource structures are design decisions, not claims that these files already exist.

Before implementation, the existing Flutter plugins, Rust runtime, FFI interfaces, database adapters and repository governance must be reconciled with this design.

The immediate priority is to secure the existing Android release configuration, establish the authoritative Rust integration boundary, and verify offline financial operation before expanding optional native capabilities.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 085 implementation handoff reconciliation.** Separate Flutter custody and cold restart verification from Android host assumptions; preserve cents and IDs. See [operation contracts](../../../review/BATCH-085-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-085-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** Restart may recover scoped evidence drafts without submitting disputes, moving money, creating Books or resolving missing owner proof. See [operation contracts](../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Restart preserves scoped pending states without asserting capture, settlement or Ledger effects; no offline Book creation. See [operation contracts](../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Restart can recover encrypted provisional application only; require original owner readback before any replay and do not create Books offline. See [operation contracts](../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Recover the encrypted pending intent and original outcome across process restart. Do not repeat stock issue or create a Book offline. See [operation contracts](../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Reopened staged dispatch or receipt is still pending until original owner outcome resolves; no stock authority from device cache restoration. See [operation contracts](../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Resume blind count intents across process death without exposing prior totals or replaying committed adjustments. See [operation contracts](../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Resume pending evidence after process restart without re-admitting a consumed receipt or inferring that an external payment occurred. See [operation contracts](../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Kill/relaunch recovers enrolled pending intent without repeating accepted work, creating Books offline, or assuming receipt. See [operation contracts](../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Exercise kill/relaunch at every durable handoff boundary. Staged inspection cannot restore device authorization or imply offline creation works. See [operation contracts](../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Restart and managed restore may recover an enrolled draft; they cannot assert settlement, signoff or current authorization. See [operation contracts](../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Kill/reopen recovery may restore a pending encrypted draft only after verified custody and stable scope. It must not create a second approved day-close or make a partial accepted state appear complete. See [operation contracts](../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** Verify durable encrypted staging before reopening a claim after process death. A restart, unlocked UI or verified key handle does not imply server acceptance; preserve scoped custody and avoid a second Book writer. See [operation contracts](../../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** Verify stored encrypted artifact scope and readable format separately from owner approval for active writing. Device restart or process kill does not finish partial stages or change an original intent identity. Old readers and old writers have independent qualification gates. [Implementation gates](../../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.
