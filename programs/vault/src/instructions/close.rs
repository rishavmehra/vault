use anchor_lang::{prelude::*, system_program::{transfer, Transfer}};

use crate::state::VState;

#[derive(Accounts)]
pub struct Close<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds=[b"state", user.key().as_ref()], 
        bump= vstate.vbump,
        close= user
    )]
    pub vstate: Account<'info, VState>,

    #[account(
        seeds = [b"vault", user.key().as_ref()],
        bump = vstate.sbump
    )]
    pub vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> Close<'info> {
    pub fn close(
        &self
    ) -> Result<()> 
    {
        let cpi_program = self.system_program.to_account_info();

        let cpi_account = Transfer{
            from: self.vault.to_account_info(),
            to: self.user.to_account_info()
        };

        let binding = self.user.key();
        let seeds = [
            b"vault",
            binding.as_ref(),
            &[self.vstate.vbump]
        ];

        let signer_seeds = &[&seeds[..]];
        let cpi_context = CpiContext::new_with_signer(cpi_program, cpi_account, signer_seeds);

        transfer(cpi_context, self.vault.lamports())

    }
}


