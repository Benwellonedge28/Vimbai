# Replay uncommitted qualified operation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-046-HUSTLE-MONTH-RECONCILIATION-HANDOFF.md) · [Source trace](../../BATCH-046-SOURCE-TRACE.md).

**Scope and design owners:** [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) · [DATABASE-DESIGN.md](../../../rust/crates/adapters/database/DATABASE-DESIGN.md) · [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md)

**Typed input / prestate:** AuthorizedNewDeviceGeneration OriginalOpId OriginalDigest NoPriorCommitProof

**Decision / exact output:** Owner receipt or Indeterminate

**Qualification and no-effect condition:** Authority rechecks scope and atomically records dedupe with effect

**Legacy compatibility:** Do not change payload to fit new schema silently

## Acceptance cases

### B046-restore-replay-uncommitted-qualified-operation-01: operation-control

Supply the exact operation input on its clean scoped fixture. Independently assert stated output and gate, including no forbidden durable effect.

### B046-restore-replay-uncommitted-qualified-operation-02: legacy-profile

Run the same business facts through the pinned legacy carrier or profile. Check stated compatibility separately; record differences in qualification, preserve IDs and supported output without treating legacy success as equivalent.

### B046-restore-replay-uncommitted-qualified-operation-03: snapshot-edge

Run as known at the frozen owner cut and separately move only the decisive input past that cut or after its admitted revision. The original result must remain reproducible; late evidence acts only in an authorized successor.

### B046-restore-replay-uncommitted-qualified-operation-04: unknown-needed-fact

Remove the decisive owner input or proof while keeping other data and matching totals as applicable. Verify incomplete, explicit refusal or unknown; assert no fabricated zero, posting, settlement, byte custody or resolved exception.

### B046-restore-replay-uncommitted-qualified-operation-05: wrong-scope

Provide the same apparent value/identifier using a distinct valid Book or owner epoch and no verified mapping. Require scope isolation and no cross-Book effect or disclosure.

### B046-restore-replay-uncommitted-qualified-operation-06: stale-owner-state

Advance the authoritative record or control revision after reading the operation preconditions. A pinned historical read cannot drift; a write cannot apply using stale expected evidence.

### B046-restore-replay-uncommitted-qualified-operation-07: duplicate-or-interrupted

Replay an authorized read or repeat the original request after interrupting delivery, with identical digest for a mutation. Inspect presence/absence and exact delta independently; no duplicate effect or automatic new operation on uncertainty.

### B046-restore-replay-uncommitted-qualified-operation-08: typed-role-separation

Replace one decisive field with a same-looking value of the wrong currency, record type, date role or proof class specified by the operation. The outcome cannot treat the substitute as sufficient.

### B046-restore-replay-uncommitted-qualified-operation-09: independent-witness

Reproduce the proposed result from recorded immutable inputs and independent owner readback; for unavailable proof report Blocked. A green facade, self-produced expected result or skipped check cannot satisfy this case.
