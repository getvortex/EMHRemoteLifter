//! Which remotes come from which script, and the table returned to clients.
//!
//! There are two kinds of entries:
//! - The core fields in `build()`. If one can't be extracted, the whole
//!   request fails with a 422, so a broken mapping is noticed right away.
//! - The `EXTRA` table. If one of those can't be extracted, it is `nil` in
//!   the output and a warning is logged, so one moved remote doesn't break
//!   the rest of the config.
//!
//! To add a remote: make sure `client.lua` sends its script, then add a row
//! to `EXTRA` (or a core field below).

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use crate::extract::*;
use crate::table::{Field, Folders, Kind, make_table};

/// Where in a script's decompiled source an `EXTRA` id comes from.
#[derive(Clone, Copy, Debug)]
pub enum Source {
    /// The n-th id of `get_all_remotes` (0-based), same as `pick` below.
    Pick(usize),
    /// The n-th id of `get_all_references` (0-based). For remotes that are
    /// stored in a local before use, or only used with `:predict(`.
    Ref(usize),
}
use Source::{Pick, Ref};

/// (field name, script name from client.lua, position, how it's written)
///
/// Mapped against the real 3.16.5 client (PlaceVersion 13753). The positions
/// shift when the game adds or moves remote calls in a script, so recheck
/// them after updates.
#[rustfmt::skip]
pub const EXTRA: &[(&str, &str, Source, Kind)] = &[
    ("GenerateJoinCode",          "accessSettings",                Pick(0),  Kind::Remote),
    ("CopyJoinLink",              "accessSettings",                Pick(1),  Kind::Remote),
    ("ToggleAccessories",         "accessoriesIcon",               Pick(0),  Kind::Remote),
    ("RefreshAdAvailability",     "adController",                  Pick(0),  Kind::Remote),
    ("AdminShutdownServer",       "adminApp",                      Pick(0),  Kind::Remote),
    ("anticheat5",                "antiCheatController",           Pick(4),  Kind::Plain),
    ("BankTransfer",              "bankApp",                       Pick(0),  Kind::Function),
    ("AdminBanPlayer",            "bans",                          Pick(0),  Kind::Remote),
    ("UpdateServerPackage",       "buildingPackage",               Pick(0),  Kind::Remote),
    ("BuildingPlace",             "buildingSystem",                Pick(0),  Kind::Remote),
    ("ClearAllBuilds",            "buildingTools",                 Pick(0),  Kind::Remote),
    ("CameraShake",               "cameraController",              Pick(0),  Kind::Remote),
    ("WaistPitch",                "characterWaistMovement",        Pick(0),  Kind::Remote),
    ("CircularSawToggle",         "circularSaw",                   Pick(0),  Kind::Remote),
    ("CircularSawProgress",       "circularSaw",                   Pick(1),  Kind::Remote),
    ("FirearmAim",                "clientFirearmTool",             Pick(0),  Kind::Remote),
    ("FirearmFlashlight",         "clientFirearmTool",             Pick(1),  Kind::Remote),
    ("PoliceHelicopterSnapshot",  "clientPoliceHelicopter",        Pick(0),  Kind::Remote),
    ("VehicleHeadlights",         "clientVehicleHeadlights",       Pick(0),  Kind::Remote),
    ("VehicleHorn",               "clientVehicleHorn",             Pick(0),  Kind::Remote),
    ("ClaimCommunityReward",      "communityRewardBanner",         Pick(0),  Kind::Remote),
    ("ConsumeItem",               "consumeableTool",               Pick(0),  Kind::Remote),
    ("CriminalGearOff",           "criminalApp",                   Pick(0),  Kind::Remote),
    ("CriminalGearOn",            "criminalApp",                   Pick(1),  Kind::Remote),
    ("CuffRelease",               "cuffingSystem",                 Pick(1),  Kind::Remote),
    ("SellVehicle",               "dealership",                    Pick(2),  Kind::Remote),
    ("AcceptDelivery",            "deliverySystem",                Pick(0),  Kind::Function),
    ("OpenDeliveryMenu",          "deliverySystemController",      Pick(0),  Kind::Remote),
    ("HideDeliveryMenu",          "deliverySystemController",      Pick(1),  Kind::Remote),
    ("ShowNotification",          "driveSeatInteractable",         Pick(0),  Kind::Remote),
    ("DriveSeatEvent",            "driveSeatInteractable",         Ref(1),   Kind::Remote),
    ("ElectricalBoxRegister",     "electricalBoxClientComponent",  Pick(0),  Kind::Remote),
    ("ElectricalBoxInteract",     "electricalBoxClientComponent",  Pick(1),  Kind::Remote),
    ("ElectricalBoxCountdown",    "electricalBoxClientComponent",  Pick(2),  Kind::Remote),
    ("ElectricalBoxReset",        "electricalBoxClientComponent",  Pick(3),  Kind::Remote),
    ("ElectricalBoxRotate",       "electricalBoxInteractComponent",Pick(0),  Kind::Remote),
    ("EmergencyCall",             "emergencyApp",                  Pick(0),  Kind::Remote),
    ("StaffEsp",                  "espController",                 Pick(0),  Kind::Remote),
    ("ClaimFavoriteReward",       "favoriteRewardBanner",          Pick(0),  Kind::Remote),
    ("FireHoseSpray",             "fireHoseTool",                  Pick(0),  Kind::Remote),
    ("FlashbangHit",              "flashbangController",           Pick(0),  Kind::Remote),
    ("AdminFly",                  "flyController",                 Pick(0),  Kind::Remote),
    ("ForceFocusOff",             "focusedController",             Pick(0),  Kind::Remote),
    ("SetFocusTarget",            "focusedController",             Pick(1),  Kind::Remote),
    ("GiftPurchasePrompt",        "gamepassCard",                  Pick(0),  Kind::Remote),
    ("UpdateServerSettings",      "generalSettings",               Pick(0),  Kind::Remote),
    ("FetchGroupRoles",           "groupRolePicker",               Pick(0),  Kind::Function),
    ("ShowHint",                  "hintController",                Pick(0),  Kind::Remote),
    ("UpdatePlayerSettings",      "hintController",                Pick(1),  Kind::Remote),
    ("UpdateIncident",            "incidentController",            Pick(0),  Kind::Remote),
    ("RemoveIncident",            "incidentController",            Pick(1),  Kind::Remote),
    ("LeaveIncident",             "incidentDetails",               Pick(0),  Kind::Remote),
    ("RespondToIncident",         "incidentDetails",               Pick(1),  Kind::Remote),
    ("RequestBackup",             "incidentSystem",                Pick(0),  Kind::Remote),
    ("InteractableState",         "interactable",                  Pick(0),  Kind::Remote),
    ("DropItem",                  "itemDropSystem",                Pick(0),  Kind::Remote),
    ("ItemStoreRefill",           "itemStore",                     Pick(2),  Kind::Remote),
    ("PlaceLadder",               "ladderTool",                    Pick(0),  Kind::Remote),
    ("LightningStrike",           "lightning",                     Pick(0),  Kind::Remote),
    ("MeleeAttack",               "meleeWeaponTool",               Pick(0),  Kind::Remote),
    ("MeleeHitMarker",            "meleeWeaponTool",               Pick(1),  Kind::Remote),
    ("RemoveStreamingFocus",      "menuCameraController",          Pick(0),  Kind::Remote),
    ("AddStreamingFocus",         "menuCameraController",          Pick(1),  Kind::Remote),
    ("MessengerCreateChat",       "messengerApp",                  Pick(0),  Kind::Function),
    ("MessengerRenameChannel",    "messengerApp",                  Pick(1),  Kind::Function),
    ("MessengerLeaveChat",        "messengerApp",                  Pick(2),  Kind::Remote),
    ("MessengerAddPlayer",        "messengerApp",                  Pick(3),  Kind::Remote),
    ("MessengerRemovePlayer",     "messengerApp",                  Pick(4),  Kind::Remote),
    ("MessengerShareLocation",    "messengerApp",                  Pick(5),  Kind::Remote),
    ("SystemChatMessage",         "messengerController",           Pick(0),  Kind::Remote),
    ("AdminSetModerator",         "moderators",                    Pick(0),  Kind::Remote),
    ("RequestMoneyAd",            "moneyAdBanner",                 Pick(0),  Kind::Remote),
    ("HideNotification",          "notificationController",        Pick(1),  Kind::Remote),
    ("FetchOnlineServers",        "onlineServers",                 Ref(0),   Kind::Function),
    ("PlacePlaceable",            "placeableTool",                 Pick(0),  Kind::Remote),
    ("PlayerDataUpdate",          "playerDataController",          Pick(1),  Kind::Remote),
    ("PlayerInfoOverlay",         "playerInfoController",          Pick(0),  Kind::Remote),
    ("PlayerRank",                "playerRankController",          Pick(0),  Kind::Remote),
    ("LoadPresetBuild",           "presetBuildRow",                Pick(0),  Kind::Function),
    ("ProjectileSeed",            "projectileController",          Pick(0),  Kind::Remote),
    ("ReplicateProjectile",       "projectileController",          Pick(1),  Kind::Remote),
    ("ProjectileImpact",          "projectileController",          Pick(2),  Kind::Remote),
    ("ProjectileUnused",          "projectileController",          Pick(3),  Kind::Remote),
    ("SafeKeypadState",           "safeKeypadClientComponent",     Pick(0),  Kind::Remote),
    ("SafeKeypadSubmit",          "safeKeypadClientComponent",     Pick(1),  Kind::Remote),
    ("UseSandbag",                "sandbagTool",                   Pick(0),  Kind::Remote),
    ("LoadSavedBuild",            "savedBuildRow",                 Pick(0),  Kind::Function),
    ("OverwriteSavedBuild",       "savedBuildRow",                 Pick(1),  Kind::Function),
    ("DeleteSavedBuild",          "savedBuildRow",                 Pick(2),  Kind::Function),
    ("SaveBuild",                 "savedBuilds",                   Pick(0),  Kind::Function),
    ("LoadBuildByCode",           "savedBuilds",                   Pick(1),  Kind::Function),
    ("ServerConfig",              "serverConfigController",        Pick(0),  Kind::Remote),
    ("GetServerJoinData",         "serverDetails",                 Pick(0),  Kind::Function),
    ("ServerDetailsAction",       "serverDetails",                 Pick(2),  Kind::Function),
    ("RemoveFavoriteServer",      "serverDetails",                 Pick(3),  Kind::Remote),
    ("AddFavoriteServer",         "serverDetails",                 Pick(4),  Kind::Remote),
    ("RedeemPromoCode",           "settingsApp",                   Pick(0),  Kind::Remote),
    ("ShiftData",                 "shiftDataController",           Pick(0),  Kind::Remote),
    ("EndShift",                  "shiftMenu",                     Pick(1),  Kind::Remote),
    ("SetGiftRecipient",          "shopSystem",                    Pick(0),  Kind::Function),
    ("GiftRecipientOwnedProducts","shopSystem",                    Pick(1),  Kind::Function),
    ("ApplyCreatorCode",          "shopSystem",                    Ref(2),   Kind::Remote),
    ("SnowballHit",               "snowballController",            Pick(0),  Kind::Remote),
    ("CameraFlash",               "speedCameraController",         Pick(0),  Kind::Remote),
    ("TeleportLoadingScreen",     "startScreenController",         Pick(0),  Kind::Remote),
    ("ReturnToStartScreen",       "startScreenController",         Pick(1),  Kind::Remote),
    ("PlaceBarrierTape",          "tapeTool",                      Pick(0),  Kind::Remote),
    ("TuningRepairVehicle",       "tuningGarage",                  Pick(0),  Kind::Remote),
    ("TuningCancel",              "tuningGarage",                  Pick(1),  Kind::Remote),
    ("TuningPurchase",            "tuningGarage",                  Pick(2),  Kind::Remote),
    ("TuningBodyColor",           "tuningGarage",                  Pick(3),  Kind::Remote),
    ("TuningRimColor",            "tuningGarage",                  Pick(4),  Kind::Remote),
    ("TuningSelectOption",        "tuningGarage",                  Pick(5),  Kind::Remote),
    ("TuningLicensePlateText",    "tuningGarage",                  Pick(6),  Kind::Function),
    ("TuningEngineLevel",         "tuningGarage",                  Pick(7),  Kind::Remote),
    ("TuningBrakesLevel",         "tuningGarage",                  Pick(8),  Kind::Remote),
    ("TuningArmorLevel",          "tuningGarage",                  Pick(9),  Kind::Remote),
    ("TuningSuspensionHeight",    "tuningGarage",                  Pick(10), Kind::Remote),
    ("TuningRims",                "tuningGarage",                  Pick(11), Kind::Remote),
    ("TuningAttachment",          "tuningGarage",                  Pick(12), Kind::Remote),
    ("TurntableLadderControl",    "turnableLadderDisplay",         Pick(0),  Kind::Remote),
    ("StartTutorial",             "tutorialCard",                  Pick(0),  Kind::Remote),
    ("TutorialData",              "tutorialController",            Pick(0),  Kind::Remote),
    ("ExitTutorial",              "tutorialResumePrompt",          Pick(1),  Kind::Remote),
    ("DetachTrailer",             "vehicleApp",                    Pick(1),  Kind::Remote),
    ("VehicleSurroundingLights",  "vehicleApp",                    Pick(3),  Kind::Remote),
    ("VehicleMatrixSign",         "vehicleApp",                    Pick(4),  Kind::Remote),
    ("VehicleThrottle",           "vehicleControls",               Pick(0),  Kind::Remote),
    ("VehicleSteer",              "vehicleControls",               Pick(1),  Kind::Remote),
    ("VehicleLock",               "vehicleDisplay",                Pick(1),  Kind::Remote),
    ("VehicleIgnition",           "vehicleDrive",                  Pick(0),  Kind::Remote),
    ("VehiclePresenceLights",     "vehicleEls",                    Pick(0),  Kind::Remote),
    ("VehicleBlueLights",         "vehicleEls",                    Pick(1),  Kind::Remote),
    ("VehicleSiren",              "vehicleEls",                    Pick(2),  Kind::Remote),
    ("VehicleIndicators",         "vehicleIndicators",             Pick(0),  Kind::Remote),
    ("ConfirmPaidRefuel",         "vehicleRefuelPopup",            Pick(0),  Kind::Remote),
    ("ConfirmPaidRepair",         "vehicleRepairPopup",            Pick(0),  Kind::Remote),
    ("TowRequest",                "vehicleTowController",          Pick(0),  Kind::Remote),
    ("TowTruckBed",               "vehicleTowingMenu",             Pick(0),  Kind::Remote),
    ("TowVehicle",                "vehicleTowingMenu",             Pick(1),  Kind::Remote),
    ("TowReleaseVehicle",         "vehicleTowingMenu",             Pick(2),  Kind::Remote),
    ("TurntableLadderMode",       "vehicleTurnableLadder",         Pick(0),  Kind::Remote),
    ("ForceRadioOff",             "voiceRadioController",          Pick(0),  Kind::Remote),
    ("VoiceRadioTransmit",        "voiceRadioController",          Pick(1),  Kind::Remote),
    ("WantedPlayers",             "wantedController",              Pick(0),  Kind::Remote),
    ("WatchPlayer",               "watchController",               Pick(0),  Kind::Remote),
];

