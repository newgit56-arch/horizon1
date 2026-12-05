//! Attack-strength reads for native mods. Client mods read their own charge through
//! `ClientHost::local_attack_strength_scale(partial)`; server mods read a player through
//! `PlayerRef::attack_strength_scale(partial)`. Both use the same vanilla ticker, effective
//! main-hand speed and partial-tick calculation as `Player.getAttackStrengthScale(partial).`
//! `Player.getAttackStrengthScale(partial)`, the charge `Player.attack` reads
//! at its start (`attack_entity` fires before that, and before the swing
//! resets the ticker). Reads return None for a stale handle or a player who
//! isn't online here; a resting guest reads its saved body.
use super::Game;
use super::native_server::PlayerRead;
use horizon_client::attack_strength::{BASE_ATTACK_SPEED, delay};
use mod_api::PlayerRef;

impl Game<'_> {
    /// Exact local-client `Player.getAttackStrengthScale(partial)`, using
    /// the same ticker and effective main-hand speed as the vanilla HUD/attack.
    pub(super) fn local_attack_strength_scale(&self, partial: f32) -> Option<f32> {
        if self.is_logical_server() || !partial.is_finite() {
            return None;
        }
        self.player.as_ref()?;
        if self.legacy_rules() {
            Some(1.0)
        } else {
            self.attack_strength_scale_at(partial)
        }
    }

    /// The local player's exact vanilla fall distance, not a position-history estimate.
    pub(super) fn local_fall_distance(&self) -> Option<f64> {
        if self.is_logical_server() {
            return None;
        }
        Some(self.player.as_ref()?.fall_distance)
    }

    /// Vanilla's local critical-hit gate at the same partial tick used by Player.attack.
    pub(super) fn local_critical_hit_eligible(&self) -> Option<bool> {
        if self.is_logical_server() {
            return None;
        }
        let player = self.player.as_ref()?;
        Some(
            player.fall_distance > 0.0
                && !player.ground.on_ground
                && !player.on_climbable
                && !player.fluids.was_touching_water
                && !player.is_passenger
                && self.potions.effects.get("blindness").is_none()
                && self.local_attack_strength_scale(0.5).is_some_and(|scale| scale > 0.9),
        )
    }

    /// `Player.getAttackStrengthScale(partial)` for `player`.
    /// Returns `None` for a non-finite partial tick; finite partials are not restricted.
    pub(in crate::game) fn player_attack_strength_scale(
        &self,
        player: PlayerRef,
        partial: f32,
    ) -> Option<f32> {
        if !partial.is_finite() {
            return None;
        }
        let read = self.player_handle_read(player)?;
        // 1.8.9 had no attack cooldown.
        if self.legacy_rules() {
            return Some(1.0);
        }
        Some(match read {
            PlayerRead::Acting { .. } => return self.attack_strength_scale_at(partial),
            PlayerRead::Guest(guest) => {
                let (ticks, item) = self
                    .lan
                    .as_ref()?
                    .play
                    .get(&guest.conn)
                    .map_or((0, None), |play| (play.attack_ticks(), play.attack_item()));
                let speed = guest_attack_speed(self, guest, item);
                ((ticks as f32 + partial) / delay(speed)).clamp(0.0, 1.0)
            }
        })
    }
}

/// `Game.main_hand_attack_speed` for a guest between turns: its saved body's
/// attack speed base, the main-hand item of its last tick, and its effects'
/// modifiers.
fn guest_attack_speed(
    game: &Game<'_>,
    guest: &horizon_client::lan::guest::Guest,
    item: Option<&str>,
) -> f64 {
    let base = guest
        .motion
        .as_ref()
        .and_then(|player| {
            let key = player.attributes.key("minecraft:attack_speed")?;
            let handle = player.attributes.lookup(Some(&key))?;
            player
                .attributes
                .instance(&handle)
                .ok()
                .map(|value| value.base_value())
        })
        .unwrap_or(BASE_ATTACK_SPEED);
    let value = base
        + item
            .and_then(|id| game.items().get(id))
            .map_or(0.0, |info| f64::from(info.attack_speed));
    game.sanitize_attack_speed(
        guest
            .effects
            .modifiers()
            .into_iter()
            .filter(|modifier| modifier.0 == "minecraft:attack_speed")
            .fold(value, |value, modifier| value * (1.0 + modifier.2)),
    )
}
