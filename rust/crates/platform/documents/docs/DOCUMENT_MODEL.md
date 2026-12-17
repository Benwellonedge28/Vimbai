# DOCUMENT MODEL

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md), §58. No replacement, code or runtime claim.

## Design boundary

Separate scoped durable ID, immutable revision ID, content digest, schema edition and provenance. New corrections link predecessor. Ingest into bounded staging and publish only an authorized qualified content reference.

## Acceptance and refusal

Identical bytes in two Books grant no shared authority. Missing blob stays unavailable, not empty content; correction preserves old issued bytes.
