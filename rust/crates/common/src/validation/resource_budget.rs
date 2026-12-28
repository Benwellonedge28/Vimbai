//! How much work and memory one calculation may use.
//!
//! Exact numbers have no size limit, so a few characters of input can ask for hours of work. The caller says how much it is
//! willing to spend, and a calculation asks here before it spends any of it. This is the only budget type in the crate.
//!
//! The limits belong to whoever runs the calculation. They are not limits on what an amount may be.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::errors::ResourceError;

/// What one step is about to use. The function that charges it says what its unit of work is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkCost {
    /// Steps. Once spent they do not come back.
    pub work: u64,
    /// Bytes held until they are given back with [`WorkBudget::release`].
    pub bytes: u64,
}

impl WorkCost {
    pub fn work(work: u64) -> Self {
        WorkCost { work, bytes: 0 }
    }

    pub fn bytes(bytes: u64) -> Self {
        WorkCost { work: 0, bytes }
    }
}

/// A switch that asks running work to stop. Copies share the one switch.
#[derive(Clone, Debug, Default)]
pub struct Cancellation(Arc<AtomicBool>);

impl Cancellation {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

/// What is left to spend.
///
/// It cannot be copied, so a share cannot be spent or returned twice. A refused charge takes nothing.
#[derive(Debug)]
pub struct WorkBudget {
    work_left: u64,
    bytes_left: u64,
    bytes_held: u64,
    bytes_peak: u64,
    cancellation: Cancellation,
    /// Tells this budget from every other, so a share goes back only where it came from.
    identity: Arc<()>,
    origin: Option<Arc<()>>,
}

impl WorkBudget {
    pub fn new(limit: WorkCost) -> Self {
        Self::cancellable(limit, Cancellation::default())
    }

    /// A budget that stops being granted once `cancellation` is switched.
    pub fn cancellable(limit: WorkCost, cancellation: Cancellation) -> Self {
        WorkBudget {
            work_left: limit.work,
            bytes_left: limit.bytes,
            bytes_held: 0,
            bytes_peak: 0,
            cancellation,
            identity: Arc::new(()),
            origin: None,
        }
    }

    /// Ask before doing the work or taking the memory. All of the cost is granted or none of it.
    pub fn charge(&mut self, cost: WorkCost) -> Result<(), ResourceError> {
        self.check_cancelled()?;
        let work_left = self
            .work_left
            .checked_sub(cost.work)
            .ok_or(ResourceError::WorkExceeded)?;
        let bytes_left = self
            .bytes_left
            .checked_sub(cost.bytes)
            .ok_or(ResourceError::MemoryExceeded)?;
        // `bytes_left + bytes_held` never grows past the limit it started at, so this sum cannot overflow
        self.work_left = work_left;
        self.bytes_left = bytes_left;
        self.bytes_held += cost.bytes;
        self.bytes_peak = self.bytes_peak.max(self.bytes_held);
        Ok(())
    }

    /// Charge for a step that frees its memory when it ends. The memory has to be available, and then counts as returned.
    pub fn charge_passing(&mut self, cost: WorkCost) -> Result<(), ResourceError> {
        self.charge(cost)?;
        self.release(cost.bytes)
    }

    /// Charge for `count` items that each cost `each`. A total too large to count is refused, not wrapped round.
    pub fn charge_each(&mut self, count: usize, each: WorkCost) -> Result<(), ResourceError> {
        let count = u64::try_from(count).map_err(|_| ResourceError::CostOverflow)?;
        let total = |unit: u64| unit.checked_mul(count).ok_or(ResourceError::CostOverflow);
        self.charge(WorkCost {
            work: total(each.work)?,
            bytes: total(each.bytes)?,
        })
    }

    /// Give memory back once it has been freed.
    pub fn release(&mut self, bytes: u64) -> Result<(), ResourceError> {
        self.bytes_held = self
            .bytes_held
            .checked_sub(bytes)
            .ok_or(ResourceError::UnmatchedReturn)?;
        self.bytes_left += bytes;
        Ok(())
    }

