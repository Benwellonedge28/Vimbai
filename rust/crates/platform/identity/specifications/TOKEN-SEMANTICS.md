# TOKEN SEMANTICS

**Proposed / NotRun.** [Named master path, line 2393](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L2393); pinned Git blob 28564638e928640e2766dbc0ff0af919a30a0898. [Reconciled owner design](../PLATFORM-IDENTITY-DESIGN.md) and [implementation gates](../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Verify declared purpose, issuer, audience, time and profile-specific sender binding before admission.

## Ownership and preservation

Platform Identity proves principal/admission evidence, not legal party, tenant membership, grant or financial entitlement. Maintain legacy capability boundaries until a versioned migration qualifies. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

A refresh credential presented at access boundary is refused.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.
