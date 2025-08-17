use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct VState {
    pub vbump: u8, // bump for vault state
    pub sbump: u8, // bump for state
}
