//! `LivingEntity.isBlocking` for native mods through a `LivingRef`: a player or mob
//! actively using an item with the blocks-attacks component.
use super::{Game, commands::Target};
use horizon_client::mobs::spear_use;
use mod_api::LivingRef;

impl Game<'_> {
    /// `LivingEntity.isBlocking`: the entity is actively using an item with
    /// `minecraft:blocks_attacks` in either hand. Tracked remote players use the
    /// server-synchronized living-use flags and equipment; no extra client delay is added.
    /// False while no blocking item is in use. None for unsupported or stale handles.
    pub(super) fn living_is_blocking(&self, living: LivingRef) -> Option<bool> {
        // The active-use flag is the already-processed state from the entity/player
        // update. Do not add another block-delay timer on top of that synchronized state.
        let using = match self.native_living_read_target(living)
            .or_else(|| self.native_living_remote_player_target(living))
            .or_else(|| self.native_living_remote_mob_target(living))?
        {
            Target::Player => self.using.is_some(),
            Target::Guest(conn) => self.lan.as_ref()?.play.get(&conn)?.using().is_some(),
            Target::Mob(id) => {
                let mob = self.mobs.iter().find(|m| m.id == id)?;
                spear_use::is_using_item(mob)
            }
            _ => return None,
        };
        let blocking = using
            && self.living_used_item_hand(living)
                .and_then(|hand| self.living_hand_item(living, hand))
                .is_some_and(|stack| self.blocks_attacks(&stack).is_some());
        Some(blocking)
    }

    /// A remote player's vanilla entity metadata and equipment are represented by
    /// the tracked player Mob. The API must report shield use immediately in either hand.
    #[test]
    #[ignore = "daily"]
    fn a_tracked_player_mob_reports_immediate_shield_blocking() {
        use horizon_items::equipment::{MAINHAND, OFFHAND};
        with_game(|game| {
            crate::game::native_entity_refs::tests::resolve_parts(game).unwrap();
            let kind = game.res.mob_types().get("minecraft:player").unwrap().clone();
            game.mobs.push(Mob::new(13, kind, Vec3::ZERO, 0.0));
            let player = game.living(game.entity(13).unwrap()).unwrap();
            let shield = ItemStack::new("minecraft:shield", 1);

            for (slot, off_hand) in [(MAINHAND, false), (OFFHAND, true)] {
                let index = game.mobs.iter().position(|m| m.id == 13).unwrap();
                game.mobs[index].extra.set_slot_stack(slot, Some(shield.clone()));
                game.mobs[index].extra.using_off_hand = off_hand;
                game.mobs[index].extra.using_item = 1;
                assert_eq!(
                    game.living_is_blocking(player),
                    Some(true),
                    "tracked player shield use must be visible immediately"
                );
                game.mobs[index].extra.using_item = 0;
                assert_eq!(game.living_is_blocking(player), Some(false));
            }

            let index = game.mobs.iter().position(|m| m.id == 13).unwrap();
            game.mobs[index].extra.set_slot_stack(
                OFFHAND,
                Some(ItemStack::new("minecraft:bow", 1)),
            );
            game.mobs[index].extra.using_off_hand = true;
            game.mobs[index].extra.using_item = 1;
            assert_eq!(
                game.living_is_blocking(player),
                Some(false),
                "a bow is not a blocking item"
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::native_entity_refs::tests::with_game;
    use horizon_client::items::ItemStack;
    use horizon_client::mobs::Mob;
    use horizon_core::geometry::Vec3;
    use mod_api::client::first_person::Hand;

    /// An actively raised shield is reported immediately in either hand; a bow in use,
    /// an unraised shield and a lowered one don't. No extra block-delay timer is applied.
    #[test]
    #[ignore = "daily"]
    fn a_raised_shield_is_reported_immediately_for_a_player_and_a_mob() {
        use horizon_items::equipment::OFFHAND;
        with_game(|game| {
            crate::game::native_entity_refs::tests::resolve_parts(game).unwrap();
            game.player =
                Some(horizon_client::motion::PlayerMotion::new(game.motion, Vec3::ZERO).unwrap());
            crate::game::native_entity_refs::tests::bind_local_player(game, 20, 123);
            game.screen = super::super::Screen::Playing;
            game.right = true;
            let player = game.living(game.entity(20).unwrap()).unwrap();
            let shield = ItemStack::new("minecraft:shield", 1);
            let delay = game.blocks_attacks(&shield).unwrap().delay_seconds;
            assert_eq!(delay, 0.25, "vanilla's shield");

            for hand in [Hand::Main, Hand::Off] {
                game.selected = 0;
                (game.inventory[0], game.offhand) = match hand {
                    Hand::Main => (Some(shield.clone()), None),
                    Hand::Off => (None, Some(shield.clone())),
                };
                assert_eq!(game.living_is_blocking(player), Some(false), "not raised");
                assert!(game.living_start_using_item(player, hand));
                assert_eq!(
                    game.living_is_blocking(player),
                    Some(true),
                    "{hand:?}: active shield use is immediately visible"
                );
                let hit = game.player_blocking(None, "minecraft:mob_attack", false);
                assert!(hit.is_some(), "the damage path blocks too");
                assert!(game.living_release_using_item(player));
                assert_eq!(game.living_is_blocking(player), Some(false), "lowered");
            }
            game.offhand = Some(ItemStack::new("minecraft:bow", 1));
            assert!(game.living_start_using_item(player, Hand::Off));
            for _ in 0..10 {
                game.tick_using();
            }
            assert_eq!(
                game.living_is_blocking(player),
                Some(false),
                "a bow blocks nothing"
            );

            let kind = game
                .res
                .mob_types()
                .get("minecraft:zombie")
                .unwrap()
                .clone();
            game.mobs.push(Mob::new(12, kind, Vec3::ZERO, 0.0));
            let zombie = game.living(game.entity(12).unwrap()).unwrap();
            let mob = game.mobs.len() - 1;
            game.mobs[mob].extra.set_slot_stack(OFFHAND, Some(shield));
            assert_eq!(game.living_is_blocking(zombie), Some(false));
            assert!(game.living_start_using_item(zombie, Hand::Off));
            assert_eq!(
                game.living_is_blocking(zombie),
                Some(true),
                "active shield use is immediately visible"
            );
            assert!(game.living_release_using_item(zombie));
            assert_eq!(game.living_is_blocking(zombie), Some(false));
        });
    }
}
