# TENANCY ENFORCEMENT

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 159\. Normative specifications](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/API-SERVER-DESIGN.md#L4498) · Git blob ae9fabb4f939ca85538a094616fb56fb38a0c451. [Reconciled master](../API-SERVER-DESIGN.md) · [Implementation and non-regression gates](../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Path and payload tenant selectors only narrow verified membership.

## Existing behavior and boundary

The pinned records module documents legacy header and prefixed-path compatibility. Model existing transport separately from proposed typed scope gates, and test both old aliases and genuinely admitted routes before switch. A gateway header alone cannot establish financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L1).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Conflicting selector gives zero hidden owner lookups.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/api-server/API-SERVER-DESIGN.md:4498](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L4498).

Observed source: The pinned master lists a separate Tenancy Enforcement normative specification; existing scope distinguishes path and payload tenant selectors from verified membership.

Required boundary: A read-only tenancy observation descriptor keeps supplied tenant/Book context labels and membership observation independently; the descriptor is not an actual membership or permission check.

**File-specific proposed acceptance (NotRun):** In two synthetic context descriptions T1 and T2 with different Book labels and supplied membership grades Unknown and NotRun, preserve both contexts and observations without checking membership, reading actual tenant data or assigning rights.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns route tenant and Book isolation.

## Does not own

This file does not own Book permission, journal approval or settlement.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob a5d637b0cd6a7e41323e1a5ee9628f7aa28d0d68): Tenancy enforcement has dedicated spec.
Proposed readiness behavior: No sibling fallback; associated/independent routes use authoritative membership path and redact scope mismatches.

## Integration

```text
authenticated scoped requests and runtime capability evidence
   ↓
route tenant and Book isolation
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

Proposed acceptance IDs GW03, GW07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
