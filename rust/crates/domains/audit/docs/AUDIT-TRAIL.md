# AUDIT TRAIL

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md), §110. No replacement, code or runtime claim.

## Design boundary

Record append-only scoped facts with actor reference, resource revision, decision and owner outcome. Attempt, committed action and external observation stay distinct; corrections supersede rather than replace.

## Acceptance and refusal

After lost reply, exact retry resolves one receipt and one event; a timeout never becomes committed. Omit secrets from outward trails.
