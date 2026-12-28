#![no_std]
#![doc = include_str!("../README.md")]
#![cfg_attr(not(test), deny(clippy::indexing_slicing))]
use core::num::NonZeroU32;
use flow_machines::CreditWindow;
use priority_machines::{Deactivation, DeficitRoundRobin, Head};

mod keyed;
mod refusal;
#[cfg(test)]
mod test_support;

pub use keyed::{KeyedFair, Lane};
pub use refusal::Refusal;

/// Fixed tenants with independent cost budgets and DRR scheduling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantFair<const N: usize> {
    budgets: [CreditWindow; N],
    scheduler: DeficitRoundRobin<N>,
}

impl<const N: usize> TenantFair<N> {
    /// Configure tenant cost capacities and positive DRR quanta.
    #[must_use]
    pub fn new(capacities: [NonZeroU32; N], quanta: [NonZeroU32; N]) -> Self {
        Self {
            budgets: capacities.map(CreditWindow::new),
            scheduler: DeficitRoundRobin::new(quanta),
        }
    }

    /// Admit cost without borrowing another tenant's capacity.
    ///
    /// # Errors
    ///
    /// [`Refusal::UnknownTenant`] for an index of `N` or more,
    /// [`Refusal::Insufficient`] when `cost` exceeds the tenant's available
    /// budget: there is no partial admission. Nothing changed.
    pub fn admit(&mut self, tenant: usize, cost: NonZeroU32) -> Result<(), Refusal> {
        self.budgets
            .get_mut(tenant)
            .ok_or(Refusal::UnknownTenant)?
            .try_acquire(cost)
            .map_err(Refusal::from_flow)
    }

    /// Dispatch one admitted head and return its cost to the tenant's budget.
    ///
    /// `heads[i]` is the cost at the head of tenant `i`'s queue, `None` when
    /// it has nothing waiting. A drain: `Ok(None)` is the honoured answer
    /// "every head is `None`", returned exactly then. Like every selection it
    /// records what the round observed: a tenant presented as `None` loses
    /// the credit it had saved.
    ///
    /// # Errors
    ///
    /// [`Refusal::ExceedsInFlight`] when any head costs more than its tenant
    /// has admitted. Such a head was never admitted, so it cannot be
    /// dispatched, and the call is refused whole rather than quietly treating
    /// that tenant as empty. Nothing changed: no credit was paid, no head
    /// charged, no budget touched.
    pub fn select(&mut self, heads: &[Option<NonZeroU32>; N]) -> Result<Option<usize>, Refusal> {
        // Every head is settled up front: each tenant's budget as it would
        // stand once its head is dispatched. A head that was never admitted
        // refuses the whole call here, before the scheduler runs.
        let mut settled = self.budgets.clone();
        let mut presented = [None; N];
        for ((budget, head), presented) in settled.iter_mut().zip(heads).zip(&mut presented) {
            if let Some(cost) = *head {
                budget.release(cost).map_err(Refusal::from_flow)?;
                *presented = Some(Tail {
                    cost,
                    remaining: budget.in_flight(),
                });
            }
        }
        // A head that drains its tenant deactivates it inside the selection,
        // so nothing after the scheduler's answer can be refused.
        let Some(tenant) = self.scheduler.select(&presented) else {
            return Ok(None);
        };
        // For up to four tenants an unrolled commit lets the compiler keep
        // the settled budgets in registers. Avoid a second walk for larger N.
        if N <= 4 {
            for (index, (budget, returned)) in self.budgets.iter_mut().zip(settled).enumerate() {
                if index == tenant {
                    *budget = returned;
                }
            }
        } else if let Some((budget, returned)) =
            self.budgets.get_mut(tenant).zip(settled.get(tenant))
        {
            budget.clone_from(returned);
        }
        Ok(Some(tenant))
    }

    /// Cancel queued cost: work that left the queue without being selected.
    ///
    /// Budgets count cost, not jobs, so a repeated `cancel` cannot be
    /// recognised as a repeat. It is honoured while the tenant has that much
    /// cost admitted and refused once it does not.
    ///
    /// # Errors
    ///
    /// [`Refusal::UnknownTenant`] for an index of `N` or more,
    /// [`Refusal::ExceedsInFlight`] when `cost` exceeds what the tenant has
    /// admitted: there is no partial return. Nothing changed.
    pub fn cancel(&mut self, tenant: usize, cost: NonZeroU32) -> Result<(), Refusal> {
        let budget = self.budgets.get_mut(tenant).ok_or(Refusal::UnknownTenant)?;
        let mut returned = budget.clone();
        returned.release(cost).map_err(Refusal::from_flow)?;
        if returned.in_flight() == 0 {
            // A drained tenant leaves the rotation. The scheduler has the
            // same N lanes as the budgets, and its refusal for an unknown
            // lane is this crate's `UnknownTenant`: carried, not asserted.
            match self.scheduler.deactivate(tenant) {
                Ok(Deactivation::Deactivated | Deactivation::Idle) => {}
                Err(refusal) => return Err(Refusal::from_priority(refusal)),
            }
        }
        *budget = returned;
        Ok(())
    }

    /// Number of tenants, `N`.
    #[must_use]
    pub const fn tenant_count(&self) -> usize {
        N
    }

    /// Cost the tenant has admitted and not yet dispatched or cancelled;
    /// `None` for an index of `N` or more.
    #[must_use]
    pub fn in_flight(&self, tenant: usize) -> Option<u32> {
        self.budgets.get(tenant).map(CreditWindow::in_flight)
    }

    /// Cost the tenant may still admit; `None` for an index of `N` or more.
    #[must_use]
    pub fn available(&self, tenant: usize) -> Option<u32> {
        self.budgets.get(tenant).map(CreditWindow::available)
    }
}

/// The scheduler needs the remaining cost only for the head it selects.
#[derive(Debug, Clone, Copy)]
struct Tail {
    cost: NonZeroU32,
    remaining: u32,
}

impl Head for Tail {
    fn cost(self) -> NonZeroU32 {
        self.cost
    }

    fn last(self) -> bool {
        self.remaining == 0
    }
}

#[cfg(test)]
mod tests;
