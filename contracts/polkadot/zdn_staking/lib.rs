#![cfg_attr(not(feature = "std"), no_std, no_main)]

pub use self::zdn_staking::ZdnStaking;

#[ink::contract]
mod zdn_staking {
    use ink::storage::Mapping;

    #[ink(storage)]
    pub struct ZdnStaking {
        total_staked: Balance,
        stakes: Mapping<AccountId, Balance>,
        stake_times: Mapping<AccountId, u64>,
        rewards: Mapping<AccountId, Balance>,
        reward_rate: u32,
        owner: AccountId,
    }

    #[ink(event)]
    pub struct Staked {
        #[ink(topic)]
        staker: AccountId,
        amount: Balance,
        timestamp: u64,
    }

    #[ink(event)]
    pub struct Unstaked {
        #[ink(topic)]
        staker: AccountId,
        amount: Balance,
        timestamp: u64,
    }

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        InsufficientBalance,
        NoStake,
        InvalidAmount,
        OnlyOwner,
    }

    pub type Result<T> = core::result::Result<T, Error>;

    impl ZdnStaking {
        #[ink(constructor)]
        pub fn new(reward_rate: u32) -> Self {
            Self {
                total_staked: 0,
                stakes: Mapping::default(),
                stake_times: Mapping::default(),
                rewards: Mapping::default(),
                reward_rate,
                owner: Self::env().caller(),
            }
        }

        #[ink(message, payable)]
        pub fn stake(&mut self) -> Result<()> {
            let caller = self.env().caller();
            let amount = self.env().transferred_value();
            if amount == 0 {
                return Err(Error::InvalidAmount);
            }
            let current_stake = self.stakes.get(&caller).unwrap_or(0);
            let current_block = self.env().block_number();
            self.stakes.insert(&caller, &(current_stake + amount));
            self.stake_times.insert(&caller, &current_block);
            self.total_staked += amount;
            self.env().emit_event(Staked {
                staker: caller,
                amount,
                timestamp: self.env().block_timestamp(),
            });
            Ok(())
        }

        #[ink(message)]
        pub fn calculate_rewards(&self, staker: AccountId) -> Balance {
            let stake = self.stakes.get(&staker).unwrap_or(0);
            if stake == 0 {
                return 0;
            }
            let stake_time = self.stake_times.get(&staker).unwrap_or(0);
            let current_block = self.env().block_number();
            let blocks_staked = (current_block.saturating_sub(stake_time)) as u128;
            let blocks_per_year = 365u128 * 24 * 60 * 20;
            let reward_bps = self.reward_rate as u128;
            (stake as u128).saturating_mul(reward_bps).saturating_mul(blocks_staked) / (blocks_per_year * 10000)
        }

        #[ink(message)]
        pub fn get_stake(&self, account: AccountId) -> Balance {
            self.stakes.get(&account).unwrap_or(0)
        }

        #[ink(message)]
        pub fn get_total_staked(&self) -> Balance {
            self.total_staked
        }

        #[ink(message)]
        pub fn unstake(&mut self, amount: Balance) -> Result<()> {
            let caller = self.env().caller();
            let stake = self.stakes.get(&caller).ok_or(Error::NoStake)?;
            if amount > stake {
                return Err(Error::InsufficientBalance);
            }
            self.stakes.insert(&caller, &(stake - amount));
            self.total_staked -= amount;
            self.env().emit_event(Unstaked {
                staker: caller,
                amount,
                timestamp: self.env().block_timestamp(),
            });
            Ok(())
        }
    }
}
