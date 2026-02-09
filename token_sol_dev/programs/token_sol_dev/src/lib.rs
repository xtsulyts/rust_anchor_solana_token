use anchor_lang::prelude::*;

declare_id!("6cvu3rDzxJiB8wLEqHHEmaHnYieHCQF5Modg2wWERmra");

#[program]
pub mod token_sol_dev {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}


#[account]
pub struct MessageAccount {
    pub user: Pubkey,
    pub message: String,
    pub bump: u8,
}