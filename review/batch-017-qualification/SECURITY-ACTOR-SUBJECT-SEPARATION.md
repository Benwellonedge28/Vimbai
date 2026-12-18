# SECURITY-ACTOR-SUBJECT-SEPARATION

**Evidence lane:** Security, Identity and Tenancy. **Status:** Proposed / NotRun.

Design baselines: [SECURITY-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md); [ACCESS-CONTROL-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md); [TENANCY-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md). These baselines identify contract ownership, not evidence that the integration exists.

## Controlled comparison

Remove representation evidence while verified actor stays same.

## What must be observed

Identity attests actor; missing relationship causes zero owner dispatch for represented action.

## Independent witnesses and stop condition

Identity and Tenancy issue their own qualified facts; Access Control and Security qualify operation admission; the effect or custody owner independently witnesses activity and disclosure. Record the tested commit and deployment profile, scoped fixture and initial/final owner state. Compare the control and contrast through separate traces. Do not accept a successful API status, broker delivery, simulation result, or dry-run state as a durable outcome. If required authority or interface is unavailable, mark the affected case Blocked, rather than claiming a pass. Use only isolated synthetic setups with no external payment, notification or publication.
