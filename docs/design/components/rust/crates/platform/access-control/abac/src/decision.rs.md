

# Policy restriction and approval decisions

## 14.1 Document identity

**Work package** Policy restriction and approval decisions · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/abac/src/decision.rs` · **Design path** `docs/design/components/rust/crates/platform/access-control/abac/src/decision.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `06098d4518863bd3a7c4355e689cf5be2fcc477a` · **Review** complete

**Authority and responsible component** ABAC combines rule evidence. The composed service owns authorization and the approval workflow owns independent approval records.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own deterministic result aggregation and diagnostics. Policy restrictions may constrain an existing baseline permission and emit obligations.

## 14.3 Existing implementation

`evaluate` scans applicable rows, collects matching effects and reports a single deciding name and deduplicated obligation strings. `allowed` is true for warnings and approval requirements when Deny does not apply. Missing, mismatched and unknown inputs produce detailed non-match reasons. `RuleSet::for_resource` filters disabled rules before evaluation.

## 14.4 Architectural design

Maintain separate policy-result and final authorization types. Gather every relevant approval rule as verifiable evidence. Fail closed for unknown facts on protected actions. Keep the legacy JSON shape at the existing compatibility seam.

## 14.5 Directory and file structure

`decision.rs` evaluates compiled rules, `operator.rs` compares typed operands, `rule.rs` supplies the ordered index, and boundary composition resolves obligations at commit.

## 14.6 File-level specifications

Propose `evaluate(&PolicySnapshot, &VerifiedFacts, &EvaluationBudget) -> Result<Restriction, PolicyError>`. Outcomes contain stable effect, rule IDs/versions, required obligation IDs, warnings and protected reasons. Define safe public result projection separately.

## 14.7 Behavioural contracts

Evaluate matching scope/resource/action and validate provenance. Return Deny for a matching denial, indeterminate for required unverifiable evidence, PendingApproval while any matched obligation remains unresolved, and Pass otherwise. The composed authority still requires the baseline permission. Verify identical results under equivalent rule input order.

## 14.8 Data contracts

Use scope- and digest-bound rule/approval references. Bind obligations to policy revision and normalized command. Audit evidence retains stable rule identifiers and redactable structured reasons. Internal messages are untrusted text.

## 14.9 Financial invariants

Policy evidence may depend on exact amount or period. A satisfied obligation does not change posting requirements or permit a changed command.

## 14.10 Error handling

Distinguish invalid policy, stale policy, missing/invalid required attributes, denied request and pending approval. Prevent negative-case authorization by falling through to a legacy allow default.

## 14.11 Integration

API/tenant composition passes verified facts. Storage consumes completed obligations and revision checks in the same write transaction. Offline application must verify approver and policy freshness evidence locally.

## 14.12 Migration

Keep existing compatibility serialization until caller behavior is measured. Switch each route only after evidence confirms that warnings, approvals and no-match outcomes map as authorized under the new policy.

## 14.13 Security and privacy

Restrict full evaluations to an authorized scope view. Require independent eligible approver and no replay for approval consumption. Separate user-facing reason messages from protected troubleshooting evidence.

## 14.14 Resource management

Bound maximum evaluated work and reported evidence by deployment policy. Preserve critical denial or approval status if the optional explanation is truncated.

## 14.15 Implementation sequence

Validate typed rules/facts → create stable restriction result → connect approval consumption → migrate compatibility envelope → verify enforcement outcomes.

## 14.16 Verification

Plan `warn_does_not_grant_permission`, `all_matching_approval_obligations_are_kept`, `missing_required_fact_denies`, `active_deny_precedes_obligations` and `old_approval_cannot_authorize_new_digest`.

## 14.17 Acceptance criteria

Accept when the legacy envelope cannot authorize a protected mutation and all required rule evidence remains verifiable. D4 requires the workflow owner, approved precedence and route migration contract.

## 14.18 Outstanding decisions

Approve optional attribute semantics and obligation lifecycle. Security and resilience freeze require concurrent use and restart evidence. No tests executed.