    /// Set a share aside for one part of the work, such as another thread. All shares together never exceed this budget.
    /// A share that is dropped instead of returned stays spent.
    pub fn split_off(&mut self, share: WorkCost) -> Result<WorkBudget, ResourceError> {
        self.charge(share)?;
        let mut child = WorkBudget::cancellable(share, self.cancellation.clone());
        child.origin = Some(Arc::clone(&self.identity));
        Ok(child)
    }

    /// Take a share back. Unspent work and free memory return; memory the share still holds is now held here.
    pub fn join(&mut self, share: WorkBudget) -> Result<(), ResourceError> {
        let from_here = share
            .origin
            .as_ref()
            .is_some_and(|origin| Arc::ptr_eq(origin, &self.identity));
        if !from_here {
            return Err(ResourceError::UnmatchedReturn);
        }
        self.release(share.bytes_left)?;
        self.work_left += share.work_left;
        Ok(())
    }

    /// Long work calls this between steps.
    pub fn check_cancelled(&self) -> Result<(), ResourceError> {
        if self.cancellation.is_cancelled() {
            Err(ResourceError::Cancelled)
        } else {
            Ok(())
        }
    }

    pub fn work_left(&self) -> u64 {
        self.work_left
    }

    pub fn bytes_left(&self) -> u64 {
        self.bytes_left
    }

