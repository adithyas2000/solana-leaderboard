use anchor_lang::prelude::*;

#[derive(InitSpace)]
#[account]
pub struct Leaderboard {
    #[max_len(10)]
    pub owners: Vec<Pubkey>,
    #[max_len(32)]
    pub leaderboard_id: String,
    pub first_page: Pubkey,
}
#[derive(InitSpace)]
#[account]
pub struct LeaderboardPage {
    #[max_len(32)]
    pub leaderboard: Pubkey,
    pub page_number: u64,
    pub next_page: Option<Pubkey>,
    pub previous_page: Option<Pubkey>,
    #[max_len(10)]
    pub leaders: Vec<LeaderboardEntry>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct LeaderboardEntry {
    wallet: Pubkey,
    score: u64,
    last_updated_at: i64,
}
