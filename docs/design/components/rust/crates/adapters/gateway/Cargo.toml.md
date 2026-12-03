

# Rust gateway package dependency boundary

## 14.1 Document identity

**Work package** Rust gateway package dependency boundary · P1, P2 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/gateway/Cargo.toml` · **Design path** `docs/design/components/rust/crates/adapters/gateway/Cargo.toml.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `102eca92ccae6d9e118f2f98cac9bc05eed0f414` · **Review** Manifest read completely. Direct relationship verified against workspace manifest/lock evidence.

**Authority and responsible component** Workspace owns dependency and toolchain policy. The named crate owns this manifest.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Declare package vimbai_gateway and its first-party supported workspace composition.

## 14.3 Existing implementation

Axum with ws, chrono, serde_json preserve_order, identity aliased as sso, and tower util.

## 14.4 Architectural design

Keep workspace ownership and one supported dependency direction. Treat every change to dependencies or feature sets as its own reviewed graph change.

## 14.5 Directory and file structure

The pinned package manifest declares direct requirements. Workspace manifest and lockfile record resolution and shared policy. Component source docs own the code behavior.

## 14.6 File-level specifications

No runtime API is introduced by the manifest. Keep package identity and existing features while changing only declarations required by approved source contracts.

## 14.7 Behavioural contracts

Cargo uses the workspace lockfile for pinned resolution. Qualify dependencies and per-feature behavior before distributing builds. Do not turn optional infrastructure into a mandatory package requirement.

## 14.8 Data contracts

Package identity and feature declarations are versioned build metadata. Data or protocol shape remains in the owner specification.

## 14.9 Financial invariants

Build composition does not implement monetary semantics. Required scope and financial contracts are tested independently.

## 14.10 Error handling

Fail the build for missing locked resolution or forbidden dependency direction. Diagnose with package, alias and active profile, excluding private credentials.

## 14.11 Integration

Direct consumers are local-runtime and sync-server. The path table is compiled from the Go route manifest. Do not create a gateway → API dependency as both applications compose them.

## 14.12 Migration

No deployment data migration for the manifest. Lock changes require reviewed updates, compatible features and consumer rebuilds.

## 14.13 Security and privacy

Retain Safe Rust first-party policy and audit unsafe or native third-party code according to workspace supply chain rules.

## 14.14 Resource management

Avoid enabling unnecessary feature sets. Record feature closure and its build and runtime impact.

## 14.15 Implementation sequence

For the isolated route-table implementation, declare serde = { workspace = true } to derive duplicate-field-checking decoders. Serde is already resolved in the workspace lock; update the package dependency edge with Cargo and run the locked gateway build. Other changes depend on integration.

## 14.16 Verification

Plan workspace locked metadata, dependency boundary gate and consumer build coverage against declared target features.

## 14.17 Acceptance criteria

D4 requires final underlying source integrations and verified feature/dependency closure. Accept changed manifest only with tested consumer graph and documented provenance.

## 14.18 Outstanding decisions

Runtime and build verification are pending. No source/manifest edits or freeze.
