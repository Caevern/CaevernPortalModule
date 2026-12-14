use std::format;

use caevern_sdk::{
    game::{self, log},
    networking,
    objects::{object::Object, player::Player},
};

static mut PORTAL: Option<Object> = None;
static mut PLAYER: Option<Player> = None;
static mut IS_CHECKING_CACHE: bool = false;
static mut IS_CACHED: bool = false;

#[unsafe(no_mangle)]
pub extern "C" fn init() {
    log("Initializing Portal Module");

    let portal = game::get_element_by_name("portal");
    let player = game::get_local_player();

    if let Some(portal) = portal {
        log(&format!("Portal ID: {}", portal.get_id()));

        let portal_tags = portal.get_tags();
        let portal_destination: usize = portal_tags
            .iter()
            .find_map(|tag| tag.strip_prefix("world_")?.parse::<usize>().ok())
            .unwrap_or(0);

        unsafe {
            IS_CHECKING_CACHE = true;
        }
        let is_world_cached = networking::is_world_cached(portal_destination);
        unsafe {
            IS_CHECKING_CACHE = false;
        }
        if is_world_cached {
            unsafe {
                IS_CACHED = true;
            }
        } else {
            networking::cache_world(portal_destination);
        }

        unsafe {
            PORTAL = Some(portal);
        }
    } else {
        log("No portal found");
    }

    unsafe {
        PLAYER = Some(player);
    }

    log("Portal Module has started");
}

#[unsafe(no_mangle)]
pub extern "C" fn update(_dt: f32) {
    let portal = unsafe { PORTAL };
    let player = unsafe { PLAYER };

    if let Some(portal) = portal
        && let Some(player) = player
    {
        let portal_position = portal.get_position();
        let player_position = player.get_position();

        let portal_tags = portal.get_tags();
        let portal_destination: usize = portal_tags
            .iter()
            .find_map(|tag| tag.strip_prefix("world_")?.parse::<usize>().ok())
            .unwrap_or(0);

        if !unsafe { IS_CACHED } && !unsafe { IS_CHECKING_CACHE } {
            unsafe {
                IS_CHECKING_CACHE = true;
            }
            let is_world_cached = networking::is_world_cached(portal_destination);
            unsafe {
                IS_CHECKING_CACHE = false;
            }
            if is_world_cached {
                unsafe {
                    IS_CACHED = true;
                }
            } else {
                return;
            }
        }

        let distance = (portal_position.0 - player_position.0).abs()
            + (portal_position.2 - player_position.2).abs();

        if distance < 0.5 {
            log(&format!(
                "Player is near the portal, connecting to server {}",
                portal_destination
            ));
            networking::connect(portal_destination);
        }
    }
}
