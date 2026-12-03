# Threat modelling authority and lifecycle
Status: D2 candidate; unclaimed local draft, not frozen. Authority: ../DESIGN.md and ../../coverage/authority.md.
Evidence: SECURITY.md at 0801fdb6807c99f985a6a8ace878cf9de42345c6, blob d818a10a0e97cf7e0a83ddcd310eab368d5e566e. Policy states JWT, RBAC/capabilities, MFA, non-root containers, secret injection and scanning; implementation not verified. Its reporting commitment is not an operational guarantee.

## Ownership and integration
Own threat records, attack-surface inventory and risk disposition evidence. Do not own runtime authorization, cryptography, accounting or incident execution. Proposed engineering-only tooling boundary; reconcile with xtask before selecting source paths. No deployed organisation depends on this tooling or central Vimbai availability. Consume versioned component inventory, deployment topology, data classification and dependency graph; emit reviewable threat models and readiness evidence. Child contracts model.md, analysis.md and verification.md are authoritative for their respective responsibilities.

## Lifecycle
Discover assets and entry points; classify data; identify trust boundaries and failure domains; enumerate abuse cases; assign control owners; specify negative tests; review residual risk; approve or reject; invalidate on relevant changes. Each model binds to component revision, deployment profile and policy revision. Missing information produces Incomplete, never Safe. A risk acceptance is scoped, expiring, signed by an authorized independent reviewer and cannot waive mandatory accounting or isolation invariants. Revocation invalidates dependent release evidence. Local deployments retain their own models and evidence without uploading confidential topology.

## Threat catalogue
Cover malicious tenants, stolen devices, privileged insiders, compromised workloads, dependency substitution, replay, injection, confused deputies, resource starvation, ransomware, data leakage, stale offline authority, rollback and split-brain. Include physical theft, malicious extensions and AI inputs, backup compromise and common-mode infrastructure failure. For each, identify asset, actor capability, preconditions, boundary, impact, prevention, detection, containment and recovery. Distinguish confidentiality, integrity, availability, privacy and financial correctness; never average away catastrophic impact.

## Acceptance
TM-01: missing component model blocks readiness. TM-02: changed trust boundary invalidates affected evidence. TM-03: offline review works without central services. TM-04: expired acceptance cannot authorize release. TM-05: mandatory ledger invariants cannot be waived.
