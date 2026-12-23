//! Fees module includes information about fee charges
use crate::activation_handler::ActivationType;
use crate::base_fee::{
    base_fee_parameters_to_base_fee_info, BaseFeeEnumReader, BaseFeeHandlerBuilder,
};
use crate::constants::fee::{HOST_FEE_PERCENT, MAX_BASIS_POINT, PROTOCOL_FEE_PERCENT};
use crate::constants::{BIN_STEP_BPS_DEFAULT, BIN_STEP_BPS_U128_DEFAULT, U24_MAX};
use crate::error::PoolError;
use crate::safe_math::SafeMath;
use crate::state::fee::{BaseFeeMode, BaseFeeStruct, DynamicFeeStruct, PoolFeesStruct};
use crate::state::{BaseFeeInfo, CollectFeeMode, DynamicFeeConfig, PoolFeesConfig};
use anchor_lang::prelude::*;

/// Information regarding fee charges
#[derive(Copy, Clone, Debug, AnchorSerialize, AnchorDeserialize, InitSpace, Default)]
pub struct PoolFeeParameters {
    /// Base fee
    pub base_fee: BaseFeeParameters,
    /// compounding fee bps, only have value if CollectFeeMode::Compounding
    pub compounding_fee_bps: u16,
    /// padding for future use
    pub padding: u8,
    /// dynamic fee
    pub dynamic_fee: Option<DynamicFeeParameters>,
}

#[derive(Copy, Clone, Debug, AnchorSerialize, AnchorDeserialize, InitSpace, Default)]
pub struct BaseFeeParameters {
    pub data: [u8; 27],
}

impl BaseFeeParameters {
    pub fn validate(
        &self,
        collect_fee_mode: CollectFeeMode,
        activation_type: ActivationType,
    ) -> Result<()> {
        require!(
            self.get_base_fee_mode()? != BaseFeeMode::RateLimiter,
            PoolError::DeprecatedBaseFeeMode
        );
        let base_fee_handler = self.get_base_fee_handler()?;
        base_fee_handler.validate(collect_fee_mode, activation_type)?;
        Ok(())
    }

    pub fn to_base_fee_struct(&self) -> Result<BaseFeeStruct> {
        Ok(BaseFeeStruct {
            base_fee_info: self.to_base_fee_config()?,
            ..Default::default()
        })
    }

    pub fn to_base_fee_config(&self) -> Result<BaseFeeInfo> {
        base_fee_parameters_to_base_fee_info(self)
    }
}

impl PoolFeeParameters {
    pub fn to_pool_fees_config(&self) -> Result<PoolFeesConfig> {
        let &PoolFeeParameters {
            base_fee,
            compounding_fee_bps,
            dynamic_fee,
            padding: _,
        } = self;
        if let Some(dynamic_fee) = dynamic_fee {
            Ok(PoolFeesConfig {
                base_fee: base_fee.to_base_fee_config()?,
                protocol_fee_percent: PROTOCOL_FEE_PERCENT,
                referral_fee_percent: HOST_FEE_PERCENT,
                compounding_fee_bps,
                dynamic_fee: dynamic_fee.to_dynamic_fee_config(),
                ..Default::default()
            })
        } else {
            Ok(PoolFeesConfig {
                base_fee: base_fee.to_base_fee_config()?,
                protocol_fee_percent: PROTOCOL_FEE_PERCENT,
                referral_fee_percent: HOST_FEE_PERCENT,
                compounding_fee_bps,
                ..Default::default()
            })
        }
    }
    pub fn to_pool_fees_struct(&self, init_sqrt_price: u128) -> Result<PoolFeesStruct> {
        let &PoolFeeParameters {
            base_fee,
            compounding_fee_bps,
            dynamic_fee,
            padding: _,
        } = self;
        if let Some(dynamic_fee) = dynamic_fee {
            Ok(PoolFeesStruct {
                base_fee: base_fee.to_base_fee_struct()?,
                protocol_fee_percent: PROTOCOL_FEE_PERCENT,
                referral_fee_percent: HOST_FEE_PERCENT,
                compounding_fee_bps,
                dynamic_fee: dynamic_fee.to_dynamic_fee_struct(),
                init_sqrt_price,
                ..Default::default()
            })
        } else {
            Ok(PoolFeesStruct {
                base_fee: base_fee.to_base_fee_struct()?,
                protocol_fee_percent: PROTOCOL_FEE_PERCENT,
                referral_fee_percent: HOST_FEE_PERCENT,
                compounding_fee_bps,
                init_sqrt_price,
                ..Default::default()
            })
        }
    }
}

#[derive(Copy, Clone, Debug, AnchorSerialize, AnchorDeserialize, InitSpace, Default, PartialEq)]
pub struct DynamicFeeParameters {
    pub bin_step: u16,
    pub bin_step_u128: u128,
    pub filter_period: u16,
    pub decay_period: u16,
    pub reduction_factor: u16,
    pub max_volatility_accumulator: u32,
    pub variable_fee_control: u32,
}

