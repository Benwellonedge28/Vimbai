# AUTHENTICATION BINDING

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 159\. Normative specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/API-SERVER-DESIGN.md#L4496) · Git blob ae9fabb4f939ca85538a094616fb56fb38a0c451. [Reconciled master](../API-SERVER-DESIGN.md) · [Implementation and non-regression gates](../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Delegate credentials/audience to identity owner and bind authenticated generation.

## Existing behavior and boundary

The pinned records module documents legacy header and prefixed-path compatibility. Model existing transport separately from proposed typed scope gates, and test both old aliases and genuinely admitted routes before switch. A gateway header alone cannot establish financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L1).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Token for another service yields no current principal context.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/api-server/API-SERVER-DESIGN.md:4496](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L4496).

Observed source: The pinned master lists a separate normative Authentication Binding specification; the existing document states identity owner remains responsible for authentication, distinct from Book permission and financial effects.

Required boundary: Represent the supplied identity-owner observation, evidence revision and API operation outcome independently; an observation descriptor does not create credentials, evaluate authentication or grant authority.

**File-specific proposed acceptance (NotRun):** Given synthetic identity-observation records I1 and I2 at supplied revisions R1 and R2 with grades NotRun and Unknown, preserve distinct refs and statuses while operation effect remains NotRun; no identity or request processing.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns security context from verified session.

## Does not own

This file does not own Book permission, journal approval or settlement.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob e38181b5df87112694c991bceee079d64a059fe5): Authentication and authorization bindings are separately documented.
Proposed readiness behavior: Check permitted issuer/context and exact actor scope; downstream service verifies attributable trusted context.

## Integration

```text
authenticated scoped requests and runtime capability evidence
   ↓
security context from verified session
   ↓
authorized application and effect owners
```

## Scalability

No semantic limit is imposed on eligible routes, scoped requests or supported versions. Enforce scoped resource budgets.

## Determinism

Freeze exact inputs, digest, configuration cut and readiness probe generation.

## Resource safety

Use bounded work; do not expose privileged telemetry or mutate active state from an unqualified check.

## Errors

Distinguish refused, failed, NotRun, unqualified and unknown outcome.

## Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

## Testing

Proposed acceptance IDs GW02 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
