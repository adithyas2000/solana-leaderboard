use anchor_lang::prelude::*;

declare_id!("Ctx3iP9EpBPbmwE8TeAJ6mLQj5z56fh38wC7S6DonvBQ");

#[program]
pub mod solana_leaderboard {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
