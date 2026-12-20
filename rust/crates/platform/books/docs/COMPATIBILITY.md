# COMPATIBILITY

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md), §57. Does not replace the master or qualify runtime behavior.

## Ownership and behavior

Declare directed reader/writer and profile compatibility by version. Unknown required capabilities fail closed. Preserve interoperable history under approved mappings; a read-only export is not proof of compatible writes.

## Acceptance and stop condition

A compatible old reader cannot grant old-format writing after cutover. Restore or rollback requires verified custody and target compatibility. Unqualified extensions stay off.


## Book cutover validates identity mappings, not counts

### Ownership

This file owns cross-version Book and owner mapping verification.

### Does not own

This file does not own reassigning ownership, granting access or deleting legacy books.

### Invariants

Per migration manifest bind exact original Book to candidate identity and independently confirmed owner and profile mapping. Require an approved mapping for each converted row. Unmapped types remain in their legacy representation, and matching totals cannot qualify crossed owner links. Preserve original references until rollback window closes.

### Integration

~~~text
Approved mapping manifest and both compared snapshots
   ↓
Book cutover validates identity mappings, not counts
   ↓
Books cutover authorization
~~~

### Scalability

Compare records in stable scope pages with explicit exhaustiveness, not counts of labels.

### Determinism

Pin legacy and candidate identity revisions, profile edition and authority evidence.

### Resource safety

Keep old read route active on scope mismatch and disclose only authorized affected rows.

### Errors

OwnerMappingMismatch, LegacyProfileUnmapped, ComparisonIncomplete.

### Serialization

Source and target Books, owner/profile mappings, snapshot identifiers and per-row disposition.

### Testing

**Proposed; NotRun.** Swap owners on two equal-count Books: cannot activate. All six canonical profiles and preserved legacy aliases pass only with matching links.
