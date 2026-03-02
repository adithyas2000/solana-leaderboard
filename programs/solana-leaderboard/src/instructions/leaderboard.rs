use anchor_lang::prelude::*;

use crate::{AddScore, CreateLeaderboard};

pub fn create_leaderboard(ctx: Context<CreateLeaderboard>, leaderboard_id: String) -> Result<()> {
    ctx.accounts
        .leaderboard
        .owners
        .push(ctx.accounts.signer.key());
    ctx.accounts.leaderboard.first_page = ctx.accounts.leaderboard_first_page.key();
    msg!(
        "Creating leaderboard first page: {}",
        ctx.accounts.leaderboard_first_page.key()
    );
    ctx.accounts.leaderboard_first_page.leaderboard = ctx.accounts.leaderboard.key();
    ctx.accounts.leaderboard_first_page.page_number = 1;
    ctx.accounts.leaderboard_first_page.previous_page = None;
    ctx.accounts.leaderboard_first_page.next_page = None;
    ctx.accounts.leaderboard.leaderboard_id = leaderboard_id;
    Ok(())
}

pub fn add_score(
    ctx: Context<AddScore>,
    score: u64,
    add_to: Pubkey,
    leaderboard_id: String,
) -> Result<()> {
    msg!(
        "Adding {} points to {} in {} leaderboard as {}",
        score,
        add_to,
        leaderboard_id,
        ctx.accounts.signer.key()
    );
    Ok(())
}
