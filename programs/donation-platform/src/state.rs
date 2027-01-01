use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Campaign {
    pub campaign_id: u64,
    pub goal: u64,
    pub raised: u64,
    pub deadline: i64,
    pub author: Pubkey,
    pub claimed: bool,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Donation {
    pub sender: Pubkey,
    pub campaign: Pubkey,
    pub amount: u64,
    pub bump: u8,
}
