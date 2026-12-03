# Authentication to authorization bridge
Status: D2 candidate. Source: ABAC decision.rs 06098d4518863bd3a7c4355e689cf5be2fcc477a; prior Batch 358 RBAC/ABAC public exports and zero_trust.rs. Owns integration contract only; not another policy engine.

Existing ABAC EvaluationContext has public organization_id, resource_type, action, attributes and optional subject_id. Decision exposes effect, allowed, blocked, obligations, evaluations, triggered_count and decided_by. evaluate(&RuleSet, &EvaluationContext, Effect) returns Decision. Warning and approval can be nonblocking; unknown_operator, missing_attribute and type_mismatch are nontriggered outcomes. Therefore allowed alone is insufficient as an execution grant.

## Proposed bridge algorithm
Resolve Book and organisation from verified principal membership and canonical resource lookup. Build EvaluationContext exclusively from authoritative subject, resource and environment attributes, with explicit provenance and revision. Reject scope mismatch before querying unrelated resources. Evaluate RBAC and ABAC on coherent snapshots; require positive grant under explicit policy, deny overrides. Treat unknown operators and invalid mandatory attributes as indeterminate and deny; distinguish legitimate presence checks from missing required facts. Warn does not itself grant. RequireApproval yields PendingApproval until a verified approval bound to principal, operation digest, scope, policy revision and expiry is consumed. Approval cannot override deny. Recheck all bindings at commit per zero-trust/enforcement.md. Preserve legacy evaluation response only as diagnostic, not permission token.

## Integration and migration
Introduce strict enforcement alongside legacy diagnostic endpoint; shadow comparison may record differences without granting operations. Inventory callers and classify read, mutation, administrative and public operations. Switch protected callers only after tests prove no bypass. Reject legacy request-supplied roles, clearance and MFA as authority. Keep existing RBAC/ABAC engines; any semantic changes to their public contracts require compatibility version and explicit migration. No duplicate policy persistence. No financial transfer side effects.

## Resilience
Unavailable or incomplete policy snapshot denies protected execution; return typed retryable unavailable, not empty rules. Scope budgets and caches per deployment and Book. Persist decision evidence with operation receipt as specified by zero-trust contract. Redact sensitive attributes in explanations; retain rule IDs and reason codes. Never retry a mutation without idempotency binding.

## Acceptance
B1 warning-only policy cannot grant without positive grant. B2 pending approval prevents mutation. B3 deny overrides valid approval. B4 unknown mandatory operator denies. B5 missing required attribute denies. B6 cross-Book resource collision denies without disclosure. B7 stale snapshot cannot commit. B8 legacy diagnostic allowed flag cannot bypass gate.

D4 blockers: inspect rule.rs, operator.rs, RBAC store/assignment/role, approval workflow, route adapters, BookScope and transaction implementation. Exact shared types and dependency graph unresolved; no tests executed.
