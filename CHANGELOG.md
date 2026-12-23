# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Global circuit breaker, stored in the event authority (PDA `["__event_authority"]`), which also signs the event CPIs. Its `disabled_actions` bitmask disables groups of user endpoints (`ActionGroup`): `Swap`, `AddLiquidity`, `RemoveLiquidity`, `ClaimFee`, `ClaimReward`, `PositionManagement`, `RewardManagement` and `CreatePool`. A disabled endpoint fails with the new `ActionDisabled` error. Endpoints that only an admin or an operator can call are never disabled. Unlike a pool's status, it can also disable exits (`RemoveLiquidity`)
  - New operator endpoint `initialize_circuit_breaker`, which turns the event authority into a program account holding the circuit breaker with the given `disabled_actions` and emits the new `EvtInitializeCircuitBreaker` event. It fails with `InvalidParameters` when `disabled_actions` is zero, because the operator can simply close the circuit breaker to enable every action. It requires the new `OperatorPermission::CircuitBreaker`. Every action is enabled until `initialize_circuit_breaker` runs
  - New operator endpoint `close_circuit_breaker`, which closes the circuit breaker, sends its rent to `rent_receiver` and emits the new `EvtCloseCircuitBreaker` event. Every action is then enabled until `initialize_circuit_breaker` runs again, and the event authority still signs the event CPIs. It requires `OperatorPermission::CircuitBreaker`. To change `disabled_actions`, the operator closes the circuit breaker and initializes it again, which can be done in one transaction.

### Changed

- Endpoints `swap`, `swap2`, `create_position`, `add_liquidity`, `remove_liquidity`, `remove_all_liquidity`, `close_position`, `claim_position_fee`, `lock_position`, `lock_inner_position`, `permanent_lock_position`, `split_position`, `split_position2`, `update_delegate_permission`, `claim_reward`, `withdraw_ineligible_reward`, `withdraw_dead_liquidity_reward`, `initialize_reward`, `fund_reward`, `update_reward_funder`, `update_reward_duration`, `initialize_pool`, `initialize_pool_with_dynamic_config` and `initialize_customizable_pool` check the circuit breaker, with no change to their accounts, and fail with `ActionDisabled` when their action group is disabled.
- Endpoints `refresh_vesting` and `claim_protocol_fee2` check the circuit breaker when the first two remaining accounts are the event authority and the program ID, in that order, before their other remaining accounts. For any other remaining accounts, the endpoints skip the check and read every remaining account as before.
- Note that passing `event_authority` and `program` to these endpoints is optional in this version, so a client built before the circuit breaker keeps working without the check. A future version will require both accounts on these endpoints, so every client must update to pass them. The two accounts make the transaction larger, so a legacy transaction that is close to the size limit without an address lookup table can exceed it. Such a transaction can be sent as a v1 transaction instead, which allows a larger size than the 1232 bytes of a legacy transaction.

### Deprecated

### Removed

### Fixed

### Security

### Breaking Changes

- Endpoints `create_config`, `initialize_customizable_pool`, `initialize_pool_with_dynamic_config` and `update_pool_fees` reject a dynamic fee `reduction_factor` of 10,000 (100%) with `InvalidInput`: it must be in `[0, 9999]`. Previously 10,000 was accepted and kept the whole volatility on every decay, so the dynamic fee never decayed for as long as the pool was swapped at least once every `decay_period`.
- Endpoints `create_config`, `initialize_customizable_pool`, `initialize_pool_with_dynamic_config` and `update_pool_fees` reject a dynamic fee `filter_period` of 0 with `InvalidInput`: it must be in `[1, decay_period - 1]`. Previously 0 was accepted and applied the decay on every swap, including swaps in the same second as a large price move.

## cp_amm [0.2.6]

### Added

- Added operator endpoint `zero_pool_rate_limiter` for operators with the `FixPool` permission. It sets `reference_amount`, `max_limiter_duration`, `max_fee_bps` and `fee_increment_bps` to zero on a pool with `BaseFeeMode::RateLimiter` and leaves `cliff_fee_numerator` unchanged.

### Changed

