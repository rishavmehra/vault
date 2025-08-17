use anchor_lang::prelude::*;

use crate::state::VState;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        init,
        payer=signer,
        seeds=[b"state", signer.key().as_ref()],
        bump,
        space= 8 + VState::INIT_SPACE
    )]
    pub vstate: Account<'info, VState>,

    #[account(
        seeds=[b"vault", vstate.key().as_ref()],
        bump
    )]
    pub vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>
}

impl<'info> Initialize<'info> {
    pub fn initalize(
        &mut self, 
        bumps: &InitializeBumps
    ) -> Result<()>
    {
        self.vstate.vbump = bumps.vstate;
        self.vstate.sbump = bumps.vault;
        Ok(())
    }
}


