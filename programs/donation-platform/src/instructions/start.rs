use anchor_lang::prelude::*;

use crate::{constants::*, error, state::Campaign};

#[derive(Accounts)]
#[instruction(camp_id: u64)]
pub struct StartCampaign<'info> {
    #[account(mut)]
    pub author: Signer<'info>,
    #[account(
        init,
        payer = author,
        space = 8 + Campaign::INIT_SPACE,
        seeds = [DONATE_SEED, author.key().as_ref(), camp_id.to_le_bytes().as_ref()],
        bump
    )]
    pub campaign: Account<'info, Campaign>,
    pub system_program: Program<'info, System>,
}

pub fn handle_start_campaign(
    ctx: Context<StartCampaign>,
    deadline: i64,
    camp_id: u64,
    goal: u64,
) -> Result<()> {
    require!(goal > 0, error::ErrorCode::InvalidAmount,);

    require!(
        deadline + 120 > Clock::get()?.unix_timestamp,
        error::ErrorCode::InvalidTimestamp
    );

    let camp = &mut ctx.accounts.campaign;
    camp.goal = goal;
    camp.author = ctx.accounts.author.key();
    camp.deadline = deadline;
    camp.campaign_id = camp_id;
    camp.bump = ctx.bumps.campaign;
    camp.claimed = false;

    Ok(())
}
