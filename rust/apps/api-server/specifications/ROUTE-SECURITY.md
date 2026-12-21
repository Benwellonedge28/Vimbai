# ROUTE SECURITY

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 159\. Normative specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/API-SERVER-DESIGN.md#L4492) · Git blob ae9fabb4f939ca85538a094616fb56fb38a0c451. [Reconciled master](../API-SERVER-DESIGN.md) · [Implementation and non-regression gates](../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Bind descriptor authenticated action, tenant and permission vocabulary before dispatch.

## Existing behavior and boundary

The pinned records module documents legacy header and prefixed-path compatibility. Model existing transport separately from proposed typed scope gates, and test both old aliases and genuinely admitted routes before switch. A gateway header alone cannot establish financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L1).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Missing required permission annotation prevents protected route activation.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/api-server/API-SERVER-DESIGN.md:4492](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L4492).

Observed source: The pinned master lists a separate route-security normative specification distinct from route registration and transport contracts.

Required boundary: A route-catalogue description preserves supplied requirement descriptor and owner observation separately from transport readiness; catalogue existence is not actual authority or successful dispatch.

**File-specific proposed acceptance (NotRun):** Synthetic route descriptions R1 and R2 have supplied registration observations Present and Unavailable while owner observation Unknown in both. Preserve distinct records without consulting a real route or making a request.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns route policy and trust zones.

## Does not own

This file does not own Book permission, journal approval or settlement.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob 2a2e0da0a7127bde1160d76c94a3a7b95e3c261a): Route security spec sits within server component.
Proposed readiness behavior: Every protected route binds authoritative context before data reads; default public paths remain narrow and cannot inherit write scope.

## Integration

```text
authenticated scoped requests and runtime capability evidence
   ↓
route policy and trust zones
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

Proposed acceptance IDs GW02, GW03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
