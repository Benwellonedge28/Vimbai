# INV-FX

**Workstream:** Commerce. **Status:** Proposed / NotRun.  
**Design anchors:** [INVOICING-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/INVOICING-DESIGN.md); [VIMBAI-DOCUMENTS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md). These anchors identify ownership and design context; the old behaviour must be confirmed independently for the intended scope.

## What must survive

Exact original-currency amount and selected rate provenance Record any part that is absent, unsupported or unverified as such. Do not turn a historic defect into an approved guarantee.

## Evidence for switching

Verify original and reporting amounts, quote direction and quantization policy Pin the old cut/profile, candidate revision and evidence scope; use an authorized separate witness, not only the target importer's assertion. Compare the state owners' observations after privately staging the candidate.

## Stop or rollback

No inferred 1:1 or later rate; retain original interpretation if quote missing. Switch at most one qualified writer per scope. An old projection, backup or reader is not proof that rollback is safe after new writes. Preserve every admitted post-cut effect and current privacy/policy fence; prefer forward repair or pause if a lossless reverse mapping cannot be demonstrated.

## Readiness gate

Record original and destination identity/revision, manifest or reference proof, classification of unmatched items, reviewer, affected scope and either an eligible rollback cut or a specific forward-repair plan. This design makes no claim of repository deployment or production readiness. Safe Rust only for later implementation.
