use anchor_lang::prelude::*;

use crate::state::{AdminConfig, Leaderboard, LeaderboardPage};
pub mod instructions;
pub mod state;
declare_id!("Ctx3iP9EpBPbmwE8TeAJ6mLQj5z56fh38wC7S6DonvBQ");

#[program]
pub mod solana_leaderboard {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Setting admin as {}", ctx.accounts.deployer.key());
        ctx.accounts.admin_config.admin = ctx.accounts.deployer.key();
        Ok(())
    }
    pub fn create_leaderboard(
        ctx: Context<CreateLeaderboard>,
        leaderboard_id: String,
    ) -> Result<()> {
        msg!(
            "Creating leaderboard {} by {}",
            leaderboard_id,
            ctx.accounts.signer.key()
        );
        instructions::create_leaderboard(ctx, leaderboard_id)
    }

    pub fn add_score(
        ctx: Context<AddScore>,
        score: u64,
        add_to: Pubkey,
        leaderboard_id: String,
    ) -> Result<()> {
        msg!("Calling addscore");
        instructions::add_score(ctx, score, add_to, leaderboard_id)
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub deployer: Signer<'info>,
    #[account(init,payer=deployer,seeds=[b"admin_config"],bump,space=8+AdminConfig::INIT_SPACE)]
    pub admin_config: Account<'info, AdminConfig>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(leaderboard_id:String)]
pub struct CreateLeaderboard<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        init,
        payer=signer,
        seeds=[b"leaderboard",signer.key().as_ref(),&leaderboard_id.as_bytes()],
        bump,
        space=8+Leaderboard::INIT_SPACE
    )]
    pub leaderboard: Account<'info, Leaderboard>,

    #[account(
        init,
        payer=signer,
        seeds=[b"leaderboard_page",signer.key().as_ref(),&leaderboard_id.as_bytes(),&1i64.to_le_bytes()],
        bump,
        space=8+LeaderboardPage::INIT_SPACE
    )]
    pub leaderboard_first_page: Account<'info, LeaderboardPage>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(score:u64,add_to:Pubkey,leaderboard_id:String)]
pub struct AddScore<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        mut,
        seeds=[b"leaderboard",signer.key().as_ref(),&leaderboard_id.as_bytes()],
        bump,
    )]
    pub leaderboard: Account<'info, Leaderboard>,
}
