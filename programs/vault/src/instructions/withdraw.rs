use anchor_lang::{prelude::*, system_program::{transfer, Transfer}};
use crate::state::VState;

#[derive(Accounts)]
pub struct Withdraw<'info> {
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


impl<'info> Withdraw<'info> {
    pub fn withdraw(
        &mut self, 
        amount:u64
    ) -> Result<()> 
    {
        let cpi_program = self.system_program.to_account_info();
        
        let cpi_accounts = Transfer { 
            from: self.vault.to_account_info(), 
            to: self.user.to_account_info()
        };

        let binding = self.user.key();
        let seeds = &[
            b"vault",
            binding.as_ref(),
            &[self.vstate.vbump]
        ];

        let signer_seeds= &[&seeds[..]];

        let cpi_context = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds );
        transfer(cpi_context, amount)
    }
}

