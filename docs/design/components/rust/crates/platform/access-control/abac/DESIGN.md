

# Attribute policy authority and obligations

## 14.1 Document identity

**Work package** Attribute policy authority and obligations · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/abac` · **Design path** `docs/design/components/rust/crates/platform/access-control/abac/DESIGN.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `37cd43c7a604634cafbf207338a0cf0813d3358b` · **Review** Production modules and manifest reviewed. Test cases inventoried by name and relevant assertions sampled.

**Authority and responsible component** ABAC crate. Identity and tenancy supply verified context. Application enforcement owns the final grant.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own registered rules, deterministic condition evaluation and typed obligations. Apply risk restrictions and approval requirements while leaving membership, baseline privileges and ledger posting authority in their respective components.

## 14.3 Existing implementation

`AbacStore` has public rules and a configurable default effect. `evaluate` orders effects deny, approval, warning, allow, default, then sets `allowed` from `blocks`, which only detects Deny. Rule filtering uses organisation/resource strings; disabled rules are prefiltered. `RuleSet::update` validates an updated shape but can change organisation without scoped lookup. `operator.rs` uses `f64` for numeric comparisons and coercion, recursively visits arrays and defaults invalid string operands to empty strings for text predicates. Current test names include compatibility behavior for allowed warnings and approvals. The production API manifest has no direct ABAC dependency at this revision.

## 14.4 Architectural design

Compile scoped typed policies before activation. Bind each attribute to an authority and provenance policy: actor context from identity, scope from tenancy, resource facts from durable state, designated proposed values from validated commands, and environment facts from trusted deployment configuration. Return a strict restriction outcome plus obligations. Legacy response booleans remain a documented compatibility projection only.

## 14.5 Directory and file structure

`rule.rs` owns shape validation and versioned set membership. `operator.rs` owns typed operands/evaluation. `decision.rs` owns combining policy findings, reasons and obligations. `store.rs` manages immutable published revisions after integration. `lib.rs` owns the public surface and `tests.rs` owns crate verification.

## 14.6 File-level specifications

Propose `evaluate(snapshot, facts, budget) -> Result<Restriction, PolicyFailure>` with `Restriction::{Deny, Pass, PendingApproval}` and typed obligations/evidence. `Pass` carries warning evidence and applies only to an existing baseline grant. Missing required attributes, incompatible types and unknown operator versions become indeterminate. Match optional fields via schema-declared presence predicates. Fixed protocol operators have explicit input types and semantics.

## 14.7 Behavioural contracts

Evaluate in stable descending priority, canonical rule ID order. Any matching deny wins. Otherwise collect every matching approval requirement by rule ID/version and deduplicate identical snapshot-bound identifiers. A warning alone cannot convert no baseline grant into a grant. Verify approvals against actor, tenant, action, command digest, rule revision, approver eligibility, separation of duties, expiry and prior use, inside the authorized write fence.

## 14.8 Data contracts

Rule identity is scope plus rule ID, immutable across updates. Persist snapshot revision, schema version, attribute names/types and accepted operators. Monetary comparisons use exact decimal/currency semantics and an explicit conversion basis where policy permits. Specify collection quantifier per operator, including the distinction between absence, null, empty and invalid. Store trace reasons and provenance IDs with sensitive values redacted by policy.

## 14.9 Financial invariants

A price or amount near a policy threshold compares exactly across engines. Require matching currency or approved exact conversion inputs, including rate evidence. Approval applies to the exact operation and does not authorise financial posting on its own.

## 14.10 Error handling

Reject unknown schema paths, operand mismatches, stale revision, unverifiable identity/attribute evidence and work exhaustion before grant issuance. Keep diagnostic evidence in protected audit and return an appropriate denial or temporary-unavailable outcome with correlation reference.

## 14.11 Integration

The engine's authorization composition loads immutable snapshots and converts normalized policy inputs. Storage checks the relevant revisions at write and receipt disclosure. The wire facade never supplies privileged facts through arbitrary JSON. Profile scope and freshness rules apply identically to hosted and local callers.

## 14.12 Migration

Compile old rule shapes without activation. Inventory string coercions, approximate thresholds, unsupported effects and unknown attributes. Translate only verified compatible semantics and review any changed outcome. Compare old/proposed decisions on versioned anonymized fixtures and validate approvals before migration. Never treat an invalid legacy rule as disabled automatically.

## 14.13 Security and privacy

Policy mutation requires scoped authority and tamper-evident revision evidence. Untrusted payload cannot claim trusted attribute provenance. Limit information in explanations. Replay resistance comes from a digest-, expiry- and revision-bound approval consumed atomically. Apply offline delegations only if all required authority evidence is current under local policy.

## 14.14 Resource management

Admit typed collections within byte, element and work budgets. Compile indexes by scope/resource/action. Evaluate bounded inputs without unbounded recursion or repeated clones. Resource exhaustion fails closed. Operator arity and the range's two endpoints are protocol shape constraints, not capacity ceilings.

## 14.15 Implementation sequence

Agree attribute ownership and typing → implement operator compiler → revisioned rules → deterministic restriction combiner → integration with baseline checks and approval persistence → compare and qualify hosted/offline behavior.

## 14.16 Verification

Plan `approval_only_never_produces_a_grant`, `missing_required_fact_is_indeterminate`, `money_threshold_is_exact`, `rule_update_cannot_move_scope`, `approval_is_bound_to_command_revision_and_subject` and `evaluation_is_permutation_invariant`. Fuzz decoder/operator pairs and validate stable outputs on repeated inputs, deep legacy collections and incompatible values.

## 14.17 Acceptance criteria

D4 requires approved typed attribute registry and precedence, scope, workflows and migration. Acceptance requires identical authorized outcomes on hosted and local paths for the same scope/snapshot, plus commit-time refusal for outdated evidence.

## 14.18 Outstanding decisions

Select adoption policy per route, define the protected evaluator's value shapes, and obtain approval-workflow ownership. Existing tests target some legacy behavior and were inventoried. No runtime tests or freeze claimed.
