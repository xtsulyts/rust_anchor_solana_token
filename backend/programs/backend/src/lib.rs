use anchor_lang::prelude::*;

declare_id!("7SsHuPzobRcm9Btsj3Dp6tbycp6QpuzcK4DMKZHxDWsP");

#[program]
pub mod backend {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
