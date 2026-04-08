//! Multisig state and logic for Flash Trade Perpetuals admin operations.

use {
    crate::error::PerpetualsError,
    anchor_lang::prelude::*,
};

/// Maximum number of signers for multisig operations.
pub const MAX_SIGNERS: usize = 6;

/// Enumeration of all admin instructions that require multisig approval.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum AdminInstruction {
    AddPool,
    RemovePool,
    AddCustody,
    RemoveCustody,
    AddMarket,
    RemoveMarket,
    SetAdminSigners,
    SetCustodyConfig,
    SetPermissions,
    WithdrawFees,
    WithdrawSolFees,
    SetTestTime,
    SetCustomOraclePrice,
    SetMarketConfig,
    SetPoolConfig,
    SetPerpetualsConfig,
    SetFeeShare,
    SetProtocolFeeShare,
    SetCustodyTokenMultiplier,
    SetTokenReward,
    SetTokenStakeLevel,
    SetTokenVaultConfig,
    SetWhitelistConfig,
    SetLpTokenPrice,
    SetPositionPriceImpact,
    SetInternalCurrentPrice,
    SetInternalEmaPrice,
    SetInternalLazerPrice,
    InitStaking,
    InitCompounding,
    InitTokenVault,
    InitRebateVault,
    InitRevenueTokenAccount,
    AddInternalOracle,
    AddCustodyToken22Account,
    ResizeInternalOracle,
    ResizeTokenStake,
    RenameFlp,
    Reimburse,
    CollectRevenue,
    DistributeTokenReward,
    SwapFeeInternal,
    MoveProtocolFees,
    WithdrawInstantFees,
    WithdrawToken,
    WithdrawUnclaimedTokens,
    CreateWhitelist,
    CreateReferral,
    SettleRebates,
}

impl super::Multisig {
    pub const LEN: usize = 8 + // discriminator
        1 + // num_signers
        1 + // num_signed
        1 + // min_signatures
        1 + // instruction_accounts_len
        2 + // instruction_data_len
        8 + // instruction_hash
        32 * MAX_SIGNERS + // signers
        MAX_SIGNERS + // signed
        1; // bump

    /// Computes a hash of the instruction to identify it uniquely.
    pub fn get_instruction_hash(
        instruction: AdminInstruction,
        accounts: &[AccountInfo],
        data: &[u8],
    ) -> u64 {
        let mut hasher = ahash::AHasher::default();
        use std::hash::Hasher;
        hasher.write_u32(instruction as u32);
        for account in accounts {
            hasher.write(account.key.as_ref());
        }
        hasher.write(data);
        hasher.finish()
    }

    /// Extracts the account info keys used for instruction identification.
    pub fn get_account_infos<'a>(accounts: &'a [AccountInfo<'a>]) -> Vec<&'a Pubkey> {
        accounts.iter().map(|a| a.key).collect()
    }

    /// Extracts the instruction data (serialized params).
    pub fn get_instruction_data(data: &[u8]) -> Vec<u8> {
        data.to_vec()
    }

    /// Sets the signers list on the multisig.
    pub fn set_signers(&mut self, signers: &[Pubkey], min_signatures: u8) -> Result<()> {
        require!(
            !signers.is_empty() && signers.len() <= MAX_SIGNERS,
            PerpetualsError::InvalidPerpetualsConfig
        );
        require!(
            min_signatures > 0 && (min_signatures as usize) <= signers.len(),
            PerpetualsError::InvalidPerpetualsConfig
        );

        self.num_signers = signers.len() as u8;
        self.min_signatures = min_signatures;

        for i in 0..MAX_SIGNERS {
            if i < signers.len() {
                self.signers[i] = signers[i];
            } else {
                self.signers[i] = Pubkey::default();
            }
            self.signed[i] = 0;
        }
        self.num_signed = 0;
        self.instruction_hash = 0;
        self.instruction_accounts_len = 0;
        self.instruction_data_len = 0;

        Ok(())
    }

    /// Records a signature from a signer for the given instruction.
    /// Returns true if the minimum signatures threshold is met after signing.
    pub fn sign_multisig(
        &mut self,
        signer: &Pubkey,
        instruction: AdminInstruction,
        accounts: &[AccountInfo],
        data: &[u8],
    ) -> Result<bool> {
        let signer_index = self.get_signer_index(signer)?;

        let instruction_hash =
            Self::get_instruction_hash(instruction, accounts, data);

        // If the instruction has changed, reset all signatures
        if self.instruction_hash != instruction_hash {
            for i in 0..MAX_SIGNERS {
                self.signed[i] = 0;
            }
            self.num_signed = 0;
            self.instruction_hash = instruction_hash;
            self.instruction_accounts_len = accounts.len() as u8;
            self.instruction_data_len = data.len() as u16;
        }

        // Check if already signed
        require!(
            self.signed[signer_index] == 0,
            PerpetualsError::MultisigAlreadySigned
        );

        self.signed[signer_index] = 1;
        self.num_signed += 1;

        Ok(self.num_signed >= self.min_signatures)
    }

    /// Removes a signature from a signer for the current instruction.
    pub fn unsign_multisig(&mut self, signer: &Pubkey) -> Result<()> {
        let signer_index = self.get_signer_index(signer)?;

        require!(
            self.signed[signer_index] == 1,
            PerpetualsError::MultisigAlreadySigned
        );

        self.signed[signer_index] = 0;
        self.num_signed = self.num_signed.saturating_sub(1);

        Ok(())
    }

    /// Returns the index of a signer in the signers array.
    pub fn get_signer_index(&self, signer: &Pubkey) -> Result<usize> {
        for i in 0..(self.num_signers as usize) {
            if self.signers[i] == *signer {
                return Ok(i);
            }
        }
        err!(PerpetualsError::MultisigAccountNotAuthorized)
    }

    /// Checks if a pubkey is one of the configured signers.
    pub fn is_signer(&self, pubkey: &Pubkey) -> bool {
        for i in 0..(self.num_signers as usize) {
            if self.signers[i] == *pubkey {
                return true;
            }
        }
        false
    }
}