- Update to anchor 1.2.1 and solana 4.1.2
- Enabled Anchor's `legacy_idl` option so the legacy on-chain IDL can be kept up to date.
- Removed the rate limiter logic from pools with `BaseFeeMode::RateLimiter`. Endpoints `swap` and `swap2` charge `cliff_fee_numerator` as a flat base fee, allow several swaps to the same pool in one transaction, and no longer require the instruction sysvar account. Swaps on existing pools behave the same as before, because every rate limiter window had already ended. No pool can be created with `BaseFeeMode::RateLimiter` since 0.2.3. Every pool created with it before then has an `activation_point` at most 31 days / 6,696,000 slots after its creation and a `max_limiter_duration` of at most 12 hours / 108,000 slots.
- Operator endpoint `update_pool_fees` accepts a new `cliff_fee_numerator` from 0.01% to 10% for pools with `BaseFeeMode::RateLimiter`, regardless of the pool's `max_fee_bps`. This behaviour matches the other fee modes.
- Operator endpoint `fix_pool_fee_params` now accepts a pool whose fee scheduler is still running when the pool's min and max base fee numerators are equal, since such a pool charges the same base fee at every point in time.
- Endpoint `close_operator_account` now accepts the whitelisted address of the operator account as `signer`, in addition to an admin.
- Clients should pass the access-registry `TokenBadge` (PDA `["token_badge", token_mint]` under `regUFehW9oycnaV2auYyfqyYjKG1W1uLNT7rtUeemQr`) to `initialize_pool`, `initialize_pool_with_dynamic_config`, `initialize_customizable_pool` and `initialize_reward`. The legacy cp-amm token badge is still accepted during the transition and will stop working once support for it is removed.

### Deprecated

- `create_token_badge` is deprecated in favour of creating the badge in the access-registry program.

### Removed

- Removed the operator endpoint `fix_config_fee_params`. Every config on mainnet and devnet with invalid base fee parameters has already been fixed, so the endpoint is no longer needed.
- Removed the operator endpoint `fix_pool_layout_version`. Endpoints `add_liquidity`, `remove_liquidity`, `swap` and `swap2` no longer upgrade a pool from `layout_version` 0 to 1 before running. Every pool on mainnet and devnet is already on `layout_version` 1, so this endpoint is no longer needed.

### Fixed

- Operator endpoint `update_reward_duration` returns `RewardUninitialized` instead of `RewardInitialized` when the reward is not initialized.
- Endpoint `fund_reward` returns `InvalidFunder` instead of `InvalidAdmin` when the signer is not the reward funder.

### Breaking Changes

- On mainnet, the Squads multisig `3YyYuJDv6nxq94DLioHnh6dizBDy5vjhnbipUTNU4z6r` replaces the admin keys `5unTfT2kssBuNvHPY6LbJfJpLqEcdMxGYLWHwShaeTLi` and `DHLXnJdACTY83yKwnUkeoDjqi4QBbsYGa1v8tJL76ViX`. On devnet, the admin key `5unTfT2kssBuNvHPY6LbJfJpLqEcdMxGYLWHwShaeTLi` is removed, leaving `DHLXnJdACTY83yKwnUkeoDjqi4QBbsYGa1v8tJL76ViX` as the only admin. Admin endpoints signed by a removed key now fail.
- Endpoint `close_operator_account` requires `rent_receiver` to be the admin and returns `InvalidRentReceiver` otherwise. Previously any `rent_receiver` was accepted.
- `create_token_badge` now always fails with the new `DeprecatedEndpoint` error.
- Endpoint `refresh_vesting` requires `owner` to be writable. Previously, `owner` could be passed read-only, but the endpoint then failed when it closed a fully released vesting account and transferred its rent to `owner`.
- Adjusted the assumed slot time from 400ms to 200ms. Every slot-based limit is doubled so that it keeps its intended length in time. For pools with `ActivationType::Slot`:
  - Endpoints `initialize_pool`, `initialize_customizable_pool` and `initialize_pool_with_dynamic_config` accept an `activation_point` up to 13,392,000 slots (31 days) ahead, and require it to be at least 21,000 slots (70 minutes) ahead when the pool has an alpha vault. Previously the maximum was 6,696,000 slots and the minimum was 10,500 slots.
  - Endpoints `swap` and `swap2` accept swaps from the pool's alpha vault starting 18,000 slots (1 hour) before `activation_point`. Previously alpha vault could swap starting 9,000 slots before `activation_point`. This also applies to pools created before the upgrade that have not activated yet. The alpha vault program still uses 9,000 slots for its own deposit and buying times.
  - Endpoints `lock_position` and `lock_inner_position` accept vesting schedules up to 1,576,800,000 slots (10 years). Previously the maximum was 788,400,000 slots.

## cp_amm [0.2.5] [#PR 229](https://github.com/MeteoraAg/damm-v2/pull/229)

### Changed

- `CollectFeeMode::Compounding` configs and pools now accept `compounding_fee_bps = 0`.