impl DynamicFeeParameters {
    #[allow(clippy::wrong_self_convention)]
    fn to_dynamic_fee_config(&self) -> DynamicFeeConfig {
        DynamicFeeConfig {
            initialized: 1,
            bin_step: self.bin_step,
            filter_period: self.filter_period,
            decay_period: self.decay_period,
            reduction_factor: self.reduction_factor,
            bin_step_u128: self.bin_step_u128,
            max_volatility_accumulator: self.max_volatility_accumulator,
            variable_fee_control: self.variable_fee_control,
            ..Default::default()
        }
    }
    pub fn to_dynamic_fee_struct(&self) -> DynamicFeeStruct {
        DynamicFeeStruct {
            initialized: 1,
            bin_step: self.bin_step,
            bin_step_u128: self.bin_step_u128,
            filter_period: self.filter_period,
            decay_period: self.decay_period,
            reduction_factor: self.reduction_factor,
            max_volatility_accumulator: self.max_volatility_accumulator,
            variable_fee_control: self.variable_fee_control,
            ..Default::default()
        }
    }
    pub fn validate(&self) -> Result<()> {
        // force all bin_step as 1 bps for first version
        require!(
            self.bin_step == BIN_STEP_BPS_DEFAULT,
            PoolError::InvalidInput
        );
        require!(
            self.bin_step_u128 == BIN_STEP_BPS_U128_DEFAULT,
            PoolError::InvalidInput
        );

        // filter period 0 would update the references and decay the volatility on every swap, even swaps in the same second
        require!(self.filter_period > 0, PoolError::InvalidInput);

        // filter period < t < decay period
        require!(
            self.filter_period < self.decay_period,
            PoolError::InvalidInput
        );

        // reduction factor is the share of volatility kept on decay, MAX_BASIS_POINT would keep 100% and never decay
        require!(
            self.reduction_factor < MAX_BASIS_POINT,
            PoolError::InvalidInput
        );

        // prevent program overflow
        require!(
            self.variable_fee_control <= U24_MAX,
            PoolError::InvalidInput
        );
        require!(
            self.max_volatility_accumulator <= U24_MAX,
            PoolError::InvalidInput
        );

        Ok(())
    }
}

/// Helper function for calculating swap fee
pub fn calculate_fee(
    token_amount: u128,
    fee_numerator: u128,
    fee_denominator: u128,
) -> Option<u128> {
    if fee_numerator == 0 || token_amount == 0 {
        Some(0)
    } else {
        let fee = token_amount
            .checked_mul(fee_numerator)?
            .checked_div(fee_denominator)?;
        if fee == 0 {
            Some(1) // minimum fee of one token
        } else {
            Some(fee)
        }
    }
}

pub fn validate_fee_fraction(numerator: u64, denominator: u64) -> Result<()> {
    if denominator == 0 || numerator >= denominator {
        Err(PoolError::InvalidFee.into())
    } else {
        Ok(())
    }
}

/// Convert fees numerator and denominator to BPS. Minimum 1 bps, Maximum 10_000 bps. 0.01% -> 100%
pub fn to_bps(numerator: u128, denominator: u128) -> Option<u64> {
    let bps = numerator
        .checked_mul(MAX_BASIS_POINT.into())?
        .checked_div(denominator)?;
    bps.try_into().ok()
}

pub fn to_numerator(bps: u128, denominator: u128) -> Result<u64> {
    let numerator = bps
        .safe_mul(denominator)?
        .safe_div(MAX_BASIS_POINT.into())?;
    Ok(u64::try_from(numerator).map_err(|_| PoolError::TypeCastFailed)?)
}

impl PoolFeeParameters {
    /// Validate that the fees are reasonable
    pub fn validate(
        &self,
        collect_fee_mode: CollectFeeMode,
        activation_type: ActivationType,
    ) -> Result<()> {
        // validate compounding fee
        validate_compounding_fee(collect_fee_mode, self.compounding_fee_bps)?;

        // validate base fee
        self.base_fee.validate(collect_fee_mode, activation_type)?;
        // validate dynamic fee
        if let Some(dynamic_fee) = self.dynamic_fee {
            dynamic_fee.validate()?;
        }
        Ok(())
    }
}

fn validate_compounding_fee(
    collect_fee_mode: CollectFeeMode,
    compounding_fee_bps: u16,
) -> Result<()> {
    if collect_fee_mode == CollectFeeMode::Compounding {
        // allows compounding_fee_bps = 0, which acts the same as CollectFeeMode::OnlyB (quote only fee)
        require!(
            compounding_fee_bps <= MAX_BASIS_POINT,
            PoolError::InvalidCompoundingFeeBps
        );
    } else {
        require!(
            compounding_fee_bps == 0,
            PoolError::InvalidCompoundingFeeBps
        );
    }
    Ok(())
}
