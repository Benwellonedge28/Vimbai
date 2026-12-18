# Audit, Workflow and Documents requirements used

At Vimbai main ddae2b599eecf9032955ce2d6fa2698e358ccd1d:
- [Audit master §110](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4100-L4155) names `docs/EVIDENCE-MODEL.md`, `docs/LEDGER-INTEGRATION.md` and `docs/INDEPENDENT-VERIFICATION.md`. Preserve engagement scope, evidence custody, exact financial references and independent verification without a new posting authority.
- [Workflow master §83](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L3225-L3251) names `docs/architecture/approval-model.md`, `financial-integration.md` and `recovery-model.md`. Preserve scoped task and approvals, versioned intent and recovery without another effect engine.
- [Documents master §58](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md#L2086-L2114) names `docs/RESPONSIBILITY_BOUNDARIES.md`, `docs/VERIFICATION_MODEL.md` and `docs/RECOVERY.md`. Preserve the existing document-type design and scoped document implementation. No new provider, format, proof algorithm, or Book activation is approved.

These are new draft companions; exact absence is checked against the complete pinned rust/crates tree when packaging. Runtime evidence remains NotRun.
