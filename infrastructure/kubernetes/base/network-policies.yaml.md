# File companion: network-policies.yaml

**Exact source:** [infrastructure/kubernetes/base/network-policies.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/kubernetes/base/network-policies.yaml)

**Git blob:** `e513bf0055ce622c2571cf2cd256bfe171935b1f` · 1308 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Reconciled source-bound design clarification (NotRun)

Pinned source: [infrastructure/kubernetes/base/network-policies.yaml:7](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/infrastructure/kubernetes/base/network-policies.yaml#L7).

Observed source: The pinned manifest declares a default-deny policy object; object presence or a static manifest check does not establish runtime enforcement by a cluster.

Required boundary: Isolation evidence must distinguish declared policy, independently observed active policy edition, and qualified execution evidence. Missing policy coverage or a configuration-only record leaves isolation unverified, and diagnostics exclude traffic or credentials.

**File-specific proposed acceptance (NotRun):** An inert manifest inventory lists one default-deny object, but no active-policy or isolation evidence for a fictional environment. Expected: declaration present, enforcement NotRun, no live network test, no deployment qualification. NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the stated deployment or operator artifact and its declared inputs in [`infrastructure/kubernetes/base/network-policies.yaml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/infrastructure/kubernetes/base/network-policies.yaml). Start at the pinned review anchor **apiVersion**, line 4; an anchor is not a verified runtime effect.

## Does not own

This file does not own release approval, data ownership, or backend durability proof.

## Invariants

Revision 50 source observation at 2187ba166dcc (blob e513bf0055ce622c2571cf2cd256bfe171935b1f): Base has default deny plus targeted DNS, gateway and broker rules.

Proposed readiness behavior: Verify necessary database/TLS and collector paths from actual workloads, and prove disallowed scope remains denied.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Verify rendered resources, workload identity and approval for the exact deployment; render is not rollout.

## Integration

```text
provider input or owner evidence
   ↓
infrastructure/kubernetes/base/network-policies.yaml
   ↓
qualified view or downstream adapter
```

## Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

## Determinism

Pin artifact, environment, configuration and precedence. Do not assume timing or completion order.

## Resource safety

Bound bounded rollout/restore work and retained history; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

## Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Preserve native manifest or command format, opaque IDs and exact artifact digest.

## Testing

Proposed acceptance IDs DR01, DR04, DR08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Verify plan/apply separation and a safe stop when compatibility evidence is unavailable. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0420 · infrastructure/kubernetes/base/network-policies.yaml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/infrastructure/kubernetes/base/network-policies.yaml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/infrastructure/kubernetes/base/network-policies.yaml.md)

Source Git blob: e513bf0055ce622c2571cf2cd256bfe171935b1f. Companion SHA-256: da793e50d6546f0a49868ad1345c3ca721510501532977e86b80d371c2fb8158.

Review type: deployment artifact. Static source verified; runtime NotRun.

#### Review anchors

- [apiVersion, L4](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/infrastructure/kubernetes/base/network-policies.yaml#L4)
- [kind, L5](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/infrastructure/kubernetes/base/network-policies.yaml#L5)
- [metadata, L6](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/infrastructure/kubernetes/base/network-policies.yaml#L6)

#### Implementation boundary

**Preserve:** Verify rendered resources, workload identity and approval for the exact deployment; render is not rollout.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Compare effective resources, identity, rollout/rollback and verified image/config digest in an isolated target. A manifest render is not deployment evidence.

[Shared Books contract](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
