use anchor_lang::prelude::*;

use crate::{constants::*, error, state::*};

#[derive(Accounts)]
pub struct Refund<'info> {
    #[account(mut)]
    pub sender: Signer<'info>,

    #[account(
        mut,
        seeds = [
            DONATE_SEED,
            campaign.author.as_ref(),
            campaign.campaign_id.to_le_bytes().as_ref(),
        ],
        bump = campaign.bump,
    )]
    pub campaign: Account<'info, Campaign>,

    #[account(
        mut,
        has_one = sender @ error::ErrorCode::Unauthorized,
        close = sender,
        seeds = [
            DONATION_SEED,
            campaign.key().as_ref(),
            sender.key().as_ref(),
        ],
        bump = donation.bump,
    )]
    pub donation: Account<'info, Donation>,
}

pub fn handle_refund(_ctx: Context<Refund>) -> Result<()> {
    Ok(())
}
