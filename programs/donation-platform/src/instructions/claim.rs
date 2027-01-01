use anchor_lang::prelude::*;

use crate::{constants::*, error, state::*};

#[derive(Accounts)]
pub struct Claim<'info> {
    #[account(mut)]
    pub author: Signer<'info>,

    #[account(
        mut,
        has_one = author.key() @ error::ErrorCode::Unauthorized,
        seeds = [
            DONATE_SEED,
            campaign.author.as_ref(),
            campaign.campaign_id.to_le_bytes().as_ref(),
        ],
        bump = campaign.bump,
    )]
    pub campaign: Account<'info, Campaign>,
}

pub fn handle_claim(ctx: Context<Claim>) -> Result<()> {
    require!(
        Clock::get()?.unix_timestamp > ctx.accounts.campaign.deadline,
        error::ErrorCode::ActionNotYetAvailable,
    );

    require!(
        ctx.accounts.campaign.claimed == false,
        error::ErrorCode::AlreadyClaimed,
    );

    ctx.accounts
        .campaign
        .sub_lamports(ctx.accounts.campaign.raised)?;
    ctx.accounts
        .author
        .add_lamports(ctx.accounts.campaign.raised)?;
    Ok(())
}
