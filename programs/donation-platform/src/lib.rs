pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("BA99x335hW6Zx49oMCU4o6wnyZ1YSckwBVqys3Jgx8Z3");

#[program]
pub mod donation_platform {
    use super::*;

    pub fn start(
        ctx: Context<StartCampaign>,
        camp_id: u64,
        deadline: i64,
        goal: u64,
    ) -> Result<()> {
        crate::instructions::handle_start_campaign(ctx, deadline, camp_id, goal)
    }

    pub fn donate(ctx: Context<DonationTo>, amount: u64) -> Result<()> {
        crate::instructions::handle_donation(ctx, amount)
    }

    pub fn claim(ctx: Context<Claim>) -> Result<()> {
        crate::instructions::handle_claim(ctx)
    }

    pub fn refund(ctx: Context<Refund>) -> Result<()> {
        crate::instructions::handle_refund(ctx)
    }
}
