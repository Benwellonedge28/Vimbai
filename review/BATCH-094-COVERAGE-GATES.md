# Batch 094 coverage qualification contracts

Design only; runtime NotRun. These gates distinguish path existence from substantive review and implementation qualification.

| Gate | Inputs | Decision | Failure condition |
|---|---|---|---|
| Complete pinned tree | Repository Commit Prefix Total Pages | Require exact unique page coverage and matching pin before counting verified membership | A failed/stale page leaves range unverified, never missing |
| Canonical companion rule | RustPath ArchivePath Owner | Only count exact path plus .md in mechanical matched metric | Unverified alias remains review-only |
| Documented alias qualification | VerifiedRustPath CandidateDoc ExactSourceRef | Record explicit owner-approved mapping as separate covered class | Basename or neighboring crate is not proof |
| Proposed source | ProposedPath PlannedOwner Dependencies | Label planned path, excluded from present-source denominator | No unverified implementation claims |
| Conflicting companion | ExactPath DistinctRevisions IncompatibleClauses OwnerDecision | Preserve both and record controlling clause only on explicit reconciliation | Newest timestamp cannot decide from chronology alone |
| Coverage gap | VerifiedRustPath NoCanonicalDoc | Prioritize writing and source inspection via exact path | Do not claim no design exists; alternate docs may cover behavior |
| Generated target scope | BuildInclusion Inventory GeneratorSource | Document actual inclusion and generator contract separately | Do not exclude from Safe Rust based on filename or ignore rule |
| Typed checklist depth | Companion Inputs Outputs Owner Effects Legacy Fixtures | Require explicit review evidence separately from existence | Path match cannot mean production-ready |
| Legacy baseline preservation | PinnedExistingBehavior Fixture ProposedClause ApprovedDisposition | Preserve legacy unless approved versioned compatibility and data treatment exist | Missing evidence blocks destructive replacement |
| Fail-safe evidence tiers | CandidateDigest TestId RequiredRunReceipt | Mark NotRun, Blocked, Failed or Pass against that candidate | Static lints and skipped work cannot stand in for runtime |
| Scope and file exclusions | SelectedRustTree RootManifest SupportedBuildFeatures Justification | Report audit boundary and disclose excluded namespaces separately | Do not call source-path audit repository-wide semantic coverage |
| Required gap regression | PreviousInventory AfterPatch ChangedPaths RemainingMissing | Recompute path status and show exact added companion or unresolved exception | No dummy one-line file solely to improve coverage metric |
