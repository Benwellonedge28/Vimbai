# Classify original versus restated view

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-046-HUSTLE-MONTH-RECONCILIATION-HANDOFF.md) · [Source trace](../../BATCH-046-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [WORKFLOW-DESIGN.md](../../../rust/crates/domains/workflow/WORKFLOW-DESIGN.md)

**Typed input / prestate:** ReviewSeriesId, requested selection of Original or Current or Exact ID

**Decision / exact output:** Resolved single immutable revision and revision label

**Qualification and no-effect condition:** Unknown explicit revision returns not found; Current excludes draft if published view

**Legacy compatibility:** Preserve established query defaults and add explicit selection

## Acceptance cases

### B046-close-classify-original-versus-restated-view-01: operation-control

Supply the exact operation input on its clean scoped fixture. Independently assert stated output and gate, including no forbidden durable effect.

### B046-close-classify-original-versus-restated-view-02: legacy-profile

Run the same business facts through the pinned legacy carrier or profile. Check stated compatibility separately; record differences in qualification, preserve IDs and supported output without treating legacy success as equivalent.

### B046-close-classify-original-versus-restated-view-03: snapshot-edge

Run as known at the frozen owner cut and separately move only the decisive input past that cut or after its admitted revision. The original result must remain reproducible; late evidence acts only in an authorized successor.

### B046-close-classify-original-versus-restated-view-04: unknown-needed-fact

Remove the decisive owner input or proof while keeping other data and matching totals as applicable. Verify incomplete, explicit refusal or unknown; assert no fabricated zero, posting, settlement, byte custody or resolved exception.

### B046-close-classify-original-versus-restated-view-05: wrong-scope

Provide the same apparent value/identifier using a distinct valid Book or owner epoch and no verified mapping. Require scope isolation and no cross-Book effect or disclosure.

### B046-close-classify-original-versus-restated-view-06: stale-owner-state

Advance the authoritative record or control revision after reading the operation preconditions. A pinned historical read cannot drift; a write cannot apply using stale expected evidence.

### B046-close-classify-original-versus-restated-view-07: duplicate-or-interrupted

Replay an authorized read or repeat the original request after interrupting delivery, with identical digest for a mutation. Inspect presence/absence and exact delta independently; no duplicate effect or automatic new operation on uncertainty.

### B046-close-classify-original-versus-restated-view-08: typed-role-separation

Replace one decisive field with a same-looking value of the wrong currency, record type, date role or proof class specified by the operation. The outcome cannot treat the substitute as sufficient.

### B046-close-classify-original-versus-restated-view-09: independent-witness

Reproduce the proposed result from recorded immutable inputs and independent owner readback; for unavailable proof report Blocked. A green facade, self-produced expected result or skipped check cannot satisfy this case.
