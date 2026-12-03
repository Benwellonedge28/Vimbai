

# Sync v2 replay outcome and cursor state

D2 for provider, API and restore integration. The pure cursor page-shape check below is D4. Reference revision is 0801fdb6807c99f985a6a8ace878cf9de42345c6. This contract extends [sync v2](protocol-v2.md) and [the store contract](store-contract.md). [SQL additions](replay-and-cursor-ddl.md) extend the Batch 390 specimen.

## Durable replay

Persist a v2 entry's resulting claim revision (absent for append), its stale-nonfinancial-replacement boolean and its immutable fingerprint as part of the same atomic mutation that stores the entry, advances the Book and retains the batch response. Join outcome to the qualified generation and entry sequence. The outcome may refer only to a v2 entry. Exactly one outcome per v2 entry is an application and activation invariant. Legacy entries carry no invented v2 outcome. Because the Batch 390 specimen calls for a guarded historical replay branch, this contract treats a legacy row with missing immutable replay evidence as a reconciliation refusal. It never returns already_committed on ID equality alone.

The live authorized batch lookup key is deployment, Book, actor, device and batch ID. Storage uses the selected generation only after continuity is established. When copying history to a replacement generation, stage the complete current replay window alongside original scopes, IDs, fingerprint, sequence assignments and exact original receipt bytes. Do not alter historic disposition or high-water. Preserve a repeated entry's resulting revision and flag. A fresh batch repeating the same authorized v2 entry emits already_committed and the original result. Same-batch replay returns the original receipt. A mismatched digest or authority stops the whole request.

Receipt proof is historical business evidence and survives cursor expiry and device revocation. Current authorization is checked before every lookup/projection. Keep all receipt and entry outcomes until a separately approved finite replay horizon, with qualified restore and re-enrollment, exists. A missing receipt is definitive only on an authoritative writer with proven continuity, under the current fenced scope. A stale backup or replica miss does not authorize a second effect.

## Cursor lease

Select an opaque uniform handle using the approved entropy provider. Use 32 random bytes encoded as unpadded base64url. Require canonical encoding on read. Store SHA-256 of the bytes in a lease registry. No raw handle in logs or exports. Do not reuse an existing digest for a new lease. Lease namespace binds deployment, Book, actor, target device, contract version, generation, authority revision, immutable high-water and prior page end. Store issue and expiry using server-time integer seconds. The deployment policy owns the lease lifetime and capacity. Clamp expiry to verified authority evidence. A pruned or expired lease cannot authorize a new operation. Persistent receipts do not depend on any lease row.

Before reading a continuation, independently verify scope and device authorization. Compare all bound identities and generation/revisions against the current consistent snapshot. A mismatch in actor, device or Book is denied without revealing cursor existence. An authorized request encountering expired state or superseded generation gets cursor_expired and restarts from its durable applied sequence. Expiry is exclusive: now >= expiry is expired. Require consistent trusted time or refuse retained cursors. Successful continuation is a read and does not consume the parent handle, so a lost page can be retried within its validity window. A new continuation carries a strictly later prior page end and the original high-water. Its expiry does not exceed the parent expiry. Do not issue a continuation for the final page.

## D4 pure page-shape validator

Proposed logical signature: validate_page_shape(prior: Seq, high: Seq, limit: NonZeroUsize, rows: &[Seq]) -> Result<PageShape, PageShapeError>. Inputs are already parsed through the strict sequence codec. The adapter queries at most limit+1 rows and supplies the sentinel row if present. The validator consumes sequence values only. It performs no I/O, decoding, authorization, filtering, allocation or cursor construction.

1. Check prior <= high. Otherwise return PriorBeyondHighWater.
2. Compute limit+1 with checked arithmetic. If it overflows, return LimitOverflow. If rows exceeds that length, return TooManyRows.
3. Traverse every row, including sentinel, with expected = checked successor of previous, starting at prior. If row is above high, return RowBeyondHighWater. If checked successor fails or row differs from expected, return Discontinuous. Any row at zero therefore fails.
4. If there is no sentinel and last row (or prior for empty) differs from high, return MissingTail. Otherwise return page_end (last of the first limit rows, or prior for empty) and has_more (exactly rows.len() > limit).
5. Project only the first limit rows. Page end is the last sequence eligible for committed local application, and the Flutter database determines its durable watermark after committing those rows.

Apply these error checks in order. Cost is linear in bounded rows and constant additional space. On validation failure the caller emits no page or cursor. With maximum sequence, an empty page where prior equals high is valid. There is no schema migration to introduce the pure validator. See [vectors](replay-and-cursor-vectors.json) for both valid and invalid inputs. Provider calling behavior and conformance remain D2.

## Restore and generation continuity

Verify exact scoped source counts and digests across entries, batches, outcomes, device and authority revisions independently of export page size. A shadow generation remains inaccessible. Invalidate cursors at publication and require current authorization on the new writer. Restore may serve protected mutation and replay only after proving no acknowledged history or evidence was lost. Compare against durable external recovery evidence or a known authoritative source fence. If a backup is behind or uncertain, keep writes disabled and reconcile against the verified source before publication. Do not renumber history, invent receipts or blindly resend outboxes. An old key or lease token cannot re-establish access on restored authority.

Provider integration needs scoped DDL, retention ownership, recovery checkpoint evidence, source quiescence/replication fencing and real SQLite/PostgreSQL tests. This document specifies facts to preserve, with no production readiness claim.
