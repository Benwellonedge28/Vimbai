# Batch 1 manifest: Security and Access Control

Design-only proposed additions for Vimbai, against pinned repository `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`. Every proposed target is a new file relative to that pin, not a replacement. Exact pinned GitHub Contents reads for each of the four paths returned 404. The pinned Repository Manager access-control tree returned 20 entries (including existing `rbac/` and `abac/`, no `docs/` or `authorization/` subtree); the Security tree reports 575 entries and the first page includes the existing crate manifest, master and source. This is not evidence about uncommitted local documents. No exact Rev211 bytes were available to this work.

| New proposed path | Master requirement and source |
|---|---|
| `rust/crates/domains/security/SECURITY_CONTRACT.md` | Access Control Design §§2.1, 6 and 70 give this exact path and require authoritative integration. Security Design §§4, 7, 10–25 and 35 specify protective decisions and effect/owner boundaries. This draft must be compared with the separately held local document before any adoption; if it exists, do not overwrite it. |
| `rust/crates/platform/access-control/ACCESS-CONTROL-CONTRACT.md` | Access Control Design §8 names the root family contract; §§5–7, 33, 40–41 and 65 establish owner hierarchy and prohibit duplicating Security or adding a conditional crate absent proven need. |
| `rust/crates/platform/access-control/rbac/RBAC-CONTRACT.md` | Access Control Design §9 names it; §§10–20 and 63 specify scoped assignments, acyclicity, explicitly supplied time and independent conformance. |
| `rust/crates/platform/access-control/abac/ABAC-CONTRACT.md` | Access Control Design §21 names it; §§22–32 and 64 specify typed facts, qualified outcomes, compatibility and bounded evaluation. |

Pinned masters read in full: Security Design blob `9d5cbaf60eda9334757db5b6a38a152f83d24528`, Access Control Design blob `b372bb02a59ce47b1427037ed10359e1b687ebf5`. Current source evidence reconciled in prior pinned reads: protected Security engine blob `021912b3990035d6612c30fbc9f652e7bdd438ec` versus simulation blob `c46251c1239bfbf1053c4d9e06b1b5837ca3cdf0`; RBAC assignment blob `fab2852f21d405a2074fa8eca41b71dddda04173`; ABAC decision blob `b4cf3de9dabd6d048648fa1f31f4447a584745f2`. No proposed typed fields in these docs allocate Rust types, API names, or wire formats.

**Observed:** current Security and RBAC/ABAC modules, existing owner package seams, legacy and current evaluator branches and bounded ABAC in specific pinned source. **Not observed:** production reachability or ingress/TLS configuration, authoritative route/alias inventory, factor assurance end to end, runtime policy revisions, release features, and actual durability/revocation barrier. Required deployment conditions are release gates, not claims that these paths are live, secure or complete. Tests and evidence fixtures are Not Run. No repo, code, YAML, or deployments were changed.

**Still unstarted in this lane:** the master lists further named docs under the currently absent access-control `docs/` hierarchy, including `SECURITY_INTEGRATION.md` (§67, pinned exact path returned 404), architecture/integration/model, migration, verification and readiness. This batch does not create a conditional `authorization/` crate or its contract. Remaining named files must be inventoried in the next design batches, reconciling overlap with the four owners above.


## Revision 211 source and approval update

The sources that were unavailable in Batch 001 have now been verified. The owner confirmed that no separately verified approved standalone Security contract is available. See [the source and ownership reconciliation](BATCH-118-REV211-RECONCILIATION.md). Historical source observations above remain unchanged.
