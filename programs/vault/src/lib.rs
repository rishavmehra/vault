use anchor_lang::prelude::*;

declare_id!("CzjRwZsM4veh2jmHZL4tzn4J6zen2gJcPEf9uvUxQ2HG");

pub mod instructions;
pub use instructions::*;
pub mod state;

#[program]
pub mod vault {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>
    ) -> Result<()> 
    {
        ctx.accounts.initalize(&ctx.bumps)
    }


    pub fn deposit(
        ctx: Context<Deposit>,
        amount: u64
    ) -> Result<()>
    {
        ctx.accounts.deposit(amount)
    }

    pub fn withdraw(
        ctx: Context<Withdraw>,
        amount: u64
    ) -> Result<()>
    {
        ctx.accounts.withdraw(amount)
    }

    pub fn close(
        ctx: Context<Close>,
    ) -> Result<()>
    {
        ctx.accounts.close()
    }


}