    /// The most memory that was held or set aside at one time.
    pub fn bytes_peak(&self) -> u64 {
        self.bytes_peak
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cost(work: u64, bytes: u64) -> WorkCost {
        WorkCost { work, bytes }
    }

    fn left(budget: &WorkBudget) -> (u64, u64) {
        (budget.work_left(), budget.bytes_left())
    }

    #[test]
    fn the_whole_budget_can_be_spent_and_not_one_more() {
        let mut budget = WorkBudget::new(cost(10, 100));
        assert_eq!(budget.charge(cost(10, 100)), Ok(()));
        assert_eq!(budget.charge(cost(1, 0)), Err(ResourceError::WorkExceeded));
        assert_eq!(
            budget.charge(cost(0, 1)),
            Err(ResourceError::MemoryExceeded)
        );
        assert_eq!(budget.charge(cost(0, 0)), Ok(()));
    }

    #[test]
    fn a_refused_charge_takes_nothing() {
        let mut budget = WorkBudget::new(cost(10, 100));
        assert_eq!(
            budget.charge(cost(5, 101)),
            Err(ResourceError::MemoryExceeded)
        );
        assert_eq!(budget.charge(cost(11, 5)), Err(ResourceError::WorkExceeded));
        assert_eq!((left(&budget), budget.bytes_peak()), ((10, 100), 0));
    }

    #[test]
    fn a_budget_of_nothing_allows_only_what_costs_nothing() {
        let mut budget = WorkBudget::new(WorkCost::default());
        assert_eq!(budget.charge(WorkCost::default()), Ok(()));
        assert_eq!(
            budget.charge(WorkCost::work(1)),
            Err(ResourceError::WorkExceeded)
        );
        assert_eq!(
            budget.charge(WorkCost::bytes(1)),
            Err(ResourceError::MemoryExceeded)
        );
    }

    #[test]
    fn a_cost_too_large_to_count_is_refused() {
        let mut budget = WorkBudget::new(cost(u64::MAX, u64::MAX));
        for each in [cost(u64::MAX, 0), cost(0, u64::MAX)] {
            assert_eq!(
                budget.charge_each(2, each),
                Err(ResourceError::CostOverflow)
            );
        }
        assert_eq!(left(&budget), (u64::MAX, u64::MAX));
        assert_eq!(budget.charge_each(3, cost(2, 5)), Ok(()));
        assert_eq!(left(&budget), (u64::MAX - 6, u64::MAX - 15));
    }

    #[test]
    fn memory_comes_back_and_work_does_not() {
        let mut budget = WorkBudget::new(cost(10, 100));
        budget.charge(cost(4, 60)).expect("within budget");
        budget.release(60).expect("held");
        budget.charge(cost(4, 50)).expect("within budget");
        assert_eq!((left(&budget), budget.bytes_peak()), ((2, 50), 60));
        assert_eq!(budget.release(51), Err(ResourceError::UnmatchedReturn));
        assert_eq!(left(&budget), (2, 50));
    }

    #[test]
    fn a_passing_step_needs_the_memory_and_then_returns_it() {
        let mut budget = WorkBudget::new(cost(10, 100));
        assert_eq!(budget.charge_passing(cost(3, 100)), Ok(()));
        assert_eq!((left(&budget), budget.bytes_peak()), ((7, 100), 100));
        assert_eq!(
            budget.charge_passing(cost(3, 101)),
            Err(ResourceError::MemoryExceeded)
        );
        assert_eq!(left(&budget), (7, 100));
    }

    #[test]
    fn every_split_and_return_adds_back_up() {
        for capacity in 0..=20 {
            for share in 0..=capacity {
                for used in 0..=share {
                    let mut parent = WorkBudget::new(cost(capacity, capacity));
                    let mut child = parent.split_off(cost(share, share)).expect("fits");
                    child.charge(cost(used, used)).expect("fits");
                    parent.join(child).expect("its own share");
                    assert_eq!(left(&parent), (capacity - used, capacity - used));
                    // what the share still held is now the parent's to free
                    parent.release(used).expect("held");
                    assert_eq!(left(&parent), (capacity - used, capacity));
                }
            }
        }
    }

    #[test]
    fn shares_cannot_add_up_to_more_than_the_budget() {
        let mut parent = WorkBudget::new(cost(10, 10));
        let _first = parent.split_off(cost(6, 6)).expect("fits");
        assert_eq!(
            parent.split_off(cost(5, 0)).map(drop),
            Err(ResourceError::WorkExceeded)
        );
        assert!(parent.split_off(cost(4, 4)).is_ok());
        assert_eq!(left(&parent), (0, 0));
    }

    #[test]
    fn a_share_goes_back_only_to_the_budget_it_came_from() {
        let mut one = WorkBudget::new(cost(10, 10));
        let mut other = WorkBudget::new(cost(10, 10));
        other.charge(cost(10, 10)).expect("fits");
        let share = one.split_off(cost(5, 5)).expect("fits");
        assert_eq!(other.join(share), Err(ResourceError::UnmatchedReturn));
        assert_eq!(
            other.join(WorkBudget::new(cost(5, 5))),
            Err(ResourceError::UnmatchedReturn)
        );
        assert_eq!(left(&other), (0, 0));
    }

    #[test]
    fn cancelling_stops_the_budget_and_every_share_of_it() {
        let switch = Cancellation::default();
        let mut parent = WorkBudget::cancellable(cost(10, 10), switch.clone());
        let mut child = parent.split_off(cost(5, 5)).expect("fits");
        switch.cancel();
        assert_eq!(parent.charge(cost(1, 0)), Err(ResourceError::Cancelled));
        assert_eq!(child.charge(cost(0, 0)), Err(ResourceError::Cancelled));
        // cancelled work still tidies up after itself
        assert_eq!(parent.join(child), Ok(()));
        assert_eq!(left(&parent), (10, 10));
    }

    #[test]
    fn threads_with_a_share_each_never_spend_more_than_the_whole() {
        let mut parent = WorkBudget::new(cost(1_000, 0));
        let shares: Vec<WorkBudget> = (0..8)
            .map(|_| parent.split_off(cost(100, 0)).expect("fits"))
            .collect();
        let returned: Vec<(WorkBudget, u64)> = std::thread::scope(|scope| {
            let running: Vec<_> = shares
                .into_iter()
                .map(|mut share| {
                    scope.spawn(move || {
                        let mut done = 0;
                        while done < 150 && share.charge(WorkCost::work(1)).is_ok() {
                            done += 1;
                        }
                        (share, done)
                    })
                })
                .collect();
            running
                .into_iter()
                .map(|thread| thread.join().expect("no panic"))
                .collect()
        });
        for (share, done) in returned {
            assert_eq!(done, 100);
            parent.join(share).expect("its own share");
        }
        assert_eq!(parent.work_left(), 200);
    }
}
