use anchor_lang::prelude::*;

declare_id!("G6htwQfJrDYQMuHnddHWDRNEtHH6n1mZEbUpzhScNfzc");

const MAX_CANDIDATES: usize = 10;
const MAX_TITLE_LEN: usize = 50;
const MAX_DESC_LEN: usize = 200;
const MAX_NAME_LEN: usize = 50;
const MAX_TAGLINE_LEN: usize = 100;

#[program]
pub mod evoting {
    use super::*;

    pub fn create_election(
        ctx: Context<CreateElection>,
        title: String,
        description: String,
        start_time: i64,
        end_time: i64,
    ) -> Result<()> {
        require!(title.len() <= MAX_TITLE_LEN, VotingError::TitleTooLong);
        require!(description.len() <= MAX_DESC_LEN, VotingError::DescriptionTooLong);
        require!(start_time < end_time, VotingError::InvalidTimeRange);

        let election = &mut ctx.accounts.election;
        election.admin = ctx.accounts.admin.key();
        election.title = title;
        election.description = description;
        election.start_time = start_time;
        election.end_time = end_time;
        election.is_active = true;
        election.total_votes = 0;
        election.candidates = Vec::new();

        msg!("Election '{}' successfully created", election.title);
        Ok(())
    }

    pub fn add_candidate(
        ctx: Context<AddCandidate>,
        name: String,
        tagline: String,
    ) -> Result<()> {
        require!(name.len() <= MAX_NAME_LEN, VotingError::NameTooLong);
        require!(tagline.len() <= MAX_TAGLINE_LEN, VotingError::TaglineTooLong);

        let election = &mut ctx.accounts.election;

        require!(election.is_active, VotingError::ElectionClosed);
        require!(election.candidates.len() < MAX_CANDIDATES, VotingError::MaxCandidatesReached);

        let now = Clock::get()?.unix_timestamp;
        require!(now < election.start_time, VotingError::ElectionAlreadyStarted);

        election.candidates.push(CandidateData {
            name: name.clone(),
            tagline,
            vote_count: 0,
        });

        msg!(
            "Candidate '{}' added (total: {})",
            name,
            election.candidates.len()
        );
        Ok(())
    }
    
    pub fn vote(ctx: Context<CastVote>, candidate_index: u8) -> Result<()> {
        let election = &mut ctx.accounts.election;
        let now = Clock::get()?.unix_timestamp;

        require!(election.is_active, VotingError::ElectionClosed);
        require!(now >= election.start_time, VotingError::ElectionNotStarted);
        require!(now <= election.end_time, VotingError::ElectionEnded);
        require!(
            (candidate_index as usize) < election.candidates.len(),
            VotingError::InvalidCandidate
        );

        let vote_record = &mut ctx.accounts.vote_record;
        vote_record.voter = ctx.accounts.voter.key();
        vote_record.election = election.key();
        vote_record.candidate_index = candidate_index;

        election.candidates[candidate_index as usize].vote_count += 1;
        election.total_votes += 1;

        msg!(
            "Vote cast for candidate #{}: '{}' | Total votes: {}",
            candidate_index,
            election.candidates[candidate_index as usize].name,
            election.total_votes,
        );
        Ok(())
    }
   
    pub fn close_election(ctx: Context<CloseElection>) -> Result<()> {
        let election = &mut ctx.accounts.election;
        require!(election.is_active, VotingError::ElectionClosed);

        election.is_active = false;

        let winner = election
            .candidates
            .iter()
            .enumerate()
            .max_by_key(|(_, c)| c.vote_count);

        match winner {
            Some((idx, c)) if c.vote_count > 0 => msg!(
                "Election closed. Winner: '{}' (#{}) — {} out of {} votes",
                c.name, idx, c.vote_count, election.total_votes
            ),
            _ => msg!("Election closed. No votes were cast."),
        }

        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateElection<'info> {
    #[account(init, payer = admin, space = Election::SPACE)]
    pub election: Account<'info, Election>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AddCandidate<'info> {
    #[account(mut, has_one = admin)]
    pub election: Account<'info, Election>,
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct CastVote<'info> {
    #[account(mut)]
    pub election: Account<'info, Election>,

    #[account(
        init,
        payer = voter,
        space = VoteRecord::SPACE,
        seeds = [b"vote", election.key().as_ref(), voter.key().as_ref()],
        bump,
    )]
    pub vote_record: Account<'info, VoteRecord>,

    #[account(mut)]
    pub voter: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CloseElection<'info> {
    #[account(mut, has_one = admin)]
    pub election: Account<'info, Election>,
    pub admin: Signer<'info>,
}

#[account]
pub struct Election {
    pub admin: Pubkey,
    pub title: String,
    pub description: String,
    pub start_time: i64,
    pub end_time: i64,
    pub is_active: bool,
    pub total_votes: u64,
    pub candidates: Vec<CandidateData>,
}

impl Election {
    pub const SPACE: usize = 8
        + 32
        + (4 + MAX_TITLE_LEN)
        + (4 + MAX_DESC_LEN)
        + 8 + 8
        + 1
        + 8
        + 4 + MAX_CANDIDATES * CandidateData::SIZE;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct CandidateData {
    pub name: String,
    pub tagline: String,
    pub vote_count: u64,
}

impl CandidateData {
    pub const SIZE: usize = (4 + MAX_NAME_LEN) + (4 + MAX_TAGLINE_LEN) + 8;
}

#[account]
pub struct VoteRecord {
    pub voter: Pubkey,
    pub election: Pubkey,
    pub candidate_index: u8,
}

impl VoteRecord {
    pub const SPACE: usize = 8 + 32 + 32 + 1;
}

#[error_code]
pub enum VotingError {
    #[msg("Title is too long (maximum 50 characters)")]
    TitleTooLong,

    #[msg("Description is too long (maximum 200 characters)")]
    DescriptionTooLong,

    #[msg("start_time must be less than end_time")]
    InvalidTimeRange,

    #[msg("Candidate name is too long (maximum 50 characters)")]
    NameTooLong,

    #[msg("Tagline is too long (maximum 100 characters)")]
    TaglineTooLong,

    #[msg("Election is already closed")]
    ElectionClosed,

    #[msg("Election has already started, cannot add more candidates")]
    ElectionAlreadyStarted,

    #[msg("Maximum number of candidates reached (10)")]
    MaxCandidatesReached,

    #[msg("Election has not started yet")]
    ElectionNotStarted,

    #[msg("Election has already ended")]
    ElectionEnded,

    #[msg("Invalid candidate index")]
    InvalidCandidate,
}