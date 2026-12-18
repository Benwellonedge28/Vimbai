# POLICY-COMPATIBILITY

**Workstream:** Governance. **Status:** Proposed / NotRun.  
**Design anchors:** [ACCESS-CONTROL-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md); [SECURITY-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md). These anchors identify ownership and design context; the old behaviour must be confirmed independently for the intended scope.

## What must survive

Typed comparison e.g. missing vs null vs unavailable, and disallow precedence approved for target Record any part that is absent, unsupported or unverified as such. Do not turn a historic defect into an approved guarantee.

## Evidence for switching

Compare old qualified decisions against target and review intentional differences as policy changes Pin the old cut/profile, candidate revision and evidence scope; use an authorized separate witness, not only the target importer's assertion. Compare the state owners' observations after privately staging the candidate.

## Stop or rollback

Unsupported policy retains qualified old authority or refuses; not implicit parity. Switch at most one qualified writer per scope. An old projection, backup or reader is not proof that rollback is safe after new writes. Preserve every admitted post-cut effect and current privacy/policy fence; prefer forward repair or pause if a lossless reverse mapping cannot be demonstrated.

## Readiness gate

Record original and destination identity/revision, manifest or reference proof, classification of unmatched items, reviewer, affected scope and either an eligible rollback cut or a specific forward-repair plan. This design makes no claim of repository deployment or production readiness. Safe Rust only for later implementation.
