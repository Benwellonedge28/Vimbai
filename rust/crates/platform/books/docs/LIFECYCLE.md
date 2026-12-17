# LIFECYCLE

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md), §57. Does not replace the master or qualify runtime behavior.

## Ownership and behavior

Stage provisioning privately until required components and owner policy agree. Publish Active only against the current transition revision. Restriction, closure, archiving and disposal retain history according to owner evidence.

## Acceptance and stop condition

Concurrent close and activate cannot both advance the same revision. Lifecycle state does not imply a financial period closure or permission to delete history.
