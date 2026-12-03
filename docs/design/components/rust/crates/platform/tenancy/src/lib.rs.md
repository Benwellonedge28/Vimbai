

# Tenancy library boundary and exports

## 14.1 Document identity

**Work package** Tenancy library boundary and exports · P2 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/tenancy/src/lib.rs` · **Design path** `docs/design/components/rust/crates/platform/tenancy/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `036156dd2922b7d18bc0a1f57c0409e084d1b9f7` · **Review** Complete source reviewed

**Authority and responsible component** Tenancy platform. ADR-010 owns the membership rule and organisation lifecycle. ADR-007 owns persistence.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Expose tenancy and organisation membership vocabulary without embedding transport or ledger rules.

## 14.3 Existing implementation

The root forbids unsafe, exposes `access` and `organisation`, and reexports `allows`, `Access` and two record kinds. API server calls both modules directly. Offline sync currently supplies lower-level Book operations.

## 14.4 Architectural design

Retain compatibility exports while adding the provider-neutral membership reader and validated evidence. Public authority-construction interfaces stay inaccessible to raw transport callers.

## 14.5 Directory and file structure

`lib.rs` owns crate lint and exports. `access.rs` owns resolution and `organisation.rs` owns lifecycle. Cargo manifest owns direct dependencies.

## 14.6 File-level specifications

Maintain `Access` as compatibility view until callers migrate. Re-export only read-only new evidence and required operation/record identities. Place opaque constructors in the module that validates them.

## 14.7 Behavioural contracts

Crate construction introduces no runtime global state. Each consuming runtime provides the applicable store and trusted actor. Prefer one-way dependency use without importing the API or gateway.

## 14.8 Data contracts

Two existing record labels stay wire/persistence compatible. Refer to the owning module for schema and authorization versions.

## 14.9 Financial invariants

Tenancy gives a scoped decision to financial services. It does not supply a posting token.

## 14.10 Error handling

Re-export or adapt structured scoped failures according to the source module. Do not add generic retry or error swallowing at crate root.

## 14.11 Integration

Preserve API external entry points during transition. Adapter/identity providers are injected by application composition. The crate has no start or shutdown hook.

## 14.12 Migration

Introduce audited new interfaces alongside legacy ones. Remove older public forms only after caller reconciliation and compatibility verification.

## 14.13 Security and privacy

Keep forbid-unsafe and hide grant constructors from unauthorized callers. No secret storage or operator configuration at crate root.

## 14.14 Resource management

Exports allocate no resources. Each operation delegates to its owning budget.

## 14.15 Implementation sequence

Approve access/lifecycle surfaces → implement owners → add exports → migrate consumer imports and verify public compatibility.

## 14.16 Verification

Plan external compile cases for valid public evidence reads and inaccessible privileged constructors. Review actual dependents for undocumented direct record mutation.

## 14.17 Acceptance criteria

D4 depends on access and organisation boundaries and exact export ownership. Integration succeeds when supported legacy callers compile and the new public facade cannot manufacture authority.

## 14.18 Outstanding decisions

New export list awaits scoped operation contracts. No runtime tests or freeze.
