# COMPATIBILITY

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md), §57. Does not replace the master or qualify runtime behavior.

## Ownership and behavior

Declare directed reader/writer and profile compatibility by version. Unknown required capabilities fail closed. Preserve interoperable history under approved mappings; a read-only export is not proof of compatible writes.

## Acceptance and stop condition

A compatible old reader cannot grant old-format writing after cutover. Restore or rollback requires verified custody and target compatibility. Unqualified extensions stay off.
