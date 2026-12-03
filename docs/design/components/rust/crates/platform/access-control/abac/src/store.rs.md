

# ABAC snapshot evaluation facade

## 14.1 Document identity

**Work package** ABAC snapshot evaluation facade · P2 and P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/abac/src/store.rs` · **Design path** `docs/design/components/rust/crates/platform/access-control/abac/src/store.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `5d0f257d7a355635f296e1d8b1406ce20c19cd31` · **Review** Complete pinned file reviewed. Callers and related tests checked for this contract.

**Authority and responsible component** ABAC platform. The crate design governs policy semantics. Tenancy, identity and application own verified scope, actor and final enforcement.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own publication and retrieval of immutable policy snapshots for the ABAC evaluator.

## 14.3 Existing implementation

AbacStore exposes rules and mutable default_effect. It delegates add, update, delete, enable and evaluation directly. Default is Deny. Health reports static service metadata plus counts.

## 14.4 Architectural design

Use scoped policy construction with mandatory revision monotonicity and an explicit legacy simulator. Gate protected policy reads on current trustworthy snapshot state.

## 14.5 Directory and file structure

store.rs owns facade composition. rule.rs validates input sets, operator.rs validates operands, and decision.rs produces restrictions.

## 14.6 File-level specifications

Propose snapshot(scope, revision), validate_change(expected, draft) and decide(snapshot, facts, budget). Immutable snapshot construction requires validated rule data, deterministic ordering and usage profile.

## 14.7 Behavioural contracts

Stage and validate the whole policy. CAS the active version under a protected transaction; on conflict discard staging. No change until persisted revision observed. Evaluation never mutates rules, default effects or underlying facts.

## 14.8 Data contracts

Scope, schema version, revision, actor and published permissions are bound independently. Record explicit no-decision behavior for legacy compatibility without opening protected operations.

## 14.9 Financial invariants

Approval effects attach obligations only. Always constrain an existing baseline permission and let the final gate validate finance and storage preconditions.

## 14.10 Error handling

Keep unavailable, stale, corrupt, missing scope and conflict errors separate. Legacy projection retains supported effect strings only.

## 14.11 Integration

Consume verified scoped inputs and pass structured restrictions through to API and identity composition. Audit is stored by the privileged action owner.

## 14.12 Migration

Create and validate new mappings beside legacy sets. Confirm old rules with permissive defaults do not silently activate protected authority. Keep previous revisions for forensic reconstruction.

## 14.13 Security and privacy

Cross-scope policy is never merged implicitly. Rule updates and evaluator use require separate scopes and evidence. Protect internal policy explanations.

## 14.14 Resource management

Cache by bounded scope/revision and evict only when revocation semantics allow. Decline on budget failure or unavailable state.

## 14.15 Implementation sequence

Lock RuleSet contract → implement snapshot facade → connect storage and authority → qualify default behavior.

## 14.16 Verification

Plan missing_scope_never_uses_other_policy_defaults, stale_expected_revision_cannot_publish, snapshot_is_immutable_after_publish and legacy_health_preserves_response.

## 14.17 Acceptance criteria

D4 requires approved role/attribute precedence and active revision contract plus verified integration ownership.

## 14.18 Outstanding decisions

Approval workflow and snapshot consumer migration are pending. No tests or freeze.
