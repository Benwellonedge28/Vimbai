# Batch 018: implementation-slice interfaces

112 proposed logical interfaces. These are not existing Rust symbols, API routes, workflow definitions, or proof of qualification.

| Interface | Workstream | Owner boundary |
|---|---|---|
| [INV-MOVEMENT-STAGE](batch-018-interfaces/INV-MOVEMENT-STAGE.md) | Commerce | Inventory stages a nonauthoritative movement candidate |
| [INV-MOVEMENT-ADOPT](batch-018-interfaces/INV-MOVEMENT-ADOPT.md) | Commerce | Inventory commits movement and successor position |
| [INV-POSITION-READ](batch-018-interfaces/INV-POSITION-READ.md) | Commerce | Inventory returns exact quantity, observed coverage and revision |
| [INV-UNIT-RESOLVE](batch-018-interfaces/INV-UNIT-RESOLVE.md) | Commerce | Inventory receives normalized units from Common Units and Catalogue-owned descriptors |
| [INV-RETURN-PROPOSE](batch-018-interfaces/INV-RETURN-PROPOSE.md) | Commerce | Inventory returns bounded inverse movement candidate; finance owns any refund |
| [INV-COUNT-RECONCILE](batch-018-interfaces/INV-COUNT-RECONCILE.md) | Commerce | Inventory records observed discrepancy, separately from adjustment |
| [INV-VALUATION-HANDOFF](batch-018-interfaces/INV-VALUATION-HANDOFF.md) | Commerce | Costing supplies qualified valuation; Accounting recognizes separately |
| [AR-OBLIGATION-PROJECT](batch-018-interfaces/AR-OBLIGATION-PROJECT.md) | Commerce | Receivables writes projection; Invoicing retains invoice ownership and Ledger owns recognized balance |
| [AR-ALLOCATION-PROPOSE](batch-018-interfaces/AR-ALLOCATION-PROPOSE.md) | Commerce | Receivables stages match and unapplied residual |
| [AR-AGE-READ](batch-018-interfaces/AR-AGE-READ.md) | Commerce | Receivables returns exact groups and completeness |
| [AR-WRITEOFF-HANDOFF](batch-018-interfaces/AR-WRITEOFF-HANDOFF.md) | Commerce | Receivables produces request; Accounting and Ledger own financial commitment and receipt |
| [AR-ALLOWANCE-ESTIMATE](batch-018-interfaces/AR-ALLOWANCE-ESTIMATE.md) | Commerce | Canonical calculator estimates; Risk qualifies its assumptions, Accounting owns recognition |
| [AR-RECOVERY-MATCH](batch-018-interfaces/AR-RECOVERY-MATCH.md) | Commerce | Receivables returns matched or unresolved evidence; Ledger owns effect |
| [AP-INVOICE-REGISTER](batch-018-interfaces/AP-INVOICE-REGISTER.md) | Commerce | Payables stages obligation; Documents retains original |
| [AP-THREE-WAY-REVIEW](batch-018-interfaces/AP-THREE-WAY-REVIEW.md) | Commerce | Payables returns match or differences, each source remains authoritative |
| [AP-APPROVAL-REQUEST](batch-018-interfaces/AP-APPROVAL-REQUEST.md) | Commerce | Workflow receives immutable request; approval owner decides |
| [AP-SETTLEMENT-OBSERVE](batch-018-interfaces/AP-SETTLEMENT-OBSERVE.md) | Commerce | Payments owns observation, Payables matches, Ledger owns financial commitment |
| [AP-CREDIT-APPLY-PROPOSE](batch-018-interfaces/AP-CREDIT-APPLY-PROPOSE.md) | Commerce | Payables returns proposal and residual; Accounting owns recognition |
| [AP-DUE-POSITION-READ](batch-018-interfaces/AP-DUE-POSITION-READ.md) | Commerce | Payables returns due, overdue and unresolved per currency with coverage |
| [BOOK-PROFILE-REGISTER](batch-018-interfaces/BOOK-PROFILE-REGISTER.md) | Commerce | Books registers reviewed descriptor; access remains separately owned |
| [BOOK-PROFILE-RESOLVE](batch-018-interfaces/BOOK-PROFILE-RESOLVE.md) | Commerce | Books composes scoped capability evaluation; each underlying authority decides its dimension |
| [BOOK-PROFILE-INSTANTIATE](batch-018-interfaces/BOOK-PROFILE-INSTANTIATE.md) | Commerce | Books records staged or active status and owns final publication |
| [BOOK-PROFILE-UPGRADE](batch-018-interfaces/BOOK-PROFILE-UPGRADE.md) | Commerce | Books publishes qualified successor or retains previous active revision |
| [BOOK-HUSTLE-CONFIGURE](batch-018-interfaces/BOOK-HUSTLE-CONFIGURE.md) | Commerce | Books updates metadata; entitlement/accounting remain separate |
| [BOOK-PROFILE-EXPORT-READ](batch-018-interfaces/BOOK-PROFILE-EXPORT-READ.md) | Commerce | Books returns immutable descriptor and qualified component refs |
| [ACCOUNTING-INTENT-NORMALIZE](batch-018-interfaces/ACCOUNTING-INTENT-NORMALIZE.md) | Financial | Accounting returns an immutable normalized proposal with source lineage and rule version, never final posting |
| [ACCOUNTING-RULE-EVALUATE](batch-018-interfaces/ACCOUNTING-RULE-EVALUATE.md) | Financial | Accounting returns balanced exact per-currency legs with rationale; Catalogue and domain owners retain evidence |
| [ACCOUNTING-PERIOD-RESOLVE](batch-018-interfaces/ACCOUNTING-PERIOD-RESOLVE.md) | Financial | Accounting owns effective period mapping and closed/open evidence |
| [ACCOUNTING-CORRECTION-PREPARE](batch-018-interfaces/ACCOUNTING-CORRECTION-PREPARE.md) | Financial | Accounting returns linked reversal/replacement plan; Ledger owns new durable entries |
| [LEDGER-SERVICES-SUBMIT](batch-018-interfaces/LEDGER-SERVICES-SUBMIT.md) | Financial | Ledger Services returns owner-attributed disposition with receipt if committed; Ledger Core validates invariants and qualified storage commits |
| [LEDGER-SERVICES-STATUS](batch-018-interfaces/LEDGER-SERVICES-STATUS.md) | Financial | Ledger Services returns known terminal evidence, in-flight or explicit unknown; storage authority supplies durable receipt |
| [LEDGER-CORE-CONSTRAINTS](batch-018-interfaces/LEDGER-CORE-CONSTRAINTS.md) | Financial | Ledger Core returns no-effect conformance or specific violated invariant; no allocation or persistence authority transferred |
| [LEDGER-REPORTING-CUT](batch-018-interfaces/LEDGER-REPORTING-CUT.md) | Financial | Ledger Services returns immutable page of receipts, cut and completeness; Reporting consumes without rewriting source |
| [ACCOUNTING-RECOGNITION-STATUS](batch-018-interfaces/ACCOUNTING-RECOGNITION-STATUS.md) | Financial | Accounting returns Pending, Committed with linked owner evidence, Rejected, or Unknown |
| [ACCOUNTING-CHART-RESOLVE](batch-018-interfaces/ACCOUNTING-CHART-RESOLVE.md) | Financial | Accounting returns stable AccountId and validity range from that revision |
| [ACCOUNTING-RECLASSIFICATION-PLAN](batch-018-interfaces/ACCOUNTING-RECLASSIFICATION-PLAN.md) | Financial | Accounting returns linked reclassification candidate; writers advance only via normal posting rules |
| [ACCOUNTING-BATCH-COVERAGE](batch-018-interfaces/ACCOUNTING-BATCH-COVERAGE.md) | Financial | Accounting returns accepted, rejected or unresolved source IDs with receipt refs; no aggregation of unknowns to zero |
| [SOURCE-ENROLL](batch-018-interfaces/SOURCE-ENROLL.md) | Ingestion | Integrations publishes scoped connector binding and exact capabilities |
| [SOURCE-CONSENT](batch-018-interfaces/SOURCE-CONSENT.md) | Ingestion | Integrations records consent, Access Control decides eligibility |
| [SOURCE-REQUEST-SNAPSHOT](batch-018-interfaces/SOURCE-REQUEST-SNAPSHOT.md) | Ingestion | Ingestion gets owner-attested scoped read and consistency marker |
| [SOURCE-RECEIVE-CHUNK](batch-018-interfaces/SOURCE-RECEIVE-CHUNK.md) | Ingestion | Ingestion stages bounded chunk with private receipt |
| [SOURCE-MANIFEST-VERIFY](batch-018-interfaces/SOURCE-MANIFEST-VERIFY.md) | Ingestion | Ingestion reports completeness or named gap with provenance |
| [SOURCE-DRY-MAP](batch-018-interfaces/SOURCE-DRY-MAP.md) | Ingestion | Ingestion returns inert mapping with exact/converted/unsupported decisions; Common owns codecs |
| [SOURCE-QUARANTINE](batch-018-interfaces/SOURCE-QUARANTINE.md) | Ingestion | Ingestion isolates original evidence and emits case ref |
| [SOURCE-PUBLISH-STAGE](batch-018-interfaces/SOURCE-PUBLISH-STAGE.md) | Ingestion | Ingestion publishes data version, not journal entries |
| [SOURCE-BANK-OBSERVE](batch-018-interfaces/SOURCE-BANK-OBSERVE.md) | Ingestion | Banking records observed fact and provenance only |
| [SOURCE-RECONCILE-PROPOSE](batch-018-interfaces/SOURCE-RECONCILE-PROPOSE.md) | Ingestion | Reconciliation returns inert match candidate and unresolved differences |
| [SOURCE-RECONCILE-RESOLVE](batch-018-interfaces/SOURCE-RECONCILE-RESOLVE.md) | Ingestion | Reconciliation commits match outcome; Ledger separately owns posting |
| [DOC-CAPTURE-BEGIN](batch-018-interfaces/DOC-CAPTURE-BEGIN.md) | Ingestion | Documents returns private staging handle |
| [DOC-CAPTURE-APPEND](batch-018-interfaces/DOC-CAPTURE-APPEND.md) | Ingestion | Documents records private bounded extent |
| [DOC-CAPTURE-SEAL](batch-018-interfaces/DOC-CAPTURE-SEAL.md) | Ingestion | Documents seals verified original representation |
| [DOC-METADATA-BIND](batch-018-interfaces/DOC-METADATA-BIND.md) | Ingestion | Documents records metadata and qualified links |
| [DOC-EXTRACT-REQUEST](batch-018-interfaces/DOC-EXTRACT-REQUEST.md) | Ingestion | Extraction stages derived result; Documents owns original and linkage |
| [DOC-EXTRACT-REVIEW](batch-018-interfaces/DOC-EXTRACT-REVIEW.md) | Ingestion | Documents records new immutable review disposition |
| [DOC-ISSUE](batch-018-interfaces/DOC-ISSUE.md) | Ingestion | Documents issues immutable artifact; no accounting or ledger effect implied |
| [DOC-INSPECT](batch-018-interfaces/DOC-INSPECT.md) | Ingestion | Documents returns authorized original/derivative proof |
| [REPORT-DEFINE](batch-018-interfaces/REPORT-DEFINE.md) | Ingestion | Reporting owns immutable definition; source owners retain facts |
| [REPORT-PIN-CUT](batch-018-interfaces/REPORT-PIN-CUT.md) | Ingestion | Reporting obtains owner-attested frontier set |
| [REPORT-READ-FACTS](batch-018-interfaces/REPORT-READ-FACTS.md) | Ingestion | Domain owners return exact typed facts and provenance |
| [REPORT-PROJECT](batch-018-interfaces/REPORT-PROJECT.md) | Ingestion | Reporting derives private view with unknown and pending separate from recognized totals |
| [REPORT-PUBLISH](batch-018-interfaces/REPORT-PUBLISH.md) | Ingestion | Reporting publishes scoped receipt; external sending is separate |
| [REPORT-RESOLVE](batch-018-interfaces/REPORT-RESOLVE.md) | Ingestion | Reporting returns existing receipt or explicit unknown, expired or unavailable |
| [DURABLE-CLAIM](batch-018-interfaces/DURABLE-CLAIM.md) | Operations | Runtime scheduler issues durable ClaimId, fence and expiry |
| [CLAIM-RENEWAL](batch-018-interfaces/CLAIM-RENEWAL.md) | Operations | Scheduler owns new expiry and accepted revision |
| [WORK-CHECKPOINT](batch-018-interfaces/WORK-CHECKPOINT.md) | Operations | Runtime persists scoped checkpoint for one attempt |
| [WORK-OUTCOME](batch-018-interfaces/WORK-OUTCOME.md) | Operations | Runtime classifies run independently of domain effect owner |
| [CANCELLATION-FENCE](batch-018-interfaces/CANCELLATION-FENCE.md) | Operations | Runtime records accepted cancellation and observed stop separately |
| [QUARANTINE-REDRIVE](batch-018-interfaces/QUARANTINE-REDRIVE.md) | Operations | Runtime admits new attempt linked to prior disposition |
| [RELEASE-MANIFEST](batch-018-interfaces/RELEASE-MANIFEST.md) | Operations | Release authority owns immutable candidate manifest |
| [PROFILE-ADMISSION](batch-018-interfaces/PROFILE-ADMISSION.md) | Operations | Deployment owner admits scoped profile or lists missing gates |
| [INSTANCE-READINESS](batch-018-interfaces/INSTANCE-READINESS.md) | Operations | Deployment controller reports ready, not ready or unknown |
| [TRAFFIC-PROMOTION](batch-018-interfaces/TRAFFIC-PROMOTION.md) | Operations | Deployment authority changes routing and records target receipt |
| [ROLLOUT-ROLLBACK](batch-018-interfaces/ROLLOUT-ROLLBACK.md) | Operations | Deployment authority owns actual routing target |
| [BACKUP-CUT](batch-018-interfaces/BACKUP-CUT.md) | Operations | Storage attests stable cut; coordinator admits job |
| [BACKUP-SEAL](batch-018-interfaces/BACKUP-SEAL.md) | Operations | Custody owner seals immutable archive |
| [RESTORE-PREFLIGHT](batch-018-interfaces/RESTORE-PREFLIGHT.md) | Operations | Recovery issues isolated preflight decision |
| [RESTORE-STAGING](batch-018-interfaces/RESTORE-STAGING.md) | Operations | Storage returns scoped staging position and durable readback ref |
| [RESTORE-VERIFICATION](batch-018-interfaces/RESTORE-VERIFICATION.md) | Operations | Independent verifier issues bounded report, not publication approval |
| [RESTORE-PUBLICATION](batch-018-interfaces/RESTORE-PUBLICATION.md) | Operations | Target persistence owner atomically selects restored state and commits receipt |
| [CI-TRUST-PLAN](batch-018-interfaces/CI-TRUST-PLAN.md) | Operations | CI owner admits job scope, credentials and isolation |
| [CI-PROVENANCE](batch-018-interfaces/CI-PROVENANCE.md) | Operations | Build evidence owner issues immutable provenance |
| [CI-PROMOTION-CHECK](batch-018-interfaces/CI-PROMOTION-CHECK.md) | Operations | Release authority marks exact candidate eligible or blocked |
| [CI-RELEASE-PUBLISH](batch-018-interfaces/CI-RELEASE-PUBLISH.md) | Operations | Release owner records publication and exact artifact digest |
| [OBSERVATION-INTAKE](batch-018-interfaces/OBSERVATION-INTAKE.md) | Operations | Telemetry intake validates observation; original owner retains underlying facts |
| [DIAGNOSTIC-PROJECTION](batch-018-interfaces/DIAGNOSTIC-PROJECTION.md) | Operations | Diagnostic owner returns minimal safe projection |
| [RELEASE-EVIDENCE-READ](batch-018-interfaces/RELEASE-EVIDENCE-READ.md) | Operations | Evidence custodian returns retained status and permitted refs |
| [ALERT-DISPOSITION](batch-018-interfaces/ALERT-DISPOSITION.md) | Operations | Observability records alert state; notifier owns delivery |
| [TENANT-RESOLVE](batch-018-interfaces/TENANT-RESOLVE.md) | Governance | Tenancy resolves exact scope; Access Control provides membership evidence |
| [TENANT-PROVISION](batch-018-interfaces/TENANT-PROVISION.md) | Governance | Tenancy owns identity and lifecycle receipt |
| [TENANT-SUSPEND](batch-018-interfaces/TENANT-SUSPEND.md) | Governance | Tenancy publishes suspension and epoch fence |
| [TENANT-RESUME](batch-018-interfaces/TENANT-RESUME.md) | Governance | Tenancy owns resume; service owners qualify dependencies independently |
| [BOOK-SCOPE-RESOLVE](batch-018-interfaces/BOOK-SCOPE-RESOLVE.md) | Governance | Books resolves Book; Access Control adds current grant proof |
| [MEMBERSHIP-PROPOSE](batch-018-interfaces/MEMBERSHIP-PROPOSE.md) | Governance | Access Control persists pending proposal |
| [MEMBERSHIP-ACTIVATE](batch-018-interfaces/MEMBERSHIP-ACTIVATE.md) | Governance | Access Control atomically consumes qualifying approvals and activates |
| [MEMBERSHIP-REVOKE](batch-018-interfaces/MEMBERSHIP-REVOKE.md) | Governance | Access Control publishes receipt and future-use fence |
| [ROLE-VERSION-PUBLISH](batch-018-interfaces/ROLE-VERSION-PUBLISH.md) | Governance | Access Control activates immutable role version |
| [DELEGATED-GRANT-ISSUE](batch-018-interfaces/DELEGATED-GRANT-ISSUE.md) | Governance | Access Control issues linked child grant |
| [EFFECTIVE-GRANTS-READ](batch-018-interfaces/EFFECTIVE-GRANTS-READ.md) | Governance | Access Control returns authorized snapshot |
| [ATTRIBUTE-ATTEST](batch-018-interfaces/ATTRIBUTE-ATTEST.md) | Governance | Admitted attribute authority issues fact; Security evaluates relevance |
| [POLICY-VALIDATE](batch-018-interfaces/POLICY-VALIDATE.md) | Governance | Security issues digest and conformance output, no activation |
| [POLICY-ACTIVATE](batch-018-interfaces/POLICY-ACTIVATE.md) | Governance | Security publishes new policy generation |
| [AUTHORIZE-ACTION](batch-018-interfaces/AUTHORIZE-ACTION.md) | Governance | Security returns bound decision with evidence generations; no effect |
| [AUTHORIZE-PROJECTION](batch-018-interfaces/AUTHORIZE-PROJECTION.md) | Governance | Security defines projection; query owner executes it |
| [PUBLISH-PROTECTED-EFFECT](batch-018-interfaces/PUBLISH-PROTECTED-EFFECT.md) | Governance | Business writer owns durable outcome under policy guard |
| [RESOLVE-PROTECTED-RECEIPT](batch-018-interfaces/RESOLVE-PROTECTED-RECEIPT.md) | Governance | Original effect owner returns scoped receipt view |
| [PRIVACY-REQUEST-INTAKE](batch-018-interfaces/PRIVACY-REQUEST-INTAKE.md) | Governance | Privacy workflow records request and intake receipt |
| [PRIVACY-COPY-INVENTORY](batch-018-interfaces/PRIVACY-COPY-INVENTORY.md) | Governance | Privacy workflow aggregates custody-owner attestations |
| [RETENTION-HOLD-PLACE](batch-018-interfaces/RETENTION-HOLD-PLACE.md) | Governance | Retention authority records hold and disposition fence |
| [ERASURE-VISIBILITY-FENCE](batch-018-interfaces/ERASURE-VISIBILITY-FENCE.md) | Governance | Data owner records suppression; Privacy tracks coverage |
| [PHYSICAL-DISPOSAL-AUTHORIZE](batch-018-interfaces/PHYSICAL-DISPOSAL-AUTHORIZE.md) | Governance | Retention authority issues scoped single-use claim; custodian owns effect |
| [ERASURE-EVIDENCE-RESOLVE](batch-018-interfaces/ERASURE-EVIDENCE-RESOLVE.md) | Governance | Privacy classifies each copy VerifiedRemoved, Held or Unverified |
| [PRIVACY-DISCLOSURE-RELEASE](batch-018-interfaces/PRIVACY-DISCLOSURE-RELEASE.md) | Governance | Disclosure owner publishes scoped receipt; underlying data stays with owners |