### Fixed

- Funding a reward while pool liquidity is very small can push `RewardInfo.reward_per_token_stored` past its upper limit. The overflow caused the following endpoints to fail permanently on the pool: `add_liquidity`, `remove_liquidity`, `remove_all_liquidity`, `claim_reward`, `split_position`, `split_position2`, `fund_reward`, `withdraw_ineligible_reward` and `withdraw_dead_liquidity_reward`. The accumulator now wraps, and a pending reward larger than `u64::MAX` is clamped instead of failing.
- The `RewardInfo.dead_liquidity_reward_checkpoint` used in the `withdraw_dead_liquidity_reward` endpoint, and the `Pool.dead_liquidity_fee_checkpoint` used in the `claim_protocol_fee2` endpoint, previously rejected a quotient above `u128::MAX` and failed the instruction. This would have frozen the dead liquidity of the pool. The quotient is now reduced instead of rejected.
- `Pool.fee_a_per_liquidity` and `Pool.fee_b_per_liquidity` previously rejected growth past their upper limit and failed the swap. Every later swap would have recomputed and rejected the same step, so the pool would have been frozen. Both accumulators now wrap, matching `RewardInfo.reward_per_token_stored`, and a pending fee larger than `u64::MAX` is clamped instead of failing.
- `PoolMetrics` and `PositionMetrics` totals previously rejected growth past their upper limit, which would have failed every swap on the pool and every fee claim on the position. These counters now wraps like `PoolMetrics.total_position` and `UserRewardInfo.total_claimed_rewards`.

## cp_amm [0.2.4][#PR 225](https://github.com/MeteoraAg/damm-v2/pull/225)

### Added

- Added `Config.permission`. Only private configs, meaning those with a `pool_creator_authority`, can hold permissions. The only permission so far is `CreatePoolWithoutMintValidation`, which lets `initialize_pool` and `initialize_pool_with_dynamic_config` skip the standard mint validation for trusted configs. The Token-2022 wrapped SOL is still rejected under this permission, use the SPL wrapped SOL instead.

### Changed

- `create_config` and `create_dynamic_config` take a new trailing `permission: u128` field.

### Breaking Changes

- `EvtCreateConfig` and `EvtCreateDynamicConfig` include the new `permission` field.

## cp_amm [0.2.3][#PR 219](https://github.com/MeteoraAg/damm-v2/pull/219)

### Deprecated

- Deprecated `BaseFeeMode::RateLimiter`. New configs and new pools can no longer be created with `BaseFeeMode::RateLimiter`. Existing configs with `BaseFeeMode::RateLimiter` can no longer be used to create new pools.
- Existing pools with `BaseFeeMode::RateLimiter` are unaffected. Operators can still call `fix_pool_fee_params`, `fix_config_fee_params` and `update_pool_fees` on existing pools and configs with `BaseFeeMode::RateLimiter`.

### Removed

- Removed deprecated endpoints `claim_protocol_fee` and `zap_protocol_fee`.

### Fixed

- In `CollectFeeMode::Compounding` pools, the claiming fee generated by the `DEAD_LIQUIDITY` share is no longer stranded in the vault. It is settled into `Pool.protocol_b_fee` on every `claim_protocol_fee2`, tracked by the new `Pool.dead_liquidity_fee_checkpoint` field. Only the claiming fee (the `10_000 - compounding_fee_bps` portion of the trading fee) accrues to the protocol, whereas the `DEAD_LIQUIDITY` share of compounding fees intentionally remains in the reserve, benefiting LPs and traders. `PoolMetrics.total_lp_b_fee` and `PoolMetrics.total_protocol_b_fee` are left untouched since they are monotonically increasing counters. Note: actual protocol receipts = total_protocol_b_fee + settled dead-liquidity fee

## cp_amm [0.2.2][#PR 210](https://github.com/MeteoraAg/damm-v2/pull/210)

### Added

- Added support for NFT delegates to manage positions. The following endpoints can now be signed by a delegate if the owner has granted them permission: `claim_position_fee`, `claim_reward`, `add_liquidity`, `remove_liquidity`, `remove_all_liquidity`, `lock_position`, `lock_inner_position`, `permanent_lock_position`. Note: the `close_position`, `split_position`, and `split_position2` endpoints remain callable by the owner only.
- Added new endpoint `update_delegate_permission` to set the permission bitmask on `Position.delegate_permission`. Pass `permission = 0` to clear all permissions. Callers are responsible for managing the SPL token delegate via SPL `Approve` / `Revoke` separately. The bitmask supports 8 permissions: `AddLiquidity`, `RemoveLiquidity`, `RemoveLiquidityToOwner`, `ClaimPositionFee`, `ClaimPositionFeeToOwner`, `ClaimReward`, `ClaimRewardToOwner`, `LockPosition`.
- Added new endpoint `withdraw_dead_liquidity_reward` allowing the funder to recover the unowned `DEAD_LIQUIDITY` reward share of a `CollectFeeMode::Compounding` pool at any time, without waiting for the reward campaign to end. This share is tracked by the new `dead_liquidity_reward_checkpoint` field in the Pool `RewardInfo`.

