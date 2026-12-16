# Change Log

All notable changes to this project will be documented in this file.

## [1.1.0] - 2026-12-16

### Added

- Operators with the `BusinessConfigCustomToken` permission can call `config_token_fee_refresh` to read a token's fee from its ledger. The canister keeps the previous fee if the call fails or returns zero.
- Operators with the `BusinessConfigMaintaining` permission can inspect pending deposits with `token_pending_deposits`.
- Liquidity providers can set `liquidity_min` to require a minimum number of LP tokens when adding liquidity.
- The Docker and OrbStack build script can verify that two independent builds produce identical compressed Wasm files and SHA-256 checksums.

### Changed

- Increased the default GOLDAO fee from 0.001 to 10 GOLDAO for deposits, withdrawals and internal transfers that charge a fee.
- Deposits now call the ledger before taking the accounting lock. Pending credits survive upgrades and retry without charging the payer again.
- After five unsuccessful lock retries, the canister attempts to refund the payer and deducts the ledger fee from the deposit. If the deposit is at or below the fee, the canister keeps trying to credit the full amount.
- Deposits and withdrawals reject zero or mismatched fees before locking. Omitting the fee uses the configured positive fee.
- Updated PocketIC from 10.0.0 to 15.0.0.

### Fixed

- Enforced LP mint limits while allowing providers to withdraw all liquidity from a pool.
- Rejected the Swap canister as a swap recipient and checked pool balances before committing trades.

## [1.0.0.alpha.2] - 2025-04-21

### Added

- Token Archive Canister
- Swap Archive Canister
- Maintains Archive Canisters
- Remove useless codes

## [1.0.0.alpha.1] - 2025-04-17

### Added

- Initialize the project framework
- Token deposit and deposit and logs
- SwapV2 amm swap function and logs
- Loan triangle arbitrage
