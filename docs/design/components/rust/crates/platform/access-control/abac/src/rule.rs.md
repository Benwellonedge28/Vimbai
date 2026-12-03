

# ABAC rule-set identity and publication

## 14.1 Document identity

**Work package** ABAC rule-set identity and publication · P2 and P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/abac/src/rule.rs` · **Design path** `docs/design/components/rust/crates/platform/access-control/abac/src/rule.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `c936eeeb43ebea559b34baaf0eb427b6af56e0e8` · **Review** Complete pinned file reviewed. Callers and related tests checked for this contract.

**Authority and responsible component** ABAC platform. The crate design governs policy semantics. Tenancy, identity and application own verified scope, actor and final enforcement.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own rule shape validation, scoped key identity, mutation and deterministic retrieval.

## 14.3 Existing implementation

Rule.validate checks names, known operators and collection arity. RuleSet.add can replace an occupied ID. RuleSet.update retains the previous ID but can change its scope and bypass name uniqueness. for_resource sorts enabled matches by priority and name.

## 14.4 Architectural design

Stage typed rules in an immutable, scoped policy version. Use a unified validation path for creation and replacement. Operator compilation lives with typed comparison.

## 14.5 Directory and file structure

rule.rs owns rule/key/set. operator.rs compiles predicates. decision.rs consumes indexed active snapshots. store.rs publishes revisions.

## 14.6 File-level specifications

Propose create(draft, scope, expected), replace(key, draft, expected), disable(key, expected) producing a staged changed set or a typed failure. Publish via the facade only after durable commit.

## 14.7 Behavioural contracts

Validate identical immutable scope, recognized resource/action path, registered typed predicate, valid optional message and stable unique name before staging. Reject duplicate ID creates and duplicate normalized names. Deny replace/no-scope lookups with no mutation. Sort active candidates by priority descending and canonical ID ascending.

## 14.8 Data contracts

Persist rule key, scope, resource, action constraint, attribute schema version, normalized operator/operand, effect, priority, revision and status. Represent all-actions explicitly. Same-scope naming and cross-scope uniqueness are separate constraints.

## 14.9 Financial invariants

Financial threshold rules receive approved exact units and versioned interpretation. A rule record never confers authorization by itself.

## 14.10 Error handling

Return structured invalid field/operator, duplicate key, revision conflict, incompatible schema and required data unavailable. Diagnostic path excludes operand data.

## 14.11 Integration

Rule changes feed a single snapshot view for evaluators. Preserve compatibility management endpoints and publish committed version/outbox via the application composition and storage.

## 14.12 Migration

Compile and classify legacy rows first. Review unsupported operators, changed storage scope and names before adopting an immutable policy version. Preserve legacy-only behavior in separate tests.

## 14.13 Security and privacy

Scoped policy administration, trusted fact provenance and guarded exposure of protected decision explanations are required.

## 14.14 Resource management

Use indexes on scope/resource/action, bounded snapshot validation and typed exhaustion. No fixed policy size.

## 14.15 Implementation sequence

Pin attribute vocabulary → implement shared validation and revisioned set changes → facade publication → route integration.

## 14.16 Verification

Plan create_cannot_replace_rule, replacement_keeps_scope_and_unique_name, equal_priority_uses_id_order and unknown_operator_does_not_publish.

## 14.17 Acceptance criteria

D4 requires approved attribute schema and version/cutover policy. Acceptance requires no ambiguous read or malformed publish.

## 14.18 Outstanding decisions

Naming, canonical action inventory and audited compatibility remain pending. No tests or freeze.
