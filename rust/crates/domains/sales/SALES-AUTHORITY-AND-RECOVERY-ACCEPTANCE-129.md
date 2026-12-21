# Ownership

This file owns the Sales Rev129 acceptance fixtures, case qualifications and implementation gates.

# Does not own

This file does not own safety authority, operational control, deployment approval, legal interpretation or posting.

# Invariants

Sales is design-only at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. A receipt must be scoped by emitter, operation, kind, payload revision and processing outcome. No optimistic display status constitutes proof.

# Integration

```text
synthetic commercial operator, network and demand fixtures
   ↓
Sales authority and recovery acceptance suite
   ↓
Sales implementers and owner-port test harness
```

# Scalability

No semantic limit is imposed on valid service or trip history. Exercise multi-page cases with scoped cursor, TTL/expiry and a fixed authorized snapshot.

# Determinism

Pin effective editions, clock, civil timezone and accepted source order; replay duplicates and deliberately reversed client delivery.

# Resource safety

Use safe Rust; inject faults in isolated tests and narrowly scope credentials. Do not use real vehicles, infrastructure or operating credentials.

# Errors

Test authorization, incompatible editions, competing writes and unknown outcomes separately. Read pending original operation before retry.

# Serialization

Keep machine-readable state, source ID, units and effective time in fixtures; check exact replay and retained prior payload compatibility.

# Testing

## Handoff qualification

S129-A: two requests against the last returnable unit produce one commit, one conflict and no credit for the losing request.

Pinned owner: `rust/crates/domains/sales/SALES-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

All ten acceptance fixtures are **NotRun**. Pinned Assets, Workflow, Budgeting and Costing test results qualify only their own implementations. Pinned Invoicing can return paid from a locally recorded invoice payment while explicitly returning journal_posted false. Treat this as an invoice-owner status, not independent settlement or posting proof.

### S129-A

**Parallel sale and return guards.** Run two accepted return requests against one remaining unit and same base revision. One qualifying owner commits; loser gets conflict, no return or credit. Capture exact idempotent winning receipt and reject payload change under same ID.

### S129-B

**Safe health and diagnostics.** A provider is reachable but cannot supply approval outcome. Sales must show dependency capability unavailable, not healthy for order approval. Check quote-to-invoice traces and errors reveal no restricted identity, negotiated price or secrets.

### S129-C

**Outbox crash and replay.** Commit one order and its outbox event then stop before publish. Resume at original sequence and duplicate event delivery; observe one order, one logical event, no implicit invoice, and no consumer-effect assertion merely from broker ack.

### S129-D

**Independent recognition and settlement.** Given ten ordered units, six accepted, an issued invoice for six and a local paid marker with no independently qualified settlement or posting receipt, display those independently. Do not recreate invoice on lost reply; use the original ID. An equal amount from unrelated Book cannot qualify.

### S129-E

**Import relationship collision.** Migrate equal aggregate row counts and amounts but swapped original customer/order linkage. Prevent cutover, keep old reads live, preserve original terms/issued invoices and publish only after verified injective mappings and tested rollback.

### S129-F

**Offline save and current authority.** Capture authorized provisional sale then revoke device before reconnect. Sync acceptance does not permit protected mutation. Preserve eligible local history without counting sale as posted; compare fresh owner result under original operation on authorized replay.

### S129-G

**Bounded but complete batch.** Process large basket/order with declared work budget and stop after first checkpoint. Resume eligible snapshot at original scoped cursor; no lost or duplicate lines, and unprocessed remainder is visible rather than silently truncated.

### S129-H

**Approval and privacy regression.** Approve named order V1 then edit it to V2; stale consent cannot qualify. Revoke same actor before export continuation; no unauthorized record IDs, counts, fields or history through query, diagnostics or cache.

### S129-I

**Snapshot correctness.** Page a currency-specific approved projection at fixed watermark and record independent settlement while reading. Existing cursor retains original authorized snapshot, new query sees qualified changes; missing cost remains unknown, not zero.

### S129-J

**Interrupted checkout across owners.** Inject crash after Inventory reservation and before qualified invoice result. Recovery uses one original operation with separate owner outcomes; no new stock movement, invoice, payment or journal is fabricated. A reversal needs independent owner approval/evidence.
