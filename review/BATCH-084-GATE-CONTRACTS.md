# Batch 084 implementation gate contracts

Design only. All runtime evidence NotRun. These 39 gates supplement, not replace, the previous operation contracts.

| Gate | Typed inputs | Required result | Rejection or no-effect condition |
|---|---|---|---|
| G01 Baseline identity | Repository FullCommit ArchiveSHA TargetCommit | Bind work package to exact Vimbai source and verified ZIP; changed base requires reconciliation | Branch label or filename cannot qualify |
| G02 Changed per-file mapping | ChangedRustPaths CompanionPaths RequirementIds | Require one unique .rs.md companion per touched Rust file including tests examples benches and build scripts | Missing file or orphan mapping blocks handoff |
| G03 Source proof class | Path GitBlobOid VerifiedScope | Distinguish found source from proposed path and archived-only doc | Cannot report entire file verified when only identity or excerpt checked |
| G04 Safe Rust through feature matrix | Workspace Features CompilationUnits LintEvidence | Verify first-party safe code on supported units; separately record dependency trust | One default build insufficient |
| G05 Legacy feature row | SourceRoute ExistingFixture NewTarget CompatibilityDisposition | Preserve comparable observed behavior or explicitly approved versioned change | Removing baseline row cannot create parity |
| G06 Stable legacy ID mapping | RawId SourceDigest TargetId Owner | Prove one-to-one mapping and preserve alias/history | Collision stops migration without merge by name |
| G07 Verified cutover input | CandidateDigest SchemaRange CoverageReceipt | Allow switch only for exact qualified scope and data representation | Do not accept category-level document completion as proof |
| G08 Scope-specific claim | WorkPackage MandatoryGates IndependentEvidence Decision | Report design handoff separately from implementation and production | Any missing mandatory evidence blocks readiness |
| G09 Operation identity bind | BookId CommandKind RequestId CanonicalDigest | Use stable operation identity for exact replay across approved paths | Changed payload conflicts; unknown effects never replay with fresh key |
| G10 Retained owner boundaries | ScenarioIntent OwnerEvidenceRefs OwnerCapability | Mutate only under responsible owner and current scope | Front-end, automation and reporting cannot assume posting authority |
| G11 Dependency integrity | GateId PrerequisiteIds Wave | Order DAG; no dependent release before prerequisites pass | Missing dependency or cycle blocks affected work |
| G12 Protected period fence | CommitIntent EffectivePeriod FenceRev | Prove owner checked open period under same authoritative commit ordering | UI time selection not sufficient |
| G13 Idempotency reopen | OriginalOperationId PriorReceipt CurrentPeriod | Return prior receipt when authorized without a new effect even after period closes | New posting into closed period rejects |
| G14 Hustle offline admission | Book Device OperationId ExactAmount LocalStoreCapability | Store provisional USD12.34 as exact 1234 cents atomically | Unavailable local store cannot imply durable capture |
| G15 Hustle cold restart | OpaqueBookId LocalReceipt OperationId AppRestart | Recover original Book and provisional capture with identical cents | Restart cannot turn provisional record into posted |
| G16 Hustle reconnect | OriginalOperationId CanonicalDigest CurrentGrant | Resolve prior sync identity without duplicate revenue or inventory effect | Revoked authority quarantines draft; no state inflation |
| G17 Transport ACK boundary | SyncAck JournalReceipt OptionalPolicyDecision | Show synced versus posted separately | ACK or time elapsed never proves financial commitment |
| G18 Downstream split ledger trace | Receipt GrossExactMoney EffectsJournalIds | Qualify owner-approved exact effect allocation and authorized scope independently | Numerical equality alone not provenance |
| G19 Noncustodial attestation | AuthorizedEffects ConnectorTrace CashObservationRefs | Require no outbound fund initiation or connector mutation from evidence-only actions | Any unauthorized transfer command blocks qualification |
| G20 Evidence strength | CaseId CandidateDigest Oracle RunReceipt | Pass only when exact observed outcome and no-effect oracle match | NotRun Blocked and Failed remain distinct |
| G21 CI skipped branch | MandatoryTestRunner EnvironmentDependency ActualExecutionEvidence | Record skipped dependency-backed cases as Blocked or NotRun | Green aggregate status cannot qualify |
| G22 Locked artifact promotion | SourceCommit DependencyLock ArtifactDigest VerifiedCI | Promote exact immutable tested artifact and retain qualification identity | Same tag or later re-build needs its own evidence |
| G23 Same candidate rollback | ReleaseId SchemaRange OldReaderDigest RestoreReceipt WriterFence | Restore application only if compatible with durable recorded data | Do not rewind journal through image rollback |
| G24 Isolated restore qualification | ArchiveCiphertextDigest Manifest RestoredCut IntegrityWitness | Prove archive bytes and an actual independent restore | Backup metadata alone not assurance |
| G25 Shared scope export test | BookId RecipientScope AllowList ArchivedArtifact | Exclude restricted rows and collateral references including thumbnails | Do not grant export solely from report read |
| G26 Dual-reader preservation | OldReaderFixture CurrentReader SignedCut | Show retained IDs and historical values across migration with same cut | Partial result or altered money prevents cutover |
| G27 Cross-owner observation | DraftStatus FinancialReceipt PhysicalEvidence | Keep advisory, accounting and operational outcomes independently qualified | No inference from dashboard labels |
| G28 Owner feature readiness | Domain BaselineFeatureMap VerifiedOwnerDecision OpenExceptions | Classify supported, proposed, and rejected/blocked per exact capability | Unverified umbrella design does not imply implemented scope |
| G29 Batch count integrity | ArchivePaths ParsedOperationEntrySet CaseVariantIDs | Count operation records separately from derived variants and archived files | Do not claim filename count as implemented or unique authored features |
| G30 Archive path safety | EntryName UnicodeNormalization CollisionSet | Reject absolute or escaping path and exact collisions | No overwrite on extraction |
| G31 Archive predecessor continuity | BaseHash PreviousBody NewBody ApprovedChangeSet | Retain all old paths and original contents except explicitly reviewed changes | Silent deletion or unrelated edit blocks bundle |
| G32 Targeted archive link repair | BrokenRelativeSpan ExactVerifiedCompanion OriginalLabel | Change only hyperlink destination; preserve link text and prose | Missing trustworthy match leaves documented unresolved link |
| G33 Repository link distinction | ArchivePath RepoPath Commit Oid | Use archive companion for offline reading and separate pin/source inventory | Absence of Rust bytes in Markdown ZIP is not absence in repository |
| G34 Proof expiry | EvidenceCandidate PreviousCut LatestChangeImpact | Require rerun when changed inputs invalidate proof | Older Pass cannot be copied forward blindly |
| G35 Readiness hold reason | GateId ExactMissingArtifact Owner NextAction | Return actionable blocker and earliest possible next step | Do not hallucinate a test result to clear the queue |
| G36 Target schema migration | MigrationPlan Canary DataDigest ArtifactCompatRange | Expand before dependent writers; verify one-way irreversible step separately | Incompatible data cannot use blind old-writer fallback |
| G37 Document replacement review | MasterPath OriginalRequirements NewBody TraceMap | Map every original requirement to unchanged or explicit new location | Loss of original feature blocks replacement |
| G38 Implementation packet completeness | Owner Task Files Inputs Outputs GoldenFixture NextWave | Use section with exact changed files, no-effect rules and release dependency | Do not call packet ready if owners or inputs are unassigned |
| G39 Definition-of-done record | WorkPacket RequiredCaseIDs Scope DecisionRev | Distinguish authored reviewed implemented exercised and release-approved | A contract being present is only draft/design evidence |