/// Builds the config table, or explains which script or remote is missing.
pub fn build(
    scripts: &HashMap<String, Arc<str>>,
    version: &str,
    weather: Option<&str>,
) -> Result<String, String> {
    let s = |name: &str| -> Result<&str, String> {
        scripts
            .get(name)
            .map(|text| &**text)
            .ok_or_else(|| format!("missing script '{name}'"))
    };
    let pick = |name: &str, index: usize| -> Result<String, String> {
        let list = get_all_remotes(s(name)?);
        list.get(index)
            .cloned()
            .ok_or_else(|| format!("{name} has {} remote(s), need #{}", list.len(), index + 1))
    };

    let networking = s("globalNetworking")?;
    let folders = Folders {
        event: event_folder(networking),
        function: function_folder(networking),
    };

    let silent_aim = get_remote(s("projectileController")?);
    let taser = get_remote(s("taserTool")?);
    let throwable = get_remote(s("throwableTool")?);
    let punch = get_remote(s("characterFists")?);
    let building_delete = pick("buildingSystem", 1)?;
    let radar_gun = get_remote(s("radarGunTool")?);
    let wanted = pick("wantedController", 1)?;
    let vehicle_damage = get_remote(s("vehicleHealth")?);
    // the client's break claim; get_remote() would return the server's rollback
    let lamp = pick("vehicleDestructible", 1)?;
    let force_reset = get_remote(s("downedDisplay")?);
    let item_store_sell = pick("itemStore", 1)?;
    let shift_start = get_remote(s("shiftMenu")?);
    let dealership_spawn = pick("dealership", 1)?;
    let police_unlock = pick("dealership", 0)?;
    // #1 has been the flashlight toggle since 3.16.5
    let reload = pick("clientFirearmTool", 2)?;
    let network_sync = get_connect_remote(s("networkSynchronizationController")?);
    let player_info = get_connect_remote(s("playerDataController")?);
    let private_server = get_connect_remote(s("reservedServerDataController")?);
    let stamina = get_connect_remote(s("characterStaminaController")?);
    let handcuff = search_component(s("handcuffsInteractable")?);
    let buy = pick("itemStore", 0)?;
    let unhold = pick("cuffingSystem", 0)?;
    let hide_inventory = pick("inventoryController", 0)?;
    let equip = pick("inventoryController", 1)?;
    let fire_bomb = pick("inventoryController", 2)?;
    let item = search_component(s("itemCollectInteractable")?);
    let money = search_component(s("moneyDropInteractable")?);
    let seat = search_component(s("driveSeatInteractable")?);
    let interact = get_connect_remote(s("interactable")?);
    let bank_money = search_component(s("moneyCollectInteractable")?);
    let anticheat: Vec<String> = (0..4)
        .map(|i| pick("antiCheatController", i))
        .collect::<Result<_, _>>()?;
    let functions = get_all_functions(s("enterJoinCode")?);
    let [request_rsd, join_rsd] = match functions.get(..2) {
        Some([a, b]) => [a.clone(), b.clone()],
        _ => return Err(format!("failed to extract client functions: {functions:?}")),
    };
    let [ac1, ac2, ac3, ac4] = <[String; 4]>::try_from(anticheat).unwrap();

    let mut fields = vec![
        Field::remote("SilentAimRemote", silent_aim),
        Field::remote("TeaserShootRemoteEvent", taser),
        Field::remote("WerfRemoteEvent", throwable),
        Field::remote("PunchRemoteEvent", punch),
        Field::remote("RadarFarm", radar_gun),
        Field::remote("LampDamageEvent", lamp),
        Field::plain("VehicleDamageEvent", vehicle_damage),
        Field::remote("ForceReset", force_reset),
        Field::remote("EquipRemoteEvent", equip),
        Field::plain("HideInventoryChanged", hide_inventory),
        Field::remote("fireBombRemoteEvent", fire_bomb),
        Field::remote("robRemoteEvent", interact),
        Field::remote("Reload", reload),
        Field::remote("sellRemoteEvent", item_store_sell.clone()),
        Field::remote("sellFarmShop", item_store_sell.clone()),
        Field::remote("sellToolShop", item_store_sell.clone()),
        Field::remote("sellFuelStation", item_store_sell),
        Field::remote("buyRemoteEvent", buy),
        Field::remote("PoliceShift", shift_start),
        Field::remote("PoliceSpawnVehicle", dealership_spawn),
        Field::remote("PoliceUnlock", police_unlock),
        Field::remote("Unhold", unhold),
        Field::remote("IncomingServerTick", network_sync),
        Field::remote("BuildingDelete", building_delete),
        Field::plain("anticheat1", ac1),
        Field::plain("anticheat2", ac2),
        Field::plain("anticheat3", ac3),
        Field::plain("anticheat4", ac4),
        Field::plain("moneycollectionReg", money),
        Field::plain("moneycollection", bank_money),
        Field::plain("itemcollection", item),
        Field::plain("cuff", handcuff),
        Field::plain("seat", seat),
        Field::remote("InfStamina", stamina),
        Field::remote("IncomingPlayerInfoServerEvent", player_info),
        Field::remote("IncomingPrivateServerEvent", private_server),
        Field::remote("WantedData", wanted),
        Field::remote("Weather", weather.map(str::to_owned)),
        Field::plain("Version", version.to_owned()),
        Field::function("RequestReservedServerData", request_rsd),
        Field::function("JoinReservedServer", join_rsd),
    ];
    fields.extend(extra_fields(scripts));

    Ok(make_table(&fields, &folders))
}

