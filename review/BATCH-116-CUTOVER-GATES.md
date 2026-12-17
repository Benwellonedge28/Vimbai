# Proposed Vimbai TRUST cutover gates

These 15 gates are this batch's executable acceptance specification, not a transcription of the original Revision 205 gates. The originals must still be reconciled. All runtime cases are NotRun. Use synthetic identities and isolated stores. Evaluate every applicable gate against the same immutable candidate, scope and version. A denied operation may emit an independently authorized denial audit; it must not emit a successful effect receipt.

| ID | Setup and action | Required evidence / stop condition |
|---|---|---|
| G01 | Track an original clause with no candidate mapping, and a relocated unchanged clause. | First blocks equivalence; second passes only with source/candidate anchors and exact comparison. A mapped heading alone is insufficient. |
| G02 | Associated Book B at generation 4, active organisation member and current scope. Compare to same-display-name B2. | Only B is visible/routable. Tenant and Book stable IDs and generation must match; no hint about B2. |
| G03 | Attached B, inactive organisation membership and active direct membership; replay old generation after a migration. | Deny both paths without fallback. An independently valid unattached direct case must continue to work. |
| G04 | Submit protected detach through direct, batch, offline replay and migration routes. | Reject each before writes; association, indexes, successful audit/receipt counters and grants unchanged. Preserve legacy history without opening protected routing. |
| G05 | Transfer business to a separate liable entity. | Distinct Book ID; explicit approval and successor lineage only. Original association and grant history stay intact; no implied inherited access or silent balance move. |
| G06 | Same input through legacy simulation and admitted production route; attempt compatibility alias without qualified route. | Preserve compatibility response as compatibility only. Production requires its own admitted route and scoped authoritative evidence; alias cannot supply it. No protected dispatch on a simulation-only result. |
| G07 | Remove Security governing source/owner approval or feed conflicting policy revisions. | Block qualification. Record owner, exact clause map, pin and adopted revision before any positive protected admission. |
| G08 | Prepare delegated journal; revoke a reviewer before barrier; repeat with revocation after successful effect. | First has no journal/quota effect or success receipt. Second has one historically committed effect; current permission separately governs disclosure. |
| G09 | Lose response after durability, replay with identical original operation, then with changed payload. | Resolve original receipt from durable owner state; identical replay produces no duplicate effect, changed payload conflicts. An unknown result without owner confirmation remains unknown, not aborted. |
| G10 | Present restored receipt or mismatched Book, scope or effect digest. | Reject confirmation for this attempt; retain original historical evidence separately. Confirm only against matching owner and durable effect records. |
| G11 | Migrate multiple aliases and eligible proofs for one domain subject, then an ambiguous duplicate identity or unknown issuer. | Preserve complete scoped aliases/history and documented selection/ties; ambiguity or incomplete inventory quarantines target and stops activation, never merges by display name. |
| G12 | Migrate platform account and device/session generations with a revoked session; run abort and recovery. | Stable account IDs; revocation and session generation never rewind. Restored session is not fresh authentication. Authority remains separate from economic identity and membership. |
| G13 | Same-entity Book migration with a missing old revision, unsupported record, or last-moment source write. | Block activation until exact scoped inventory and final fenced cut match. Legacy Book path remains active; no silent Hustle conversion or grants restored from history. |
| G14 | Validate new crate/provider edge under two target/feature profiles or different lock digests. | Receipt binds commit, lock digest, exact edge, target/features, owner/purpose and decision revision. Missing/stale approval, reverse/cyclic edge or provider fallback blocks release. |
| G15 | Rehearse switch, including failure before activation, first new target write, and failed subsequent rollback. | One qualified writer per scope and generation. Before activation preserve source; after target writes, refuse blind rewind and require verified forward/compensating recovery. Publish evidence without marking unrun profiles green. |


## Batch 117 implementation handoff

See the [Batch 117 implementation handoff](BATCH-117-IMPLEMENTATION-HANDOFF.md) for paired positive and negative fixtures and CI evidence. No result is certified by this cross-reference.
