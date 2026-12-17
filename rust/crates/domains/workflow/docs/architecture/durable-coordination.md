# Durable workflow coordination

**Proposed · NotRun.** Required by [Workflow master §83](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L3225-L3250).

Workflow owns durable process decisions. A qualified store owns atomic persistence, and each external operation remains with its governing component. Do not create a separate transaction manager or assume an atomic commit across an external destination and the workflow store.

Before dispatch, persist the exact scoped intent and stable operation identity through the approved storage path. An attempt may hold a bounded worker claim but cannot mutate immutable intent. Record outbound request and verified authoritative result as distinct milestones. A qualified receiver deduplicates the original operation and refuses reusing it with conflicting payload. Where the receiver cannot prove that property, uncertain outcomes block retry pending original-scope review. A completion flag from transport is not durable proof.

Upon restart, pick up durable unresolved attempts and resolve original authority. Repair of process projections cannot generate new domain effects. Preserve tenant/Book, version, prior approval and evidence provenance; a newer worker generation or policy refresh cannot fabricate a prior outcome.

**Acceptance:** inject interruption on both sides of the persistence/dispatch boundary and after owner commit before workflow recording. Observations must distinguish no effect, unresolved attempt and verified completion. Confirm duplicate dispatch does not itself yield duplicate financial effects when the owner protocol admits replay. No source, format or provider changes in this draft.
