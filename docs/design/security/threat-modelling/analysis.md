# Threat analysis and boundary enumeration
Status: D2 candidate. Own deterministic engineering analysis, not runtime risk decisions. Depends on model.md and coverage/dependencies.md.

## Proposed API
`analyze(model: &Model, policy: &AnalysisPolicy, budget: &mut WorkBudget) -> Result<AnalysisReport, AnalysisError>`; policy contains versioned required threat categories, impact rules and mandatory control classes. WorkBudget is supplied by caller, never a fixed organisation ceiling. Report includes model digest, policy digest, findings, unresolved references and completeness. Errors distinguish invalid model, unsupported policy, cancelled, budget exhausted and unavailable dependency.

## Algorithm
Validate model and policy; index assets and boundaries by stable IDs; enumerate entry points and cross-domain edges including storage, backups, queues, local IPC, federation and administrative channels. For each edge, apply registered threat rules to actor capability, asset class and operation. Emit a finding for missing control ownership or evidence; require explicit rationale for inapplicable rules. Traverse dependency graph with visited set and explicit queue, not unbounded recursion; report cycles and shared failure domains rather than suppressing them. Sort findings by stable rule/entry/asset tuple. Check cancellation and budget at each iteration; checkpoint bound to input digests; resume only with identical inputs. Complexity is proportional to graph size plus evaluated rule/entry pairs and emitted findings, with indexed lookup costs. No silent truncation. Analysis is read-only and cannot post transactions or change policy.

## Acceptance
TM-12: cross-tenant entry without enforcement owner flagged. TM-13: backup trust edge included. TM-14: cyclic graph terminates with explicit finding. TM-15: interrupted analysis cannot pass readiness. TM-16: changed input invalidates checkpoint. TM-17: stale offline authority requires explicit threat and control.
