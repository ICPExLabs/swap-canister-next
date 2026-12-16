# Swap Canister Project

## Project Overview

This project involves multiple smart contracts (canisters), primarily the **Swap Canister**, the **Token Archive Canisters** and the **Swap Archive Canisters**, which handle token swaps, liquidity management, data archiving, and more. The project strictly follows Rust best practices:

- No unsafe code
- Comprehensive documentation
- Strict checks for `Send` safety in async code
- Static code analysis rules are enforced

---

## Reproduce a release

Start from a clean checkout of the exact release commit. Run these commands at the repository root with Bash and Docker Buildx. ARM hosts need Linux/amd64 emulation. The first build downloads the toolchain and locked dependencies.

```sh
git rev-parse HEAD
./scripts/build.sh
cat artifacts/SHA256SUMS
```

On macOS, [OrbStack](https://docs.orbstack.dev/docker/) provides Docker and Buildx. When the selected Docker context is `orbstack`, the script starts OrbStack if needed and waits for Docker to be ready. To select it for one command without changing your default context, run `DOCKER_CONTEXT=orbstack ./scripts/build.sh`. The same setting works with `--verify` and `dfx build`.

The release files are `artifacts/archive_token.wasm.gz`, `artifacts/archive_swap.wasm.gz` and `artifacts/swap.wasm.gz`. Publish the full Git commit ID and `SHA256SUMS` alongside them. To check a deployed module, compare its **Module hash** (ignoring a leading `0x`) with the matching entry for the **compressed** file in your local manifest.

```sh
dfx canister info --network ic swap
dfx canister info --network ic archive_token
dfx canister info --network ic archive_swap
```

The [build environment](Dockerfile) pins the Linux/amd64 Rust image by digest and checks the downloads of `protoc` and `ic-wasm`. Cargo fetches dependencies using `Cargo.lock`, then builds offline. The [build script](scripts/build-wasm.sh) checks the generated Candid interfaces against the committed files, shrinks each module and uses gzip without timestamps or filenames. Both archives are built first because Swap embeds their compressed bytes.

`dfx build` uses the same script. Keep `gzip` disabled in `dfx.json` to preserve the exact bytes. The native PocketIC scripts under `canisters/swap/tests/` produce separate development files in `sources/`. A change to this build process can change module hashes even if the canister logic is unchanged.

### Verify before publishing

```sh
# Compile twice without reusing compiled objects and compare all three files byte for byte.
./scripts/build.sh --verify

# Check that dfx preserves each release file without deploying it.
for name in archive_token archive_swap swap; do
    dfx build --check "$name" || exit 1
    cmp "artifacts/$name.wasm.gz" ".dfx/local/canisters/$name/$name.wasm.gz" || exit 1
done

# Optional installation check with local Rust, protoc and PocketIC.
cargo test --locked -p swap --test release-hash -- --ignored
```

See the [IC guide to reproducible builds](https://docs.internetcomputer.org/guides/canister-management/reproducible-builds/) and the [DFINITY IC build process](https://github.com/dfinity/ic#building-the-code).

---

## Key Features

### Swap Canister

1. **Token Pair Liquidity Management**

   Add liquidity to token pairs via `pair_liquidity_add`.
   Before adding, the system checks whether the user has enough balance using `tokens_balance_of`.

2. **Token Pair Pool Query**

   Query all token pair pools via `pairs_query`.

3. **Token Pair Pool Creation**

   Create new pools using `pair_create`.

4. **Fee Configuration Query**

   Use `pair_query` to check the fee-receiving account.

5. **Permission Management**

   Use `permission_query` to query current permission holders and `permission_update` to update them.

6. **Pause/Resume Management**

   Use `pause_query` to check pause status and `pause_replace` to update it.

7. **Scheduler Management**

   Query and update scheduling data via `schedule_find` and `schedule_replace`.

8. **Refresh a token fee**

   When a ledger changes its transfer fee, an operator with `BusinessConfigCustomToken` can call `config_token_fee_refresh` with the ledger principal. For example, to refresh GOLDAO, first verify the target Swap canister for the selected network.

   ```sh
   dfx canister id --network ic swap
   dfx canister call --network ic swap config_token_fee_refresh '(principal "tyyy3-4aaaa-aaaaq-aab7a-cai")'
   ```

   The method reads `icrc1_fee` and returns the effective fee in base units. The value applies to deposits, withdrawals and fee-bearing internal transfers. Failed calls and zero fees leave the previous value unchanged. Refreshed fees for preset and custom tokens survive upgrades. Internal LP tokens have no ledger to refresh.

---

### Archive Canisters

1. Token Archive Canister handles archiving and retrieving historical token-related data.

2. Swap Archive Canister handles archiving and retrieving historical swap-related data.

---

## Code Structure

### Swap Canister

- `services`: Canister interface definitions
- `utils`: Utility functions
- `types`: All type definitions
- `stable`: Stable storage and migration logic
- `business`: business logic
- `common`: Common shared types and utilities (must be last due to candid interface)

### Archive Canisters

- `types`: Type definitions
- `stable`: Stable storage logic
- `business`: Business logic for archive
- `http`: Archive-related HTTP module
- `common`: Shared types and candid interface

---

## Code Standards

- `#![deny(unsafe_code)]`: No unsafe Rust allowed
- `#![deny(missing_docs)]`: Enforce documentation for all public items
- `#![warn(rustdoc::broken_intra_doc_links)]`: Warn on broken doc links
- `#![warn(clippy::future_not_send)]`: Warn on `!Send` futures
- `#![deny(clippy::unwrap_used)]`, `expect_used`, `panic`: Disallow panic-prone code

---

## Common Function Examples

### Check Token Balance

Function: `token_balance_of(token, account)`

- Ensures the token balance of a user is sufficient before proceeding with an operation.
- Returns a `BusinessError::insufficient_balance` if not enough.

### Add Liquidity to Token Pair

Function: `pair_liquidity_add(args, retries)`

- Adds token0/token1 to a specified pool.
- Returns the amount of liquidity added and actual token amounts consumed.
- Refreshes certified data afterward.

### Swap tokens

Function: `pair_swap_exact_tokens_for_tokens(args, retries)`

- Swap tokens.
- Returns the amount of each tokens changed.

---

## Contributing

If you'd like to contribute:

1. Fork the repository
2. Create a feature branch:
   `git checkout -b feature/your-feature-name`
3. Commit your changes:
   `git commit -m 'Add some feature'`
4. Push the branch:
   `git push origin feature/your-feature-name`
5. Open a Pull Request

---

## License

This project is licensed under the **Business Source License**.
For details, refer to the `LICENSE` file.