### Changed

- Renamed the signer account from `owner` to `signer`, now that the signer may be a delegate, in the following endpoints: `claim_position_fee`, `claim_reward`, `add_liquidity`, `remove_liquidity`, `remove_all_liquidity`, `lock_position`, `lock_inner_position`, `permanent_lock_position`.

### Breaking Changes

- The following endpoints previously rejected unauthorized signers with Anchor's `ConstraintTokenOwner` (2015) and now reject with `PoolError::InvalidAuthority` (6053), `PoolError::InvalidPermission` (6054), or `PoolError::DelegatedAmountNonZero` (6070): `claim_position_fee`, `claim_reward`, `add_liquidity`, `remove_liquidity`, `remove_all_liquidity`, `lock_position`, `lock_inner_position`, `permanent_lock_position`.

## cp_amm [0.2.1][#PR 200](https://github.com/MeteoraAg/damm-v2/pull/200)

### Added

- Added an endpoint `claim_protocol_fee2` that requires `protocol_fee_authority` as the signer instead of an operator. Additionally, only one of the pool tokens can be claimed per instruction call.

### Changed

- Update anchor version to 1.0.2.
- Operator endpoint `update_pool_fees` now supports updating `compounding_fee_bps` for pools with `CollectFeeMode::Compounding`

### Deprecated

- Deprecated `claim_protocol_fee` and `zap_protocol_fee` endpoints in favour of using `claim_protocol_fee2` through the `protocol_fee` wrapper program.

### Breaking Changes

- Operator endpoint `update_pool_fees`'s argument `UpdatePoolFeesParameters` now includes `compounding_fee_bps: Option<u16>`, which breaks deserialization for clients built against the old IDL.

## cp_amm [0.2.0][#PR 187](https://github.com/MeteoraAg/damm-v2/pull/187)

### Added

- Pool now will track reserves balances `(token_a_amount, token_b_amount)` if `pool.layout_version == 1`. For pool layout_version 0, operator can call the new endpoint `fix_pool_layout_version` to pump pool version.
- Add a new `collect_fee_mode (Compounding)`, in the new collect fee mode, fee will be collected in quote token, and a percentage of fee (configurable) will be added in reserves for compounding. In the new collect fee mode, the pool doesn't have concentrated price range, instead following constant-product formula `token_a_amount * token_b_amount = constant`.
- Endpoints `create_config`, `initialize_customizable_pool` and `initialize_pool_with_dynamic_config` will allow user to create pool with `collect_fee_mode == Compounding`, and config for `compounding_fee_bps`.

### Changed

- Related to event `EvtSwap2`, in `swap_result` field, `partner_fee` will be replaced by `compounding_fee`, now total_trading_fee will be calculated as `swap_result.claiming_fee + swap_result.compounding_fee`

### Removed

- Removed `partner` field from Pool struct
- Removed unused `partner_fee` feature and the `claim_partner_fee` endpoint

### Breaking Changes

- Quote function will be changed by the new fee mode

## cp_amm [0.1.8][PR #177](https://github.com/MeteoraAg/damm-v2/pull/177)

### Added

- New endpoint `fix_pool_params` and `fix_config_fee_params` to allow `operator` to fix invalid scheduler params that causes blocking operation on `update_pool_fees` endpoint.
- New endpoint `lock_inner_position`, that allow to vest liquidity without external `Vesting` account for better composability.

### Changed

- Endpoint `split_position` and `split_position2` will split `InnerVesting` of the `Position` account

## cp_amm [0.1.7] [PR #124](https://github.com/MeteoraAg/damm-v2/pull/167)

### Added

- New endpoint `zap_protocol_fee` that allow operator to claim protocol fees and zap out to SOL/USDC or other token in pool and send to treasury address

### Changed

- Allow whitelisted program to bypass stack height check for rate limiter enabled pool

## cp_amm [0.1.6] [PR #124](https://github.com/MeteoraAg/damm-v2/pull/124)

### Added

