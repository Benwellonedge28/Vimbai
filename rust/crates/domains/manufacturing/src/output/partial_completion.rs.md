<!-- Partial work completion separates held output and release; planned design only, no implementation claimed. -->

# Ownership

This file owns reviewed administrative work counts and disjoint dispositions.

# Does not own

This file does not own physical release, equipment control, receiving stock or posting.

# Invariants

Record exact completed amount from qualified work evidence. Released plus held are subsets of completed, not additional production. Unfinished and undispositioned quantities stay explicit; Inventory receipt remains a matching owner fact only.

# Integration

~~~text
Reviewed work completion and dispositions
   ↓
Partial work completion separates held output and release
   ↓
Work-order projection and Inventory
~~~

# Scalability

Page exact line evidence under one cut.

# Determinism

Pin work-order/lot/revision and original outcome.

# Resource safety

No equipment action or stock change follows summary.

# Errors

CompletionScopeMismatch, OutputPartitionMismatch, ReceiptUnverified.

# Serialization

Work/line, exact completed/released/held/open counts and receipt.

# Testing

**Proposed; NotRun.** 10 stationery kits ordered, 8 complete, 7 released, 1 held, 2 remaining; no stock received implied.
