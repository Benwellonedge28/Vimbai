# File companion: pod-disruption-budgets.yaml

**Exact source:** [infrastructure/kubernetes/base/pod-disruption-budgets.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/kubernetes/base/pod-disruption-budgets.yaml)

**Git blob:** `75f17564ddb14d222cfa26a555a42c496b356815` · 758 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Verify effective selector membership

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `75f17564ddb14d222cfa26a555a42c496b356815`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Kubernetes release owner

**Typed input and preconditions:** Pinned separate selectors include backend compound match; rendered workloads and independently observed ready/available count..

**Required result:** Enumerate expected matches and compare candidate policy to approved capacity; require scoped simulated observation before declaring drain readiness.

**Failure/no-effect boundary:** Absent or stale selector match and unsatisfiable minAvailable cannot demonstrate availability.

**Acceptance cases (NotRun):**

- B108-26-A: Selector matches no active workload: no availability claim.
- B108-26-B: One ready replica and required minimum two stops qualified drain readiness.


## Implementation upgrade

Disruption budget target and observed selectable healthy replica count are independent.

## Proposed acceptance (NotRun)

Use inert selector fixture with exactly two eligible and minAvailable two; voluntary removal of one is blocked in the fixture and leaves unrelated selector unchanged.
