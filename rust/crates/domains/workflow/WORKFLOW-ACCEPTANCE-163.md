# Ownership

This file owns the stable named acceptance cases for planned Workflow contracts and compatibility with existing implementations. It does not certify their completion.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Current [orchestration](src/orchestration.rs) preserves legacy completion labels despite making no external requests. Keep its wire behavior for explicit legacy consumers; the qualified path must show simulated/not dispatched without independent evidence. Existing [protected journal review](src/protected_journal.rs) records task-based reviews; a review result is not a durable Ledger Services receipt.

- `src/orchestration/mod.rs` (planned; not included yet) overlaps [orchestration.rs](src/orchestration.rs). Keep the flat module active, introduce qualified child interfaces first and migrate one root atomically only when compatibility is verified.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Workflow qualification and recovery
   ↓
qualified cash evidence and accounting owners
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use inert approved internal business fixtures only. No live effects, money movement, actual communication, arbitrary external calls or offensive testing.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

Verify each joining node’s evidence by its original node and operation identity. Equal counts cannot replace receipt comparison, and no fixture invokes a real destination. All following cases remain proposed, and require scoped assertions at the named owner boundary.

## A

**NotRun.** Compile a safe internal review graph with two scoped steps. A graph naming an unregistered capability or unsupported cycle stays Invalid; nothing dispatches.

## B

**NotRun.** Parallel nodes X and Y are selected; X confirms, Y times out. Join remains incomplete and cannot mark both complete. Reordered delivery never changes selection.

## C

**NotRun.** Approval R1 is present; payload revised to R2 before protected admission. R2 must be reviewed and old decision cannot leak protected inputs after revoke.

## D

**NotRun.** A timer replay arrives twice around a clock change. It creates at most one qualified review task, not an email, approval or completed downstream operation.

## E

**NotRun.** A legacy workflow marks two steps completed without requests. Compatibility output remains reproducible but new qualified outcome is simulated/not dispatched. A protected posting candidate waits for the Ledger Services receipt.

## F

**NotRun.** Owner commits once then reply lost; query original receipt before retry. Cancellation records what remains applied, and no automatic reversal or financial write occurs.

## G

**NotRun.** After worker replacement, stale epoch cannot write. Current worker resolves original operation; an offline owner with revoked grant cannot resume effect. Preserve last verified checkpoint.

## H

**NotRun.** Import a fixture with an unsupported executable operation and validate without running it. Equal completed counts with differing receipts block cutover.
