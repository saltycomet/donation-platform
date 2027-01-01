use anchor_lang::prelude::*;

#[constant]
pub const DONATE_SEED: &[u8] = b"donation-app";

#[constant]
pub const DONATION_SEED: &[u8] = b"donation";

#[constant]
pub const LAMPORTS: u64 = 1_000_000_000;

#[constant]
pub const MAX_LEN: u64 = 80;
