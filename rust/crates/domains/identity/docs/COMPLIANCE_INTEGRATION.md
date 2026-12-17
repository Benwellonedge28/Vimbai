# COMPLIANCE INTEGRATION

**Contract:** TRUST5-015 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 2121](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md#L2121).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Supply exact dated KYC or KYB assertions and applicability limitations; Compliance chooses obligations, policy and admissibility.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

ComplianceEvidenceStale never implies compliant.

## Acceptance fixture TRUST5-015-A1

Policy rotates after verification: independent re-evaluation required, no auto-approval.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.
