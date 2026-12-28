# Documents: `src/documents`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

What the application does with a document, from arriving to being kept or destroyed. Content, numbering, rendering and storage belong to `platform/documents`; reading images to `domains/multimodal`. The master's section 62 lists the document families. They are data, not an enum.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `document_operation.rs` | An act on one document or several. |
| `document_context.rs` | The Book, the reader's rights and how private the document is. |
| `document_reference.rs` | Id and exact version. |
| `ingestion/create_document.rs` | Made in Vimbai. |
| `ingestion/import_document.rs` | Uploaded as a file. |
| `ingestion/receive_document.rs` | Sent by someone else. |
| `ingestion/scan_document.rs` | Photographed or scanned. |
| `ingestion/multimodal_ingestion.rs` | A voice note, message or picture that describes something. |
| `ingestion/bulk_ingestion.rs` | Many at once, as a batch. |
| `preparation/template_binding.rs` | The template revision used. |
| `preparation/field_binding.rs` | Values filled in, and where each came from. |
| `preparation/numbering_binding.rs` | The next number, given at issue. |
| `preparation/rendering_binding.rs` | The finished page or file. |
| `preparation/language_binding.rs` | The reader's language. Figures and dates keep their meaning. |
| `processing/classification_binding.rs` | What kind it seems to be, and how sure that is. |
| `processing/extraction_binding.rs` | Figures read from it, each with its place on the page and its certainty. |
| `processing/validation_binding.rs` | Whether it holds what its kind needs. |
| `processing/duplicate_detection_binding.rs` | The same file, or the same document photographed twice. |
| `processing/domain_resolution.rs` | Which part should handle it. |
| `processing/document_matching.rs` | The order, delivery or payment it belongs with. |
| `approval/review_coordination.rs` | A person checks it. |
| `approval/authorization_binding.rs` | Whether this person may approve it. |
| `approval/signature_binding.rs` | Sign one exact version. |
| `approval/rejection_coordination.rs` | Refuse, with a reason, and tell the sender. |
| `approval/approval_completion.rs` | Every approval needed is present for this version. |
| `financial_effect/financial_effect_resolution.rs` | Whether it has an effect on the accounts: none, later or now. |
| `financial_effect/recognition_binding.rs` | Ask Accounting for the treatment. |
| `financial_effect/commitment_linkage.rs` | Join document and entry, both ways. |
| `financial_effect/financial_reconciliation.rs` | Document amount against posted amount. |
| `distribution/document_delivery_binding.rs` | Send by email, message or portal. |
| `distribution/document_exchange.rs` | Swap structured documents with an outside party, through Integrations. |
| `distribution/receipt_binding.rs` | Proof that it arrived, or was opened. These are different facts. |
| `distribution/delivery_recovery.rs` | Try again without sending twice, where the channel can tell. |
| `lifecycle/revision_coordination.rs` | A new version. Earlier ones stay. |
| `lifecycle/supersession_binding.rs` | This one replaces that one. |
| `lifecycle/retention_binding.rs` | How long it must be kept. |
| `lifecycle/archive_binding.rs` | Move out of daily use, still readable. |
| `lifecycle/legal_hold_binding.rs` | Must not be destroyed, whatever retention says. |
| `relationships/source_document_link.rs` | Made from that document. |
| `relationships/operation_document_link.rs` | Used by or produced by this operation. |
| `relationships/ledger_evidence_link.rs` | Supports this entry. |
| `relationships/related_document_binding.rs` | Any other relation, by name. |
| `verification/authenticity_binding.rs` | Whether it really comes from whom it says. |
| `verification/integrity_binding.rs` | Whether it changed since it was stored. |
| `verification/signature_verification.rs` | Whether a signature is valid for this version. |
| `verification/documentary_evidence.rs` | The three answers above together. None is guessed from another. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `financial_effect/posting_coordination.rs` | [`src/financial/ledger/posting_coordination.rs`](../financial/ledger/mod.rs.md) |

## Rules

- The kind of document never decides that something is posted. A quotation, a draft or an unsigned agreement posts nothing (APP-073).
- Figures read from a picture are suggestions until a person or an approved rule accepts them (APP-058). `suggested_entry` in `capture.rs` already works this way.
- Accepting a reading records what was read and what was accepted. The difference helps correct the reader.
- Legal hold beats retention. Destroying needs both to allow it.
- A new family of document is a new record in Documents. No Rust changes (APP-044).

## Errors

`UnreadableDocument`, `PossibleDuplicate(existing)`, `ApprovalStale`, `OnLegalHold`, `KindUncertain`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| DOC-01 | Receipt photographed twice, at two angles | Second held as a possible duplicate |
| DOC-02 | Reader sees 1,000.00, paper says 100.00 | Nothing posted until accepted; both kept |
| DOC-03 | Retention over, legal hold on | `OnLegalHold` |
| DOC-04 | Version changed after approval | `ApprovalStale` |
| DOC-05 | New family added as data | Can be captured, approved and filed |
