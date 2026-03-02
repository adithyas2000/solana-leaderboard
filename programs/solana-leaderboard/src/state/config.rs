use anchor_lang::prelude::*;
#[derive(InitSpace)]
#[account]
pub struct AdminConfig {
    pub admin: Pubkey,
}