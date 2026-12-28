> **Do not create this Rust file.** `approve` in `revision.rs` does this. Reason and full list: [the folder page](../mod.rs.md). The rest of this page is kept as
> design history.

<!-- Approval command guards exact evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns admit review result only for bound assignment scope.

# Does not own

This file does not own executing remuneration disbursement.

# Invariants

Proof W1/A1 cannot approve equal aggregate attached to A2.

# Integration

~~~text
Current reviewer, run scope and qualified time refs
   ↓
Approval command guards exact evidence
   ↓
Payroll command owner
~~~

# Scalability

Verify exact source IDs in bounded batches.

# Determinism

Use expected revision and stable operation identity.

# Resource safety

No scope bypass via matching amounts.

# Errors

AssignmentMismatch, StaleRevision.

# Serialization

Record typed refusal or isolated approval receipt.

# Testing

**Proposed; NotRun.** Swap A1/A2 without changing totals; deny approval.
