//! Check that the published hashes match the modules installed by the IC.
use std::{fs, path::Path};

use candid::{Principal, encode_one};
use pocket_ic::PocketIc;

#[test]
#[ignore = "requires ./scripts/build.sh and PocketIC"]
fn release_module_hashes() -> Result<(), Box<dyn std::error::Error>> {
    let artifacts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../artifacts");
    let checksums = fs::read_to_string(artifacts.join("SHA256SUMS"))?;
    let pic = PocketIc::new();
    let controller = Some(Principal::self_authenticating(b"release-test"));

    for file in ["archive_token.wasm.gz", "archive_swap.wasm.gz", "swap.wasm.gz"] {
        let module = fs::read(artifacts.join(file))?;
        let id = pic.create_canister_with_settings(controller, None);
        pic.install_canister(id, module, encode_one(None::<()>)?, controller);
        let status = pic.canister_status(id, controller).map_err(|err| err.reject_message)?;
        let hash = hex::encode(status.module_hash.ok_or("missing module hash")?);
        let expected = format!("{hash}  {file}");
        assert!(
            checksums.lines().any(|line| line == expected),
            "Missing from SHA256SUMS: {expected}"
        );
    }
    Ok(())
}