- Add 2 new modes for base fee: fee by marketcap linear and fee by marketcap exponential, fee will be reduced when current price increases from initial price
- Add new endpoint `create_operator_account` and `close_operator_account`that allows admin to manage different operator accounts
- Add new account `Operator`, that would stores `whitelisted_address` as well as their operational permissions
- Add new endpoint `update_pool_fees` that allows operators to update pool fees (both base fee and dynamic fee) for specific pools.

### Changed

- Remove constraints for quote tokens (SOL/USDC), affected endpoints: `initialize_pool_with_dynamic_config` and `initialize_customizable_pool`
- Update current pool version to 1, that changes max fee of new created pools to 99%
- Implement no-sdt (pinocchio) for swap and swap2 endpoint, that reduces CU for those functions. Before optimization: 47k, after optimization: 30k

### Removed

- Remove feature `devnet` when building program

### Breaking Changes

- Quote function will be changed by 2 new fee modes.
- All admin endpoints now will requires `whitelisted_address` and `operator` instead of raw admin account. Those affected endpoints: `close_claim_fee_operator`, `close_config`, `create_claim_fee_operator`, `close_token_badge`, `create_dynamic_config`, `create_static_config`, `create_token_badge`, `initialize_reward`, `set_pool_status`, `update_reward_duration`, `update_reward_funder`
- Event `EvtSwap`, `EvtRemoveLiquidity` and `EvtAddLiquidity` are removed.

## cp_amm [0.1.5] [PR #122](https://github.com/MeteoraAg/damm-v2/pull/122)

### Added

- Allow partner to config another mode for base fee, called rate limiter. With the mode is enable, fee slope will increase if user buy with higher amount. The rate limiter mode is only available if collect fee mode is in token b token only, and when user buy token (not sell). Rate limiter doesn't allow user to send multiple swap instructions (or CPI) to the same pool in 1 transaction
- Add new endpoint `swap2`, that includes 3 `swap_mode`: 0 (ExactIn), 1 (PartialFill) and 2 (ExactOut)
- Emit new event in 2 swap endpoints `EvtSwap2`, that includes more information about `reserve_a_amount`, `reserve_b_amount`
- Emit new event `EvtLiquidityChange` when user add or remove liquidity

### Changed

- Support permissionless for token2022 with transfer hook extension if both transfer hook program and transfer hook authority have been revoked

### Deprecated

- Event `EvtSwap`, `EvtRemoveLiquidity` and `EvtAddLiquidity` are deprecated

### Fixed

- Using `saturating_sub` instead of `safe_sub` for `elapsed` calculation

### Breaking Changes

- In swap instruction, if rate limiter is enable, user need to submit `instruction_sysvar_account` in remaining account, otherwise transaction will be failed
- Quote function can be changed by rate limiter

## cp_amm [0.1.4]

### Added

- Add new endpoint `split_position2` that allows position's owner to split position with better resolution

### Breaking Changes

- `split_position` will not emit event `EvtSplitPosition`, instead of emitting event `EvtSplitPosition2`

## cp_amm [0.1.3]

### Added

- Add new endpoint `split_position` that allows position's owner to split position.

### Changed

- Loosen protocol and partner fee validation on program
- Optimize for pool authority seed calculation
- Make swap fields public
- Update quote function in sdk, add a condition for swap enabled

### Breaking Changes

- `EvtInitializeReward` emit more fields: `creator`, `reward_duration_end`, `pre_reward_rate` and `post_reward_rate`

## cp_amm [0.1.2]

### Added

- New endpoint for admin to close token badge `close_token_badge`
- Pool state add a new field `creator`, that records address for pool creator

### Changed

- Allow pool creator to initialize reward at index 0 permissionlessly
- Endpoint `update_reward_duration` update `admin` account to `signer` account
- Endpoint `update_reward_funder` update `admin` account to `signer` account
- Some bug fixs from audtior

### Breaking Changes

- Endpoint `claim_protocol_fee` add new parameters `max_amount_a` and `max_amount_b` to limit number of tokens to claim from a pool
- Endpoint `initialize_reward` update `admin` account to `signer` account, and add `payer` account in instruction
- Endpoint `claim_reward` requires new parameter `skip_reward`, when user submit instruction with that flag, then if `reward_vault` is frozen, user can still reset pending rewards

## cp_amm [0.1.1]

### Added

- New endpoint for admin to create a dynamic config key
- New endpoint to create pool from a dynamic config key
- Config state add a new field config_type, that defines static config or dynamic config

### Changed

- Change parameters for endpoint create_config
