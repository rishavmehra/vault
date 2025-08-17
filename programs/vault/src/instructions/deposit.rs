use anchor_lang::{prelude::*, system_program::{transfer, Transfer}};
use crate::state::VState;
#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        seeds = [b"state", user.key().as_ref()],
        bump = vstate.sbump
    )]
    pub vstate: Account<'info, VState>,

    #[account(
        seeds=[b"vault", user.key().as_ref()],
        bump = vstate.vbump
    )]
    pub vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>
}

impl<'info> Deposit<'info> {
    pub fn deposit(
        &mut self, 
        amount:u64
    ) -> Result<()> 
    {
        let cpi_program = self.system_program.to_account_info();
        
        let cpi_accounts = Transfer { 
            from: self.user.to_account_info(), 
            to: self.vault.to_account_info()
        };

        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        transfer(cpi_context, amount)
    }
}

