pub struct PumpFormula {
    pub init_virtual_quote_reserves: u64,
    pub init_virtual_base_reserves: u64,
}

impl PumpFormula {
    pub fn buy(
        &self,
        current_base_supply: u64,
        current_quote_balance: u64,
        buy_quote_amount: u64,
    ) -> Option<u64> {
        let current_base_supply = current_base_supply as f64;
        let current_quote_balance = current_quote_balance as f64;
        let buy_quote_amount = buy_quote_amount as f64;
        let m = self.init_virtual_quote_reserves as f64;

        let p = current_quote_balance + buy_quote_amount;
        let n = self.init_virtual_base_reserves as f64;
        let np = n * p;

        let m_plus_p = m + p;

        let tokens_bought = np / m_plus_p - current_base_supply;
        if tokens_bought.is_finite() && tokens_bought > 0.0 {
            Some(tokens_bought.floor() as u64)
        } else {
            None
        }
    }

    pub fn sell(
        &self,
        current_base_supply: u64,
        current_quote_balance: u64,
        sell_base_amount: u64,
    ) -> Option<u64> {
        let current_quote_balance = current_quote_balance as f64;
        let k = (current_base_supply - sell_base_amount) as f64;
        let m = self.init_virtual_quote_reserves as f64;
        let n = self.init_virtual_base_reserves as f64;

        let km = k * m;
        let n_minus_k = n - k;

        let lamports_received = current_quote_balance - (km / n_minus_k);

        if lamports_received.is_finite() && lamports_received > 0.0 {
            Some(lamports_received.round() as u64)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buy() {
        let formula = PumpFormula {
            init_virtual_quote_reserves: 30_000_000_000,
            init_virtual_base_reserves: 1_073_000_000_000_000,
        };

        let current_base_supply: u64 = 0;
        let current_quote_balance: u64 = 0;
        // buy 1 sol
        let buy_quote_amount: u64 = 1_000_000_000;
        let result = formula
            .buy(current_base_supply, current_quote_balance, buy_quote_amount)
            .unwrap();
        assert_eq!(result, 34_612_903_225_806);

        // buy 2 sol
        let buy_quote_amount: u64 = 2_000_000_000;
        let result = formula
            .buy(current_base_supply, current_quote_balance, buy_quote_amount)
            .unwrap();
        assert_eq!(result, 67_062_500_000_000);

        // buy 85 sol
        let buy_quote_amount: u64 = 85_000_000_000;
        let result = formula
            .buy(current_base_supply, current_quote_balance, buy_quote_amount)
            .unwrap();
        assert_eq!(result, 793_086_956_521_739);

        // again buy 1 sol
        let cruurrent_supply: u64 = 34_612_903_225_806;
        let current_quote_balance: u64 = 1_000_000_000;
        let buy_quote_amount: u64 = 1_000_000_000;
        let result = formula
            .buy(cruurrent_supply, current_quote_balance, buy_quote_amount)
            .unwrap();
        assert_eq!(result + 34_612_903_225_806, 67_062_500_000_000);
    }

    #[test]
    fn test_sell() {
        let formula = PumpFormula {
            init_virtual_quote_reserves: 30_000_000_000,
            init_virtual_base_reserves: 1_073_000_000_000_000,
        };

        let current_base_supply: u64 = 34_612_903_225_806;
        let current_quote_balance: u64 = 1_000_000_000;
        // sell 34_612_903_225_806 tokens
        let sell_base_amount: u64 = 34_612_903_225_806;
        let result = formula
            .sell(current_base_supply, current_quote_balance, sell_base_amount)
            .unwrap();
        assert_eq!(result, 1_000_000_000);

        let current_base_supply: u64 = 67_062_500_000_000;
        let current_quote_balance: u64 = 2_000_000_000;
        // sell 67_062_500_000_000 tokens
        let sell_base_amount: u64 = 67_062_500_000_000;
        let result = formula
            .sell(current_base_supply, current_quote_balance, sell_base_amount)
            .unwrap();
        assert_eq!(result, 2_000_000_000);

        let current_base_supply: u64 = 793_086_956_521_739;
        let current_quote_balance: u64 = 85_000_000_000;
        // sell 793_086_956_521_739 tokens
        let sell_base_amount: u64 = 793_086_956_521_739;
        let result = formula
            .sell(current_base_supply, current_quote_balance, sell_base_amount)
            .unwrap();
        assert_eq!(result, 85_000_000_000);

        let current_base_supply: u64 = 67_062_500_000_000;
        let current_quote_balance: u64 = 2_000_000_000;
        // sell 32_449_596_774_194 tokens
        let sell_base_amount: u64 = 32_449_596_774_194;
        let result = formula
            .sell(current_base_supply, current_quote_balance, sell_base_amount)
            .unwrap();
        assert_eq!(result, 1_000_000_000);
    }
}
