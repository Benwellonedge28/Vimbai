# INTEGRITY MODEL

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md), §110. No replacement, code or runtime claim.

## Design boundary

Treat byte identity, sequence continuity, signer trust and evidence quality as separate proof. Compare with independently trusted checkpoint; preserve signer generation through rotation.

## Acceptance and refusal

A valid prefix cannot prove complete history. If the expected terminal checkpoint cannot be verified, report incomplete or invalid, not a shorter complete trail.
