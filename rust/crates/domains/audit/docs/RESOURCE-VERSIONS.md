# RESOURCE VERSIONS

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md), §110. No replacement, code or runtime claim.

## Design boundary

Use stable resource ID, immutable edition, generation, predecessor and exact content/source receipt. Publication checks expected generation; changed interpretation requires a revision. Signed views pin the old revision.

## Acceptance and refusal

A revision-3 approval cannot verify revision 4; changed bytes under the same operation ID refuse.
