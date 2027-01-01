use anchor_lang::prelude::*;
use anchor_lang::system_program as sys_prog;

use crate::{constants::*, error, state::*};

#[derive(Accounts)]
pub struct DonationTo<'info> {
    #[account(mut)]
    pub sender: Signer<'info>,

    #[account(
        init_if_needed,
        payer = sender,
        space = 8 + Donation::INIT_SPACE,
        seeds = [
            DONATION_SEED,
            campaign.key().as_ref(),
            sender.key().as_ref(),
        ],
        bump,
    )]
    pub donation: Account<'info, Donation>,
    pub system_program: Program<'info, System>,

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
}

pub fn handle_donation(ctx: Context<DonationTo>, amount: u64) -> Result<()> {
    require!(amount > 0, error::ErrorCode::InvalidAmount,);

    require!(
        Clock::get()?.unix_timestamp < ctx.accounts.campaign.deadline,
        error::ErrorCode::InvalidTimestamp
    );

    let accounts = sys_prog::Transfer {
        from: ctx.accounts.sender.to_account_info(),
        to: ctx.accounts.campaign.to_account_info(),
    };

    sys_prog::transfer(
        CpiContext::new(ctx.accounts.system_program.key(), accounts),
        amount,
    )?;

    let camp = &mut ctx.accounts.campaign;
    camp.raised += amount;
    //как можно увеличить значение amount внутри donation?
    let donation = &mut ctx.accounts.donation;
    donation.sender = ctx.accounts.sender.key();
    donation.campaign = ctx.accounts.campaign.key();
    donation.bump = ctx.bumps.donation;
    donation.amount = donation
        .amount
        .checked_add(amount)
        .ok_or(error::ErrorCode::Overflow)?;
    Ok(())
}