/// Resolves the `EXTRA` table. Anything missing becomes `nil` with a warning.
fn extra_fields(scripts: &HashMap<String, Arc<str>>) -> Vec<Field> {
    let mut remotes: HashMap<&str, Vec<String>> = HashMap::new();
    let mut references: HashMap<&str, Vec<String>> = HashMap::new();
    let mut missing_scripts = BTreeSet::new();
    let mut missing_ids = Vec::new();

    let fields = EXTRA
        .iter()
        .map(|&(name, script, from, kind)| {
            let value = match scripts.get(script) {
                None => {
                    missing_scripts.insert(script);
                    None
                }
                Some(text) => {
                    let found = match from {
                        Pick(i) => remotes.entry(script).or_insert_with(|| get_all_remotes(text)).get(i),
                        Ref(i) => references.entry(script).or_insert_with(|| get_all_references(text)).get(i),
                    };
                    if found.is_none() {
                        missing_ids.push(format!("{name} ({script} {from:?})"));
                    }
                    found.cloned()
                }
            };
            Field { name, value, kind }
        })
        .collect();

    if !missing_scripts.is_empty() {
        log::warn!("extra remotes: scripts not sent: {}", missing_scripts.into_iter().collect::<Vec<_>>().join(", "));
    }
    if !missing_ids.is_empty() {
        log::warn!("extra remotes: not found: {}", missing_ids.join(", "));
    }
    fields
}
