use anchor_lang::prelude::*;

declare_id!("7ouHCovTbsMuoypKcxZ2tgHXM7um2WMpbQDoRaDtnf4u");

#[program]
pub mod hello_solana {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Hello, Solana!");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}