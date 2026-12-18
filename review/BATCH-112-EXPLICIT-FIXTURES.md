# Batch 112 explicitly specified readiness cases

42 concrete cases newly specified; all NotRun. These scenarios are not runtime results. Runtime receipts must identify candidate digest, scoped artifact and owner effect identities, exact inputs, fixture and observed effects.

| Case | Contract | Expected evidence |
|---|---|---|
| B112-01-A | [Disclose narrow verified evidence to intended audience](../rust/crates/domains/security/src/access_evidence/export/disclosure.rs.md) | Eligible reviewer sees named revision and quorum without signed document or network policy. |
| B112-01-B | [Disclose narrow verified evidence to intended audience](../rust/crates/domains/security/src/access_evidence/export/disclosure.rs.md) | Wrong audience obtains neither full bundle nor protected summary. |
| B112-02-A | [Bound and scope exact archived evidence before export](../rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs.md) | Exact eligible archive returns original archived receipt at same revision. |
| B112-02-B | [Bound and scope exact archived evidence before export](../rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs.md) | Missing receipt or over-budget input yields no bundle result. |
| B112-03-A | [Keep assembly verification and disclosure distinct](../rust/crates/domains/security/src/access_evidence/export/mod.rs.md) | Assembly alone returns candidate evidence not verified decision. |
| B112-03-B | [Keep assembly verification and disclosure distinct](../rust/crates/domains/security/src/access_evidence/export/mod.rs.md) | Verified original scope still gives no current activation when presented as archived. |
| B112-04-A | [Use external trust anchor and expected scope](../rust/crates/domains/security/src/access_evidence/export/verification.rs.md) | Same-scope authentic historical approval verifies and remains historical. |
| B112-04-B | [Use external trust anchor and expected scope](../rust/crates/domains/security/src/access_evidence/export/verification.rs.md) | Authentic approval for different policy fails expected-scope check before summary use. |
| B112-05-A | [Checkpoint candidate requires complete journal walk](../rust/crates/domains/security/src/book_security/export_requirements.rs.md) | Complete valid synthetic walk produces minimal prefix candidate tied to Book. |
| B112-05-B | [Checkpoint candidate requires complete journal walk](../rust/crates/domains/security/src/book_security/export_requirements.rs.md) | Hex-looking head and incomplete covered count yields no checkpoint candidate. |
| B112-06-A | [Bind processing placement, output and disclosure independently](../rust/crates/domains/security/src/data_protection/export_policy.rs.md) | Eligible Verify in approved placement returns bounded, redacted evidence only. |
| B112-06-B | [Bind processing placement, output and disclosure independently](../rust/crates/domains/security/src/data_protection/export_policy.rs.md) | Allowed decrypt but output destination missing appropriate protection: no publishable artifact. |
| B112-07-A | [Keep scoped document identity distinct from capture](../rust/crates/platform/documents/src/lib.rs.md) | B1 reviewer resolves scoped artifact and original identity. |
| B112-07-B | [Keep scoped document identity distinct from capture](../rust/crates/platform/documents/src/lib.rs.md) | B2 cannot access B1 document by its ID. |
| B112-08-A | [Qualify original bytes and separate preview/OCR](../rust/crates/platform/documents/src/documents.rs.md) | Eligible image bytes/file digest qualify custody while placeholder remains unverified. |
| B112-08-B | [Qualify original bytes and separate preview/OCR](../rust/crates/platform/documents/src/documents.rs.md) | Supported extension without verified bytes cannot issue a qualified byte receipt. |
| B112-09-A | [Unify capture identity across views without assuming processing](../rust/crates/domains/multimodal/src/lib.rs.md) | Inbox and Tasks view resolve one authorized received capture. |
| B112-09-B | [Unify capture identity across views without assuming processing](../rust/crates/domains/multimodal/src/lib.rs.md) | Offline unavailable keeps state pending instead of reporting completion. |
| B112-10-A | [Bind human review to exact field and evidence revision](../rust/crates/domains/multimodal/src/capture.rs.md) | Confirm USD12.50 against scoped original field evidence, retain raw value and correction. |
| B112-10-B | [Bind human review to exact field and evidence revision](../rust/crates/domains/multimodal/src/capture.rs.md) | Stale revision fails and creates no second correction or financial event. |
| B112-11-A | [Separate upload and scoped entity attachment proof](../rust/apps/api-server/tests/document_http.rs.md) | Qualified B1 file links exactly once to B1 entity with receipt. |
| B112-11-B | [Separate upload and scoped entity attachment proof](../rust/apps/api-server/tests/document_http.rs.md) | Valid ingested media with no eligible entity remains deliberately unlinked. |
| B112-12-A | [Verify duplicate handling and historical deletion behavior](../rust/apps/api-server/tests/documents_http.rs.md) | Identical bytes in same scope yield one filed artifact and documented duplicate outcome. |
| B112-12-B | [Verify duplicate handling and historical deletion behavior](../rust/apps/api-server/tests/documents_http.rs.md) | Deleted image unavailable to download while limited authorized history remains. |
| B112-13-A | [Verify review-only capture separately from legacy organize behavior](../rust/apps/api-server/tests/multimodal_http.rs.md) | Confirmed exact input opens review state and independent captured identity only. |
| B112-13-B | [Verify review-only capture separately from legacy organize behavior](../rust/apps/api-server/tests/multimodal_http.rs.md) | Unread fixture remains pending; no journal and no implied extraction. |
| B112-14-A | [Classify sample results and exact validation without effects](../rust/crates/platform/integrations/src/graphql.rs.md) | Changing legacy filters may retain sample, but identified as LegacySample. |
| B112-14-B | [Classify sample results and exact validation without effects](../rust/crates/platform/integrations/src/graphql.rs.md) | Unknown qualified currency pair yields no conversion or mutation. |
| B112-15-A | [Do not advertise a provider connector from module presence](../rust/crates/platform/integrations/src/lib.rs.md) | GraphQL remains accessible under its documented projection interface. |
| B112-15-B | [Do not advertise a provider connector from module presence](../rust/crates/platform/integrations/src/lib.rs.md) | Unregistered provider import returns UnsupportedCapability without dispatch. |
| B112-16-A | [Separate active connection from actual provider evidence](../rust/crates/domains/banking/src/integration.rs.md) | Active legacy sync updates timestamp while coverage Pending. |
| B112-16-B | [Separate active connection from actual provider evidence](../rust/crates/domains/banking/src/integration.rs.md) | Disconnected connection remains historical and refuses a new sync. |
| B112-17-A | [Keep imported observations and statements incomplete when appropriate](../rust/crates/domains/banking/src/bank_feed.rs.md) | Same ID on two independent connections remains distinct; exact retry in original does not duplicate. |
| B112-17-B | [Keep imported observations and statements incomplete when appropriate](../rust/crates/domains/banking/src/bank_feed.rs.md) | Truncated synthetic statement under declared grammar yields Incomplete rather than verified zero rows. |
| B112-18-A | [Name directed quote path and calendar cut](../rust/crates/domains/banking/src/currency.rs.md) | Eligible direct rate suppresses inverse and cross candidates. |
| B112-18-B | [Name directed quote path and calendar cut](../rust/crates/domains/banking/src/currency.rs.md) | Where direct missing, explicit inverse/cross path qualifies only with complete quote lineage and matching cut. |
| B112-19-A | [Treat same-reference match as candidate not effect](../rust/crates/domains/banking/src/reconciliation.rs.md) | Same reference under wrong account remains advisory only. |
| B112-19-B | [Treat same-reference match as candidate not effect](../rust/crates/domains/banking/src/reconciliation.rs.md) | Empty reference is not auto-matched merely by equal amount. |
| B112-20-A | [Separate route coverage and actual provider qualification](../rust/apps/api-server/tests/bank_feed_http.rs.md) | Synthetic batch validates one distinct scoped result per fixture row. |
| B112-20-B | [Separate route coverage and actual provider qualification](../rust/apps/api-server/tests/bank_feed_http.rs.md) | Synthetic statement import never becomes provider-certified solely from test route success. |
| B112-21-A | [Distinguish projection from authoritative ledger effect](../rust/apps/api-server/tests/graphql_http.rs.md) | Selected fields render without a data mutation claim. |
| B112-21-B | [Distinguish projection from authoritative ledger effect](../rust/apps/api-server/tests/graphql_http.rs.md) | Balanced fixture lacking Ledger owner receipt is not Posted. |
