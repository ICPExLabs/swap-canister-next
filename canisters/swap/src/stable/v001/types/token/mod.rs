use std::collections::HashMap;

mod preset;

use preset::PRESET_TOKENS;

use super::*;

#[derive(Serialize, Deserialize)]
pub struct Tokens {
    #[serde(skip, default = "init_custom_tokens")]
    stable_custom_tokens: StableBTreeMap<CanisterId, TokenInfo>,
    #[serde(skip)]
    custom_tokens: Option<HashMap<CanisterId, TokenInfo>>,
    // Only preset fees that differ from the compiled defaults need upgrade storage.
    #[serde(default)]
    preset_fee_overrides: HashMap<CanisterId, Nat>,
    frozen_tokens: HashSet<CanisterId>, // frozen token
}
impl Default for Tokens {
    fn default() -> Self {
        Self {
            stable_custom_tokens: init_custom_tokens(),
            custom_tokens: Default::default(),
            preset_fee_overrides: Default::default(),
            frozen_tokens: Default::default(),
        }
    }
}

impl Tokens {
    fn get_stable_custom_tokens(&self) -> HashMap<CanisterId, TokenInfo> {
        let mut custom_tokens = HashMap::with_capacity(self.stable_custom_tokens.len() as usize);
        for token in self.stable_custom_tokens.values() {
            custom_tokens.insert(token.canister_id, token);
        }
        custom_tokens
    }
    fn load_stable_custom_tokens(&mut self) {
        if self.custom_tokens.is_some() {
            return;
        }
        self.custom_tokens = Some(self.get_stable_custom_tokens());
    }
    pub fn get_preset_tokens(&self) -> &HashMap<CanisterId, TokenInfo> {
        &PRESET_TOKENS
    }
    pub fn get_custom_tokens(&self) -> Cow<'_, HashMap<CanisterId, TokenInfo>> {
        if let Some(custom_tokens) = &self.custom_tokens {
            return Cow::Borrowed(custom_tokens);
        }
        let custom_tokens = self.get_stable_custom_tokens();
        Cow::Owned(custom_tokens)
    }
    pub fn query_custom_tokens(&mut self) -> Cow<'_, HashMap<CanisterId, TokenInfo>> {
        self.load_stable_custom_tokens();
        self.get_custom_tokens()
    }
    pub fn get_all_tokens(&self) -> HashMap<CanisterId, Cow<'_, TokenInfo>> {
        let custom_tokens = self.get_custom_tokens();
        let mut all_tokens = HashMap::with_capacity(custom_tokens.len() + PRESET_TOKENS.len());
        match custom_tokens {
            Cow::Borrowed(custom_tokens) => {
                for token in custom_tokens.values() {
                    all_tokens.insert(token.canister_id, Cow::Borrowed(token));
                }
            }
            Cow::Owned(custom_tokens) => {
                for (_, token) in custom_tokens {
                    all_tokens.insert(token.canister_id, Cow::Owned(token));
                }
            }
        }
        for (id, preset) in PRESET_TOKENS.iter() {
            let mut token = Cow::Borrowed(preset);
            if let Some(fee) = self.preset_fee_overrides.get(id) {
                token.to_mut().fee = fee.clone();
            }
            all_tokens.insert(*id, token);
        }
        all_tokens
    }

    pub fn refresh_fee(&mut self, mut token: TokenInfo, fee: Nat) {
        if let Some(preset) = PRESET_TOKENS.get(&token.canister_id) {
            if fee == preset.fee {
                self.preset_fee_overrides.remove(&token.canister_id);
            } else {
                self.preset_fee_overrides.insert(token.canister_id, fee);
            }
        } else {
            token.fee = fee;
            self.put_custom_token(token);
        }
    }

    pub fn token_alive(&self, canister_id: &CanisterId) -> Result<(), BusinessError> {
        if self.frozen_tokens.contains(canister_id) {
            return Err(BusinessError::FrozenToken(*canister_id));
        }
        Ok(())
    }

    pub fn get_frozen_tokens(&self) -> &HashSet<CanisterId> {
        &self.frozen_tokens
    }

    pub fn frozen_token(&mut self, token: CanisterId, frozen: bool) {
        if frozen {
            self.frozen_tokens.insert(token);
        } else {
            self.frozen_tokens.remove(&token);
        }
    }

    pub fn put_custom_token(&mut self, token: TokenInfo) {
        self.stable_custom_tokens.insert(token.canister_id, token.clone());
        if let Some(custom_tokens) = self.custom_tokens.as_mut() {
            custom_tokens.insert(token.canister_id, token);
        }
    }

    pub fn remove_custom_token(&mut self, canister_id: &CanisterId) -> Option<TokenInfo> {
        let removed = self.stable_custom_tokens.remove(canister_id);
        if let Some(custom_tokens) = self.custom_tokens.as_mut() {
            custom_tokens.remove(canister_id);
        }
        removed
    }
}
