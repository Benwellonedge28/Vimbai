

# ABAC public module boundary

## 14.1 Document identity

**Work package** ABAC public module boundary · P2 and P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/abac/src/lib.rs` · **Design path** `docs/design/components/rust/crates/platform/access-control/abac/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `ac0bec7b609eff0d7411d879a24034c01ee9a0a8` · **Review** Complete pinned file reviewed. Callers and related tests checked for this contract.

**Authority and responsible component** ABAC platform. The crate design governs policy semantics. Tenancy, identity and application own verified scope, actor and final enforcement.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own crate exports and lint policy for ABAC. Provide access to the data/evaluator components without creating a process-wide authority.

## 14.3 Existing implementation

The root forbids unsafe source and exposes decision, operator, rule and store; evaluate, Decision, EvaluationContext, RuleOutcome, compare, Comparison, Operator, Effect, Rule, RuleError, RuleSet and AbacStore. Unit tests are included via cfg(test). No direct production consumer outside this crate is recorded in the pinned lock graph.

## 14.4 Architectural design

Keep compatibility names available and introduce only the module-owned validated types to the public facade. Keep protected construction internal.

## 14.5 Directory and file structure

The crate root governs module registration and reexports. Each source module retains its implementation and contract.

## 14.6 File-level specifications

Legacy evaluate and Decision remain available for compatibility. The typed restriction and predicate types are introduced without permissive conversion from the legacy result. Modules retain namespace ownership and explicit visibility.

## 14.7 Behavioural contracts

Exports are compile-time composition only. Loading the crate allocates no mutable global state. Runtime operation requires the applicable verified snapshot.

## 14.8 Data contracts

Type names and versioned public boundaries are source compatibility metadata. Serialization belongs to the owning module.

## 14.9 Financial invariants

Exports confer no posting authority and initialization changes no financial state.

## 14.10 Error handling

Expose structured module errors where applicable. No root-level error recovery policy.

## 14.11 Integration

Match module ownership and the workspace layer restrictions. Future API registry imports only the declared stable types.

## 14.12 Migration

Existing paths remain valid through adoption. Restrict removal of reexports to approved change control.

## 14.13 Security and privacy

Keep forbid-unsafe and prevent unauthorized authority construction through public reexports.

## 14.14 Resource management

No separate allocation or operational limit at the crate root.

## 14.15 Implementation sequence

Qualify owning modules, add compatible exports, and run compile checks for intended consumers.

## 14.16 Verification

Plan abac_core_exports_compile and abac_unverified_state_has_no_authority_constructor.

## 14.17 Acceptance criteria

D4 requires the final scoped snapshot/public type list. Implementation acceptance requires compatibility and valid export privacy.

## 14.18 Outstanding decisions

Public integration types await snapshot and application review. No tests or freeze.
