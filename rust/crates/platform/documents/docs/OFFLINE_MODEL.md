# OFFLINE MODEL

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md), §58. No replacement, code or runtime claim.

## Design boundary

Offline edits carry scoped device, operation ID, base revision and policy evidence. Provisional is not issued or approved. Reconnect revalidates current authority and original outcome before writes.

## Acceptance and refusal

A draft against a newer superseded base conflicts without last-write-wins. Already accepted exact retry resolves its existing receipt.
