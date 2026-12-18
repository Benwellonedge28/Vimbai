# File companion: security-scan.yml

**Exact source:** [.github/workflows/security-scan.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/security-scan.yml)

**Git blob:** `af91a2350f5bc7f2be8fa9205154766fea22a381` · 4357 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Track independent scanner outcomes

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `af91a2350f5bc7f2be8fa9205154766fea22a381`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Security assurance

**Typed input and preconditions:** Pinned multiple scanner/SBOM jobs have different failure and continue-on-error behavior..

**Required result:** Record scanner/version/database/policy + candidate and outcome; restrict access to sensitive diagnostics and independently resolve waivers.

**Failure/no-effect boundary:** Successful wrapper job or SBOM file does not prove scanner coverage.

**Acceptance cases (NotRun):**

- B108-21-A: Missing SARIF from required Trivy lane is held pending evidence, not Pass.
- B108-21-B: Observed audit result identifies candidate and policy disposition independently of build result.
