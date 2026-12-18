# federation model

**Contract:** TRUST5-028 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2066](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/IDENTITY-DESIGN.md#L2066).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Share purpose-bound signed assertions only under explicit qualified issuer, recipient, scope and current policy; receiving authority decides.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

IdentityFederationUntrusted refuses equivalent display-label substitution.

## Acceptance fixture TRUST5-028-A1

Replay a claim with matching displayed issuer label but wrong trusted issuer; no grant or verified record appears.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
