//! Running out of what the caller allowed.

failure_family! {
    /// The work was stopped. It says nothing about whether the value was right.
    ResourceError {
        WorkExceeded = "resource.work_exceeded", Resource, "more work than was allowed";
        MemoryExceeded = "resource.memory_exceeded", Resource, "more memory than was allowed";
        /// The cost is too large even to count.
        CostOverflow = "resource.cost_overflow", Resource, "the cost is too large to count";
        AllocationFailed = "resource.allocation_failed", Resource, "the machine could not provide the memory";
        Cancelled = "resource.cancelled", Resource, "the work was cancelled";
        /// More memory was given back than was taken, or a share was returned to a budget it did not come from.
        UnmatchedReturn = "resource.unmatched_return", Resource, "this was not taken from this budget";
    }
}
