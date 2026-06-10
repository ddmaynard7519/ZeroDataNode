#![cfg_attr(not(feature = "std"), no_std, no_main)]

pub use self::zdn_token::ZdnToken;

#[ink::contract]
mod zdn_token {
    use ink::prelude::string::String;
    use ink::storage::Mapping;

    #[ink(storage)]
    pub struct ZdnToken {
        total_supply: Balance,
        balances: Mapping<AccountId, Balance>,
        allowances: Mapping<(AccountId, AccountId), Balance>,
        name: String,
        symbol: String,
        decimals: u8,
        owner: AccountId,
        paused: bool,
    }

    #[ink(event)]
    pub struct Transfer {
        #[ink(topic)]
        from: Option<AccountId>,
        #[ink(topic)]
        to: Option<AccountId>,
        value: Balance,
    }

    #[ink(event)]
    pub struct Approval {
        #[ink(topic)]
        owner: AccountId,
        #[ink(topic)]
        spender: AccountId,
        value: Balance,
    }

    #[derive(Debug, PartialEq, Eq, scale::Encode, scale::Decode)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub enum Error {
        InsufficientBalance,
        InsufficientAllowance,
        Overflow,
        ContractPaused,
        OnlyOwner,
    }

    pub type Result<T> = core::result::Result<T, Error>;

    impl ZdnToken {
        #[ink(constructor)]
        pub fn new() -> Self {
            let caller = Self::env().caller();
            let total_supply = 10_000_000_000_000_000_000u128;
            let mut balances = Mapping::default();
            balances.insert(&caller, &total_supply);

            Self::env().emit_event(Transfer {
                from: None,
                to: Some(caller),
                value: total_supply,
            });

            Self {
                total_supply,
                balances,
                allowances: Mapping::default(),
                name: String::from("Zero Data Node"),
                symbol: String::from("ZDN"),
                decimals: 18,
                owner: caller,
                paused: false,
            }
        }

        #[ink(message)]
        pub fn total_supply(&self) -> Balance {
            self.total_supply
        }

        #[ink(message)]
        pub fn balance_of(&self, account: AccountId) -> Balance {
            self.balances.get(&account).unwrap_or(0)
        }

        #[ink(message)]
        pub fn transfer(&mut self, to: AccountId, value: Balance) -> Result<()> {
            self.transfer_from_to(self.env().caller(), to, value)
        }

        #[ink(message)]
        pub fn approve(&mut self, spender: AccountId, value: Balance) -> Result<()> {
            if self.paused {
                return Err(Error::ContractPaused);
            }
            let owner = self.env().caller();
            self.allowances.insert(&(owner, spender), &value);
            self.env().emit_event(Approval {
                owner,
                spender,
                value,
            });
            Ok(())
        }

        #[ink(message)]
        pub fn transfer_from(
            &mut self,
            from: AccountId,
            to: AccountId,
            value: Balance,
        ) -> Result<()> {
            if self.paused {
                return Err(Error::ContractPaused);
            }
            let caller = self.env().caller();
            let allowance = self.allowances.get(&(from, caller)).unwrap_or(0);
            if allowance < value {
                return Err(Error::InsufficientAllowance);
            }
            self.allowances.insert(&(from, caller), &(allowance - value));
            self.transfer_from_to(from, to, value)
        }

        #[ink(message)]
        pub fn allowance(&self, owner: AccountId, spender: AccountId) -> Balance {
            self.allowances.get(&(owner, spender)).unwrap_or(0)
        }

        #[ink(message)]
        pub fn burn(&mut self, value: Balance) -> Result<()> {
            let caller = self.env().caller();
            let balance = self.balance_of(caller);
            if balance < value {
                return Err(Error::InsufficientBalance);
            }
            self.balances.insert(&caller, &(balance - value));
            self.total_supply -= value;
            self.env().emit_event(Transfer {
                from: Some(caller),
                to: None,
                value,
            });
            Ok(())
        }

        fn transfer_from_to(
            &mut self,
            from: AccountId,
            to: AccountId,
            value: Balance,
        ) -> Result<()> {
            if self.paused {
                return Err(Error::ContractPaused);
            }
            let from_balance = self.balance_of(from);
            if from_balance < value {
                return Err(Error::InsufficientBalance);
            }
            self.balances.insert(&from, &(from_balance - value));
            let to_balance = self.balance_of(to);
            self.balances.insert(&to, &(to_balance.checked_add(value).ok_or(Error::Overflow)?));
            self.env().emit_event(Transfer {
                from: Some(from),
                to: Some(to),
                value,
            });
            Ok(())
        }
    }
}
