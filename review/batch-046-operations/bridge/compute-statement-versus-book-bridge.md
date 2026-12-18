# Compute statement versus Book bridge

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-046-HUSTLE-MONTH-RECONCILIATION-HANDOFF.md) · [Source trace](../../BATCH-046-SOURCE-TRACE.md).

**Scope and design owners:** [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** Bank opening USD100, provider +40 −12 −3, Book qualified +40 −12, C1

**Decision / exact output:** Statement 125; Book 128; provider minus Book −3 open difference

**Qualification and no-effect condition:** Covered statement balance is not an approval to create fee expense

**Legacy compatibility:** Preserve unmatched provider movement

## Acceptance cases

### B046-bridge-compute-statement-versus-book-bridge-01: operation-control

Supply the exact operation input on its clean scoped fixture. Independently assert stated output and gate, including no forbidden durable effect.

### B046-bridge-compute-statement-versus-book-bridge-02: legacy-profile

Run the same business facts through the pinned legacy carrier or profile. Check stated compatibility separately; record differences in qualification, preserve IDs and supported output without treating legacy success as equivalent.

### B046-bridge-compute-statement-versus-book-bridge-03: snapshot-edge

Run as known at the frozen owner cut and separately move only the decisive input past that cut or after its admitted revision. The original result must remain reproducible; late evidence acts only in an authorized successor.

### B046-bridge-compute-statement-versus-book-bridge-04: unknown-needed-fact

Remove the decisive owner input or proof while keeping other data and matching totals as applicable. Verify incomplete, explicit refusal or unknown; assert no fabricated zero, posting, settlement, byte custody or resolved exception.

### B046-bridge-compute-statement-versus-book-bridge-05: wrong-scope

Provide the same apparent value/identifier using a distinct valid Book or owner epoch and no verified mapping. Require scope isolation and no cross-Book effect or disclosure.

### B046-bridge-compute-statement-versus-book-bridge-06: stale-owner-state

Advance the authoritative record or control revision after reading the operation preconditions. A pinned historical read cannot drift; a write cannot apply using stale expected evidence.

### B046-bridge-compute-statement-versus-book-bridge-07: duplicate-or-interrupted

Replay an authorized read or repeat the original request after interrupting delivery, with identical digest for a mutation. Inspect presence/absence and exact delta independently; no duplicate effect or automatic new operation on uncertainty.

### B046-bridge-compute-statement-versus-book-bridge-08: typed-role-separation

Replace one decisive field with a same-looking value of the wrong currency, record type, date role or proof class specified by the operation. The outcome cannot treat the substitute as sufficient.

### B046-bridge-compute-statement-versus-book-bridge-09: independent-witness

Reproduce the proposed result from recorded immutable inputs and independent owner readback; for unavailable proof report Blocked. A green facade, self-produced expected result or skipped check cannot satisfy this case.
