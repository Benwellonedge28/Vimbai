# Book backup policy, chains and verified custody

Design draft at `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`. Backup owns artifact coordination; Snapshots and component owners supply consistent view evidence, Security/key custody supplies authorization, storage/transport owners supply destination guarantees. This does not define the `.vbackup` wire format.

| Strategy | Required manifest scope | Recovery qualification |
| --- | --- | --- |
| Full | Required component inventory, exact consistent cut and all required coverage | Basis for full restore only after independent verification and authorized recovery key availability. |
| Incremental | Exact predecessor artifact/cut and complete change coverage to new cut | Requires compatible uninterrupted protected chain; no skipping missing middle artifacts. |
| Differential | Exact designated full base and complete designated-base-to-target coverage | Uses the declared full base; never infer a compatible substitute from time or name. |
| Historical | Earlier authenticated cut, explicit kind and retention | No overwrite of current history; same coverage checks as its declared kind. |
| Selective | Included components, exclusions and required dependencies | Scoped restore/import only. No claim of whole-Book recovery. |
| Collection | Separate Book boundaries, coverage and manifests plus collection completeness policy | No shared access grant or inferred common cut; a failed member cannot be reported individually verified. |

Schedule through runtime/integration owners under current policy, not through a duplicate scheduler. Stage source ciphertext for approved custody; verify source completeness before destination handoff. Record destination identity and independently check retained artifact identity and supported readback; ambiguity fences that destination publication identity until resolved. Eviction or rotation cannot delete a retained chain base or invalidate approved restore obligations. Avoid exposing private filenames or persisted keys outside approved custody. External storage can observe traffic/size metadata; ciphertext alone does not prove anonymization.

Track capture known, destination verified, and restoration tested separately. Set RPO/RTO by Book and deployment policy; use the last proven recoverable cut and measured restore-to-authorized-use elapsed time, not the last successful upload or timer event. Fail closed on changed custody or key evidence until requalified.

NotRun: full base + two increments restored to exact declared target; omit the middle increment, substitute a different Book's base, or simulate unknown destination publication. Each prevents verified recovery claims; preserve restricted attempt diagnostics and the last verified artifact.
