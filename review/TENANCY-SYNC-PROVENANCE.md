# Batch 1: Tenancy and Offline Sync documentation provenance

Pinned repository: Benwellonedge28/Vimbai, commit `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`. Successfully fetched both governing files by that ref. All five exact companion paths returned 404 under the same ref while the corresponding masters were accessible; compare/add only against that baseline, and recheck before a later merge. The documents are proposed, not implementation or production attestations.

| Exact path under `rust/crates/platform/` | Named master requirements | Preserved source features or evidence limitations |
| --- | --- | --- |
| `tenancy/docs/TENANT_CONTEXT.md` | Tenancy §§19 Tenant context, 20 Tenant boundaries, 21 Tenant isolation, 31 Offline tenancy, 48–50 documentation tree and required content | Organisation/membership and Book associations remain; `Organization` and `OrganizationMembership` persistent kinds are unchanged. No identity or Book authority is duplicated. |
| `tenancy/docs/ACCESS_RESOLUTION.md` | Tenancy §22 Access resolution, §§22.1–2 pipeline and mandatory correction, §§48–51 tree and specialisation | Ordinary `allows` legacy fallback and separate protected admission are observed in `tenancy/src/access.rs` (101–263); target §22.2 removes that fallback for organisation-owned Books without deleting independent membership. |
| `offline-sync/docs/OFFLINE_AUTHORITY.md` | Offline Sync §§55 Authority bindings, 56 Revocation, 57 Ledger integration; §§75, 77.3, 78 | Preserve disconnected and relay work modes within scope; do not claim remote revocation visibility, prior copy erasure or ledger finality. |
| `offline-sync/docs/PERSISTENCE.md` | Offline Sync §§4.1–2 conflict and atomicity findings, 53–53.1 Persistence and atomic acceptance, §§75, 77.3 | Existing push record/version/sequence/device/audit actions remain relevant; `offline-sync/src/sync.rs` (690–810) call order is not atomicity proof. Candidate contract distinguishes acceptance, coordination and unknown. |
| `offline-sync/docs/OPERATION_LIFECYCLE.md` | Offline Sync §§17–17.2 Synchronised operations / acceptance levels; §§75, 77.1 | Preserve shared entry push/pull, separate progress observations, and protected journal/ledger boundary; a Book sequence alone does not prove coverage. |

Governing blobs: `tenancy/TENANCY-DESIGN.md` = `82a73329fd2510a2934da1a953842cf802d21679`; `offline-sync/OFFLINE-SYNC-DESIGN.md` = `1a19056f38097a29e5c86b4d22fa8ab18c498550`. No Rust, manifests, tests, workflow execution, source changes or PR. Other master-listed companions are outside this first subset.
