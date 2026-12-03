# EMH Remote Documentation
## How the networking layer works

- Library: `@flamework/networking` (roblox-ts). Declarations live in `ReplicatedStorage.Code.modules.networking`, which exports `ClientEvents` (164 entries) and `ClientFunctions` (20 entries).
- Event names are obfuscated at build time: every key in `ClientEvents`/`ClientFunctions` is a GUID, and that GUID is also the remote's `Name` and its `id` attribute.
- Instances: events → `ReplicatedStorage.KOx.<guid>` (161 `RemoteEvent` + 3 `UnreliableRemoteEvent`); functions → `ReplicatedStorage.V6r.<guid>` (20 `RemoteEvent`). Remotes are resolved by `GetAttribute("id")`, not by name.
- Client → server (event): `ClientEvents[id](...)`, `ClientEvents[id]:fire(...)` → `remote:FireServer(...)`. Arguments are passed through unchanged (no wrapping).
- Server → client (event): `ClientEvents[id]:connect(fn)` → `OnClientEvent` → middleware → internal BindableEvent → `fn(...)`.
- Functions: `ClientFunctions[id](...)` / `:invoke(...)` → `FireServer(requestId, ...)`; the server replies on the same remote with `(requestId, errorCode, result)`; the call returns a Promise. `requestId` is a per-function counter starting at 0.
- Server validates incoming args with `@rbxts/t` guards (`disableIncomingGuards` = false).
- Separate from Flamework: `ReplicatedStorage.Code.rbxts_include.node_modules.@rbxts.centurion.out.shared.remotes` (`SyncStart`, `SyncDispatch`, 1 RemoteFunction) belong to the Centurion command framework.

## Conventions in this document

- **Dir**: `C→S` = client fires the server; `S→C` = client listens for server; `INV` = client invokes a remote function (Promise result).
- **Line**: line in the Potassium decompile of that script (order of appearance in the script).
- **Args**: decompiled expressions; `self` = the component/controller instance (`uN` in the decompile).
- Script paths: `PS.` = `Players.LocalPlayer.PlayerScripts.Code.`, `RS.` = `ReplicatedStorage.Code.`
- Remote IDs are given in full; the first 8 hex chars are unique and are used as a short name in prose.

---

## Call sites by script

### PS.components.clientPoliceHelicopter
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 72 | `bc6b0067-8e8b-4122-a966-460d941aa47f` (unreliable) | S→C | `(position, velocity, timestamp)` | Receives police helicopter physics snapshots; feeds `setSnapshot` for interpolation. |

### PS.components.firearm.clientFirearmTool
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 351 | `ef07dc2f-093e-471e-b05b-78a02686962f` | C→S | `(tool, false)` | `setAiming`: stop aiming down sights. |
| 2 | 381 | `ef07dc2f-093e-471e-b05b-78a02686962f` | C→S | `(tool, true)` | `setAiming`: start aiming down sights. |
| 3 | 496 | `61f39306-ac15-4ca4-b5e1-67cc266dece2` | C→S | `(tool, flashlightEnabled: boolean)` | `onLightInput`: toggle weapon-mounted flashlight (client-predicted state). |
| 4 | 569 | `5698273a-98ce-457e-bef9-a0d0d2652cd6` | C→S | `(tool)` | `onReloadInput`: request reload; client then plays reload timing from Mag/Ammo attributes. |

### PS.components.robberies.electricalBox.electricalBoxClientComponent
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 54 | `1424579e-9d30-4e7c-80c6-a92b4fcecf53` | C→S | `(electricalBox)` | `onStart`: register/subscribe this electrical box with the server. |
| 2 | 68 | `5025f0ba-1f35-4409-87f9-372d64d3d94a` | C→S | `(electricalBox)` | On focused interact: start/interact with the electrical box puzzle. |
| 3 | 71 | `33c0894c-b65e-46ff-8194-518dd723dad7` | S→C | `(electricalBox, countdown, p13)` | Box countdown update → `updateCountdown`. |
| 4 | 90 | `69aaae39-6ee9-446f-b349-5ee93705852f` | S→C | `(electricalBox)` | Puzzle reset/end → cleans up puzzle state. |
| 5 | 99 | `5025f0ba-1f35-4409-87f9-372d64d3d94a` | S→C | `(electricalBox, p16, p17)` | Same remote, server→client: cancels the countdown for this box. |

### PS.components.robberies.electricalBox.electricalBoxInteractComponent
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 73 | `d68144d5-15d2-4417-876a-0b4bb0b32378` | C→S | `(electricalBox, wireIndex: number, rotation)` | Rotate a puzzle tile/wire of the electrical box. |

### PS.components.robberies.safeKeypadClientComponent
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 107 | `8c842319-f9f5-458d-956b-314391ca2623` | S→C | `(keypad, player, p16)` | Keypad state broadcast (who entered / result) → effects. |
| 2 | 139 | `97e00e27-b844-4234-90e0-ebbe17230213` | C→S | `(keypad, input)` | `pushKeypad`: submit the entered combination. |

### PS.components.vehicle.clientVehicleHeadlights
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 175 | `6b850e11-4eea-4389-b3ba-022823d55771` | C→S | `(vehicle, headlightsEnabled: boolean)` | Toggle vehicle headlights. |

### PS.components.vehicle.clientVehicleHorn
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 106 | `3de45dff-9dbe-4cc5-9829-90dc5154dbfb` | C→S | `(vehicle, hornActive: boolean)` | Horn pressed/released. |

### PS.components.vehicle.vehicleDrive
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 98 | `b356e03c-9f6d-4c50-91d2-193fd3681a40` | C→S | `(vehicle, true)` | Ignition on: the engine starts automatically when the driver applies throttle (see `vehicleIgnition`). |

### PS.controllers.adController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 28 | `be1e81a8-3741-40b2-894e-597d053bf260` | S→C | `()` | Refresh rewarded-ad availability. |

### PS.controllers.antiCheatController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 39 | `d474879f-9c5e-4d1f-9e7a-48ae4b053c3b` | C→S | `("disallowedInstance", message: string)` | Report: disallowed instance created (`game.DescendantAdded`). |
| 2 | 44 | `d474879f-9c5e-4d1f-9e7a-48ae4b053c3b` | C→S | `("gravity", message)` | Report: `Workspace.Gravity` changed. |
| 3 | 54 | `4982e0d7-f0f4-4d6a-8378-3d10c5649b99` | C→S | `(logMessage: string)` | Report: output message matching server-configured `banLogs`. |
| 4 | 85 | `826e2348-28f2-4523-96c5-bbb180c31b47` | C→S | `("CoreGui")` | Report: CoreGui reference detected (`watchCoreGuiReference`). |
| 5 | 102 | `f3963a2b-a65c-4a99-a3d3-80440eda08f4` | C→S | `(value)` | Report from a `try` block (integrity check). |
| 6 | 119 | `f3963a2b-a65c-4a99-a3d3-80440eda08f4` | C→S | `(value)` | Same report, second check. |
| 7 | 137 | `6dcdf5fa-da19-4b49-b067-f06c830e9650` | C→S | `(guiName: string)` | Report: suspicious PlayerGui child name. |
| 8 | 162 | `d474879f-9c5e-4d1f-9e7a-48ae4b053c3b` | C→S | `("walkSpeed", message)` | Report: WalkSpeed above max. |
| 9 | 169 | `d474879f-9c5e-4d1f-9e7a-48ae4b053c3b` | C→S | `("jumpHeight", message)` | Report: JumpHeight above max. |
| 10 | 176 | `d474879f-9c5e-4d1f-9e7a-48ae4b053c3b` | C→S | `("jumpHeight", "Jump power enabled")` | Report: `UseJumpPower` enabled. |

### PS.controllers.cameraController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 97 | `c26d96fb-bcfa-4237-8769-b3ae0ba69a29` | S→C | `(p13, p14)` | Server-triggered camera shake (`shakeCamera`). |

### PS.controllers.character.characterStaminaController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 28 | `42973ec6-a9f4-4592-b74e-5f1f0634fbff` | S→C | `(amount)` | Give stamina. |

### PS.controllers.deliverySystemController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 29 | `1883d2c3-a727-4ace-9bf3-2c88df745d0d` | S→C | `(...)` | Open delivery (truck driver) menu. |
| 2 | 33 | `f7bffc6e-a16a-4501-9869-cbd61e1d7989` | S→C | `()` | Hide delivery menu. |

### PS.controllers.espController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 27 | `6574a8a3-7528-4385-a96f-45ca60e1dcfc` | S→C | `(enabled: boolean)` | Toggle staff ESP in the store. |

### PS.controllers.flashbangController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 32 | `dc062939-8f50-4445-baa1-80d9d06d8cd2` | S→C | `()` | Local player hit by flashbang → screen/audio effect. |

### PS.controllers.flyController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 89 | `c56690df-6ba8-4bb5-99ef-f5168ba2a4d4` | S→C | `(enabled: boolean)` | Enable/disable admin fly. |

### PS.controllers.focusedController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 69 | `7c8cd9d6-03a4-4894-a3c7-8aa453315efa` | S→C | `()` | Server forces focus mode off. |
| 2 | 130 | `7e0ce8e3-ae34-4748-a2cb-8d1f31e62413` | C→S | `(focusTarget: Instance)` | `enableFocus`: tell server what the player is focused on. |
| 3 | 139 | `7e0ce8e3-ae34-4748-a2cb-8d1f31e62413` | C→S | `(nil)` | `disableFocus`: clear focus target. |

### PS.controllers.hintController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 33 | `74e3dc54-1aae-48e0-8476-a6b6dd9fe743` | S→C | `(hint)` | Display a hint. |
| 2 | 73 | `015339aa-c93f-4dbc-89b6-5d5be1d1c9d3` | C→S | `({ hints = disabledHints })` | `disableHints`: persist which hints are dismissed (player settings update). |

### PS.controllers.incidentController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 33 | `e1e58671-bee6-4f7c-b87b-82e2052bb473` | S→C | `(incidentId, incidentData)` | Add/update an emergency incident (callout). |
| 2 | 37 | `7bf58abe-b050-4f02-b21b-4e6af7aa6ebc` | S→C | `(incidentId)` | Remove an incident. |

### PS.controllers.inventoryController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 99 | `1c4e7b68-67c7-4313-a5a0-61add6f8103f` | C→S | `()` | Unequip all tools when the inventory gets hidden. |
| 2 | 152 | `34d67b1e-49a7-4709-9294-16ebc64b1fc6` | C→S | `(tool)` | `equipTool`: equip an inventory tool. |
| 3 | 161 | `efc5458a-5fcf-4ffd-a2fd-982a39e06347` | C→S | `()` | `detonateBombs`: detonate placed explosives. |
| 4 | 170 | `1c4e7b68-67c7-4313-a5a0-61add6f8103f` | C→S | `()` | `unequipTool`: unequip current tool. |

### PS.controllers.menuCameraController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 359 | `898abb5e-b7d3-4e9c-a2fd-65ffd07ebeed` | C→S | `(focus)` | `syncFocuses`: remove a streaming/replication focus point that the menu camera no longer needs. |
| 2 | 365 | `973f524a-6dee-4f87-a232-97db53206d74` | C→S | `(focus)` | `syncFocuses`: add a streaming/replication focus point for the menu camera. |

### PS.controllers.messengerController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 34 | `d3bee6e1-f326-4a06-8786-a909eba0a54d` | S→C | `(p8, p9)` | Show a system chat message. |

### PS.controllers.networkSynchronizationController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 27 | `89da40d8-42b6-4a1a-8bfb-f4a14e3c0e8e` (unreliable) | S→C | `(serverTick: number)` | Server tick sync; stored as `serverTick` (used by projectile firing). |

### PS.controllers.notificationController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 32 | `5e88d2df-6251-4de6-8ad4-7b42ef2f2867` | S→C | `(p6, p7)` | Show a notification. |
| 2 | 36 | `11f81657-beb2-4927-9f03-25168eefb59e` | S→C | `(notificationId)` | Hide a notification. |

### PS.controllers.playerDataController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 27 | `ab9307e8-e96a-4e00-83ee-0b5d6d79201f` | S→C | `(...)` | Full player-data snapshot (`setPlayerData`). |
| 2 | 31 | `60216f7b-b697-4046-9ac5-212d746b89d6` | S→C | `(...)` | Player-data delta update (`updatePlayerData`). |

### PS.controllers.playerInfoController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 27 | `61076db1-7938-4f60-8e34-dfbeeb093618` | S→C | `(instance, p6, p7, p8)` | Show player-info overlay for a target instance. |

### PS.controllers.playerRankController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 27 | `5cf2f90b-6d1c-4300-9c00-a3352d99bcb8` | S→C | `(rank)` | Set local player's rank in the store. |

### PS.controllers.projectile.projectileController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 59 | `708baca6-9f5e-48c1-a9d8-53ad025f59da` | S→C | `(seed: number)` | Projectile spread RNG seed. |
| 2 | 63 | `3477181c-0ea4-405b-8e82-ff8e3c786fc5` | S→C | `(shooter, p11..p16)` | Replicate another player's projectile (ignored if local player is shooter). |
| 3 | 97 | `8c64c735-706c-4843-a06e-9cf7c47a57d9` | S→C | `(shooter, hitInstance?, p20, p21, p22)` | Projectile impact → `playImpactEffect`; hit-marker for the local shooter. |
| 4 | 122 | `3cc79f30-10a4-4175-a10b-b9515dd5476b` | S→C | `(p24)` | Connected with an empty handler (unused on client). |
| 5 | 162 | `7ce04399-2947-4d57-8990-3bb16be2f31d` | C→S | `(projectileId: number, p37, v40, serverTick)` | `fireProjectile`: report a fired projectile (id counter, cast params, synced server tick). |

### PS.controllers.reservedServerDataController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 27 | `7a4dbd41-6284-4719-8f6d-02cf784c9434` | S→C | `(...)` | Private/reserved server data (`setReservedServerData`). |

### PS.controllers.securityCameraController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 53 | `898abb5e-b7d3-4e9c-a2fd-65ffd07ebeed` | C→S | `(currentCamera)` | Leaving a security camera: remove streaming focus. |
| 2 | 70 | `973f524a-6dee-4f87-a232-97db53206d74` | C→S | `(currentCamera)` | `onStateChanged`: viewing a security camera, add streaming focus. |

### PS.controllers.serverConfigController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 27 | `56544c20-5026-4efa-afde-5264d780b3f9` | S→C | `(...)` | Server config (incl. `banLogs` used by anti-cheat). |

### PS.controllers.shiftDataController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 27 | `45f16f49-8de9-41bb-8545-1920f5416692` | S→C | `(shiftData)` | Current job shift data. |

### PS.controllers.snowballController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 30 | `ef2db223-e89d-49fb-8439-748e552ffea3` | S→C | `()` | Local player hit by a snowball → effect on character. |

### PS.controllers.speedCameraController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 28 | `e38a8718-3770-41dd-a523-bcfd7794ccc8` | S→C | `(...)` | Speed camera flash (`flashCamera`). |

### PS.controllers.startScreenController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 30 | `61848e17-f99f-4afc-aa3d-46e875205bb1` | S→C | `(teleportInfo?)` | Show/hide teleport loading screen (nil → hide). |
| 2 | 48 | `9c4530fb-1555-4467-b9a8-9cf84b924584` | S→C | `()` | Return to start screen (hide tutorial, start menu camera). |

### PS.controllers.tutorial.tutorialController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 38 | `9f6af1ff-81a5-41b8-ab35-3eb7018d47e4` | S→C | `(tutorialData)` | Tutorial progress data. |

### PS.controllers.vehicleTowController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 29 | `1676ea4a-bbd9-4912-a066-675d26512044` | S→C | `(...)` | Show tow-request prompt (mechanic). |

### PS.controllers.voiceRadioController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 107 | `c968bfa1-e377-4b69-a2ea-fbe6fbe807d5` | S→C | `()` | Server forces radio transmit off. |
| 2 | 155 | `ee7095bb-df05-4d99-9099-ee379233b2f2` | C→S | `(true)` | `onTransmitStarted`: begin voice-radio transmit. |
| 3 | 169 | `ee7095bb-df05-4d99-9099-ee379233b2f2` | C→S | `(false)` | `onTransmitEnded`: stop voice-radio transmit. |

### PS.controllers.wantedController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 27 | `c61b57d9-a4e2-4dea-b1d8-da4b90a7f9e8` | S→C | `(wantedPlayers)` | List of wanted players. |
| 2 | 31 | `98092b99-48f1-4571-8b2b-9fce9247a5f0` | S→C | `(wantedData)` | Local player's wanted level/data. |

### PS.controllers.watchController
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 28 | `b20eeca6-ba8b-4102-8368-a4c0d04a80e7` | S→C | `(player)` | Spectate/watch a player (`watchPlayer`). |

### PS.layout.components.animations.animationsMenu
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 264 | `1c4e7b68-67c7-4313-a5a0-61add6f8103f` | C→S | `()` | Unequip tool before playing an emote/animation. |

### PS.layout.components.apps.adminApp
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 213 | `247a8145-18ce-41c9-be59-1e43ebaa566e` | C→S | `()` | "Shutdown server" (after confirmation dialog). |

### PS.layout.components.apps.adminApp.accessSettings
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 60 | `fbd88ac7-1261-4d0d-b0dc-dcedc923a482` | C→S | `()` | "Generate" a new private-server join code. |
| 2 | 73 | `d0b80bed-b5ad-49d8-a908-7a756257d4c2` | C→S | `()` | "Copy join link": request the join link for the current code. |
| 3 | 94 | `71579667-1b46-447f-97c8-aec78628c6e4` | C→S | `({ publicServer: boolean })` | Toggle public server. |
| 4 | 110 | `71579667-1b46-447f-97c8-aec78628c6e4` | C→S | `({ serverLock: boolean })` | Toggle server lock. |
| 5 | 126 | `71579667-1b46-447f-97c8-aec78628c6e4` | C→S | `({ voiceChatRequired: boolean })` | Toggle voice-chat-required. |

### PS.layout.components.apps.adminApp.building.buildingTools
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 214 | `35e6ee16-7eda-40b2-aacb-64eabfc6cac9` | C→S | `()` | Confirmed building action (clear all builds), then returns to tools page. |

### PS.layout.components.apps.adminApp.building.presetBuildRow
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 26 | `71ed1dce-2514-4de5-8694-f9a899cb645b` | INV | `(presetName: string, loadOption)` | Load a preset build. |

### PS.layout.components.apps.adminApp.building.savedBuildRow
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 84 | `b4bd8eda-7aca-4893-a04f-a291e3834987` | INV | `(buildCode: string, loadOption)` | Load a saved build. |
| 2 | 111 | `5712d9db-7707-4f80-9bba-eef92dc4f249` | INV | `(buildCode: string)` | Confirmed action on a saved build (likely overwrite/save). |
| 3 | 142 | `439bb7b9-61ea-443f-b1f2-fde92e1806ea` | INV | `(buildCode: string)` | Confirmed action on a saved build (likely delete). |

### PS.layout.components.apps.adminApp.building.savedBuilds
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 94 | `2dfe6048-3d71-4928-98c2-a8e7c25bf2a0` | INV | `(name: string)` | Save current build (input reset on completion). |
| 2 | 139 | `7e901d80-336f-467f-be0b-4dc031449ceb` | INV | `(code: string, loadOption)` | Load a build by share code. |

### PS.layout.components.apps.adminApp.generalSettings
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 83 | `71579667-1b46-447f-97c8-aec78628c6e4` | C→S | `(settingsPatch: table)` | Update a general server setting. |

### PS.layout.components.apps.adminApp.groupConnections.groupRolePicker
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 40 | `fa393128-138b-4bb9-902e-e32d213315ec` | INV | `(groupId: number)` | Fetch a Roblox group's roles (Promise). |

### PS.layout.components.apps.adminApp.groupConnections.groupSettings
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 181 | `71579667-1b46-447f-97c8-aec78628c6e4` | C→S | `({ moderatorGroup \| joinGroup = { groupId, roles } })` | Set moderator group or join-restriction group. |

### PS.layout.components.apps.adminApp.groupConnections.groupTeamSettings
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 267 | `71579667-1b46-447f-97c8-aec78628c6e4` | C→S | `(settingsPatch)` | Save group→team restrictions. |

### PS.layout.components.apps.adminApp.languageSelection
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 39 | `71579667-1b46-447f-97c8-aec78628c6e4` | C→S | `({ language = nil })` | Reset server language to default. |
| 2 | 76 | `71579667-1b46-447f-97c8-aec78628c6e4` | C→S | `({ language = code })` | Set server language. |

### PS.layout.components.apps.adminApp.moderation.bans
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 116 | `30cdb763-49a5-43b3-b53d-b19cd49d2e33` | C→S | `(userId: number, isBanning: boolean, banDuration)` | Ban/unban a player from the private server. |

### PS.layout.components.apps.adminApp.moderation.moderators
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 53 | `7383bec6-9543-4b47-991d-cf281a5b3c6b` | C→S | `(userId: number, isAdding: boolean)` | Add/remove a private-server moderator. |

### PS.layout.components.apps.adminApp.packages.adminVehicles
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 37 | `88ddb696-7006-4da6-b73e-9ad7400d0ee6` | C→S | `("adminVehicles", { enabled: boolean })` | Toggle the admin-vehicles package. |

### PS.layout.components.apps.adminApp.packages.building
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 42 | `88ddb696-7006-4da6-b73e-9ad7400d0ee6` | C→S | `("building", { enabled: boolean })` | Toggle the building package. |

### PS.layout.components.apps.adminApp.packages.roleplay
All calls: `88ddb696-7006-4da6-b73e-9ad7400d0ee6` C→S `(packageName: "roleplay", optionsPatch: table)`. Updates the roleplay package options of the private server.

| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 110 | `88ddb696…` | C→S | `("roleplay", { enabled })` | Toggle roleplay package (after confirm). |
| 2 | 135 | `88ddb696…` | C→S | `("roleplay", { damageAll })` | Toggle "damage all". |
| 3 | 149 | `88ddb696…` | C→S | `("roleplay", { towAll })` | Toggle "tow all". |
| 4 | 163 | `88ddb696…` | C→S | `("roleplay", { arrestAll })` | Toggle "arrest all". |
| 5 | 177 | `88ddb696…` | C→S | `("roleplay", { disableTeamLimits })` | Toggle team limits. |
| 6 | 191 | `88ddb696…` | C→S | `("roleplay", { disableTrafficPenalties })` | Toggle traffic penalties. |
| 7 | 205 | `88ddb696…` | C→S | `("roleplay", { disablePoliceHelicopter })` | Toggle police helicopter. |
| 8 | 219 | `88ddb696…` | C→S | `("roleplay", { disablePoliceBlockades })` | Toggle police blockades. |

### PS.layout.components.apps.adminApp.packages.roleplay.emergencySettings
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 25 | `88ddb696…` | C→S | `("roleplay", { disableFireEmegencies })` | Toggle fire emergencies (key typo is in the game). |
| 2 | 39 | `88ddb696…` | C→S | `("roleplay", { disableRoadObstructions })` | Toggle road obstructions. |
| 3 | 53 | `88ddb696…` | C→S | `("roleplay", { disableTrafficEmergencies })` | Toggle traffic emergencies. |

### PS.layout.components.apps.adminApp.packages.roleplay.worldSettings
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 31 | `88ddb696…` | C→S | `("roleplay", { [spawningOptionKey] = value })` | Set a world spawning option (slider, clamped to `maxValue`). |

### PS.layout.components.apps.adminApp.packages.webhookLogging
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 36 | `88ddb696…` | C→S | `("webhookLogging", { auditLogWebhookUrl: string })` | Set audit-log webhook URL. |

### PS.layout.components.apps.bankApp
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 544 | `1175180f-32f3-41c7-ad9d-9333494ce83c` | INV | `(targetUserId: number, amount)` | Bank transfer to another player; falsy result = failure. |

### PS.layout.components.apps.criminalApp
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 195 | `d647cebb-e151-43d0-99ec-cbc1705fa5d2` | C→S | `()` | "Toggle Criminal Gear" when the character already has `CriminalGear`: take gear off. |
| 2 | 200 | `eeede98e-2b55-4e3e-bdd9-e3e6f754ae37` | C→S | `()` | "Toggle Criminal Gear" otherwise: put criminal gear on. |

### PS.layout.components.apps.emergencyApp
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 289 | `10967a74-c035-45c6-9e34-703e9bd39c6f` | C→S | `(services: table, message)` | Place an emergency call (110/112), sets last-call cooldown. |

### PS.layout.components.apps.messengerApp
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 209 | `2711d477-d992-4a10-854e-aee8239cc105` | INV | `(arg)` | Messenger request; returns `{ success, ... }` and shows a warning on failure (likely create chat — not labelled near the call). |
| 2 | 742 | `22a3489e-d651-4059-b2ca-f9bda78e8060` | INV | `(channel, newName: string)` | Rename a channel (reverts text on failure). |
| 3 | 826 | `e68af1f5-930e-4eb9-98b6-476ce52eb353` | C→S | `(channel)` | "Delete Chat" (if creator) / "Leave Chat". |
| 4 | 1031 | `98c75284-dff1-4282-b6fe-8a7ef7cfbad5` | C→S | `(channel, player)` | Add a player to a channel. |
| 5 | 1083 | `fe101622-0b0b-48fd-9db0-96fd5ddebf69` | C→S | `(channel, player)` | Remove a player from a channel (after confirm). |
| 6 | 1136 | `e776334c-579b-44ca-8c82-987bedeab88b` | C→S | `(channel)` | "Send Attachment → Current Location": share your location in the chat. |

### PS.layout.components.apps.serverApp
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 81 | `3e8498bb-158d-4b85-a172-350176cbcaa8` | INV | `(p, q)` | Fetch join/teleport data for a server before connecting (shows "wait" page). |

### PS.layout.components.apps.serverApp.enterJoinCode
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 35 | `e97cf433-a133-4b21-9bbf-f688a00aac23` | INV | `(joinCode: string)` | Resolve a private-server join code. |
| 2 | 79 | `8dab3555-8b39-49ef-9e02-e8eb2613442e` | INV | `(serverId, joinCode?)` | Teleport/join a server; error → "connectionFailed" page. |

### PS.layout.components.apps.serverApp.onlineServers
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 66 | `8c399dfb-f975-4acf-bae6-cb30d4b0d7b3` | INV | `(a, b, c, d)` | Fetch online reserved servers (filter/sort/paging) → store. |

### PS.layout.components.apps.serverApp.serverDetails
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 48 | `3e8498bb-158d-4b85-a172-350176cbcaa8` | INV | `(p, q)` | Same lookup as `serverApp` L81. |
| 2 | 92 | `8dab3555-8b39-49ef-9e02-e8eb2613442e` | INV | `(serverId, joinCode?)` | Join the server. |
| 3 | 108 | `7615b4c9-7107-4c40-908f-7de803659e3f` | INV | `()` | No-arg server action from the details page (purpose not labelled in UI code). |
| 4 | 136 | `d596dd6e-cec8-4908-9f3c-bf4f6cf1b6b7` | C→S | `(serverId)` | Remove favorite server. |
| 5 | 143 | `95c2a51b-c1f6-475d-88ce-0389bf1af9c4` | C→S | `(serverId, serverName)` | Add favorite server. |

### PS.layout.components.apps.settingsApp
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 134 | `2c529036-d48f-4775-a495-9d07549e0798` | C→S | `(value)` | Redeem a promo code. The result shows as "Code does not exist", "already redeemed", money, XP or tool. |
| 2 | 143 | `015339aa-c93f-4dbc-89b6-5d5be1d1c9d3` | C→S | `(settingsPatch: table)` | `updateSetting(key, value)`: persist a player setting. |
| 3–14 | 313, 399, 456, 517, 574, 619, 634, 679, 694, 709, 724, 817 | `015339aa…` | C→S | `(settingsPatch: table)` | Individual toggles/sliders: general, vehicle (Tilt Steering), haptics (Impact Haptics), accessibility (Flashbang Dark Mode, Controls Guide, Sniper Scope), miscellaneous. |

### PS.layout.components.apps.vehicleApp
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 489 | `59a61944-23f6-41a0-ae20-4d62376f073f` | C→S | `(vehicleModel, locked: boolean)` | Lock/unlock own vehicle. |
| 2 | 502 | `8c9f6d76-067a-41ba-bf62-f510b5ab4832` | C→S | `(vehicleModel)` | "Detach Trailer". |
| 3 | 612 | `dfac7c8f-42c7-499b-8ab2-d15aad8efaaa` | C→S | `(vehicleModel, option)` | Set presence-lights mode (handled by `vehicleEls.onPresenceLightsEventServer`). |
| 4 | 634 | `93b1e081-8589-43db-84a0-345cd8cc2780` | C→S | `(vehicleModel, option)` | Set surrounding/scene-lights mode (handled by `vehicleSurroundingLights`). |
| 5 | 684 | `460c2948-ac34-47c3-b5af-53052b960913` | C→S | `(vehicleModel, matrixSide)` | Clear the LED matrix sign on one side. |
| 6 | 713 | `460c2948-ac34-47c3-b5af-53052b960913` | C→S | `(vehicleModel, matrixSide, messageKey)` | Set LED matrix sign text from `matrixConfig`. |

### PS.layout.components.incidents.incidentDetails
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 327 | `33811c9f-fa46-4603-b615-bb57a8cc9431` | C→S | `(incidentId)` | Respond to / join an incident (branch when not yet responding). |
| 2 | 332 | `f75e4731-6a2e-4c66-b556-f7aa7401d08f` | C→S | `(incidentId)` | Leave an incident (then `onLeave`). |

### PS.layout.components.shop.communityRewardBanner
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 39 | `f1782370-50c9-4535-8ddb-5b592c35d078` | C→S | `()` | After group-join prompt resolves: claim community reward. |

### PS.layout.components.shop.favoriteRewardBanner
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 30 | `fc7c0043-aaa8-4ee3-b6d8-94c055d961b0` | C→S | `()` | After favorite prompt completes: claim favorite reward. |

### PS.layout.components.shop.gamepassCard
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 47 | `2709e6ae-6bf2-41bb-bb7e-0372120d512e` | C→S | `(giftProductId)` | Gift mode: ask server to prompt a gift purchase. |
| 2 | 111 | `2709e6ae…` | C→S | `(giftProductId)` | Same, from card click. |

### PS.layout.components.shop.moneyAdBanner
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 28 | `b5272a35-5311-44fd-9932-4b0a5fbe8c24` | C→S | `(productId)` | Request rewarded ad for money product. |

### PS.layout.components.shop.moneyCard
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 88 | `2709e6ae…` | C→S | `(productId)` | Gift mode purchase request. |
| 2 | 121 | `2709e6ae…` | C→S | `(productId)` | Same, from card click. |

### PS.layout.components.shop.xpBoostCard
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 49 | `2709e6ae…` | C→S | `(productId)` | Gift mode purchase request. |
| 2 | 67 | `2709e6ae…` | C→S | `(productId)` | Same, from card click. |

### PS.layout.components.tutorial.tutorialCard
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 118 | `d459b8dd-9c8f-40db-9be5-56ffe32427d3` | C→S | `(tutorialType)` | Start a tutorial. |

### PS.layout.guis.buildingSystem
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 346 | `e4a17502-bde4-4b11-b7ff-fc4763601d34` | C→S | `(object)` | Delete-mode click: remove a placed build object. |
| 2 | 373 | `038f7c59-f9ee-4ac5-a665-010b3f7ff7b3` | C→S | `(objectType, cframe, p, palette)` | Place a build object (MouseButton1 / R2). |

### PS.layout.guis.cuffingSystem
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 67 | `0c9eabc3-47c9-4a74-a990-9fed33a3ad78` | C→S | `()` | "Detain": escort or hold the cuffed player. |
| 2 | 79 | `aa00d4c6-8e11-40e7-b72e-ae723fb3a146` | C→S | `()` | "Release" the cuffed player. |

### PS.layout.guis.dealership
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 670 | `a80daeec-0d7b-48e2-b93d-8ecdb30c2633` | C→S | `(vehicleName)` | "Buy Vehicle" / "Unlock Vehicle". |
| 2 | 771 | `0559dc52-522e-41eb-ba24-c46234bb1df6` | C→S | `(vehicleName)` | "Spawn Vehicle", then close the dealership. |
| 3 | 944 | `a80daeec…` | C→S | `(vehicleName)` | Confirmation dialog of type `buyVehicle` accepted: buy. |
| 4 | 949 | `aebf731a-110e-4eab-87be-cdd6e1736d71` | C→S | `(vehicleName)` | Confirmation dialog of any other type accepted (non-buy, most likely sell). |

### PS.layout.guis.deliverySystem
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 97 | `bae0b83a-a489-41b5-8ff0-558fcc28f0ad` | INV | `(deliveryId)` | Accept a delivery job; truthy → close menu. |

### PS.layout.guis.downedDisplay
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 261 | `27361261-3e65-4d72-a80e-81fb556e05b7` | C→S | `()` | "Respawn" while downed. The UI blocks it while a police officer is nearby or the timer is running. |

### PS.layout.guis.incidentSystem
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 417 | `1a48144f-2701-4708-a73a-1768ee2cf766` | C→S | `(team)` | Request backup from a team (rate-limited by `backupCooldownSeconds`). |
| 2 | 648 | `1a48144f…` | C→S | `(team)` | Same, via hotkey. |
| 3 | 816 | `1a48144f…` | C→S | `(team)` | Same, via button click. |
| 4 | 1250 | `015339aa-c93f-4dbc-89b6-5d5be1d1c9d3` | C→S | `({ voiceRadioMuted: boolean })` | Toggle voice-radio mute setting. |

### PS.layout.guis.itemDropSystem
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 51 | `7b4f566c-1742-4212-b6d2-b2af572f7d9c` | C→S | `(itemName)` | Drop an item after the hold-to-drop duration. |

### PS.layout.guis.itemStore
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 821 | `58d2b4de-4a76-4fdd-ae1b-8cbf62946a6c` | C→S | `(itemName, storeName \| "")` | "Buy" / "Equip" ("All" variant). |
| 2 | 901 | `01984919-e615-45c8-af2a-7616588a51f9` | C→S | `(itemName, storeName \| "")` | "Sell" / "Unequip" ("All" variant). |
| 3 | 920 | `97e85902-e5b0-49d7-abbc-20db72bc961b` | C→S | `(itemName, storeName \| "")` | "Refill" (ammo/consumable). |

### PS.layout.guis.shiftMenu
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 841 | `af273539-0976-4dc5-bc0c-5a3e9eca1a37` | C→S | `(team/shift)` | Start a shift (join job team). |
| 2 | 941 | `f0ede2a9-c80c-4ceb-9a21-c5ca6cc9cd2f` | C→S | `()` | End shift. |

### PS.layout.guis.shopSystem
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 137 | `a5ec0d7d-13f5-4a54-b309-7b83c8a6b8da` | INV | `()` | Reset gift recipient. |
| 2 | 199 | `366c554c-bf79-47a0-938a-72d57d825534` | INV | `(userId)` | Fetch which products the gift recipient already owns (returns list). |
| 3 | 626 | `a5ec0d7d…` | INV | `(userId)` | Set gift recipient. |
| 4 | 739 | `07922edf-8f8a-4c8a-b3db-9755f2e9f63f` | C→S | `fire(code: string)` | Apply / clear a creator code ("Creator Codes" box). |

### PS.layout.guis.tuningGarage
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 188 | `48df9c48-4afd-4cfe-bcdc-36654a90519b` | C→S | `()` | Repair vehicle (shown when `currentHealth ≠ maxHealth`). |
| 2 | 520 | `9b2db197-3744-4352-94fc-d5621e596982` | C→S | `()` | "Cancel": discard pending tuning changes. |
| 3 | 564 | `8861df9f-b6df-4c7b-b394-66ba4a3b2e78` | C→S | `()` | Purchase/refund pending tuning (label "Purchase"/"Refund"/"Buy Money"). |
| 4 | 705 | `e6741ef6-5774-449e-8ee0-3398ece61596` | C→S | `(color: Color3)` | Custom body colour picker (Advanced Tuning gamepass). |
| 5 | 729 | `e6741ef6…` | C→S | `(color)` | Body colour preset. |
| 6 | 842 | `01c9a374-fe42-41ae-9651-58e6c5498d53` | C→S | `(color: Color3)` | Custom rim colour picker (Advanced Tuning gamepass). |
| 7 | 866 | `01c9a374…` | C→S | `(color)` | Rim colour preset. |
| 8 | 922 | `0427af8b-51e7-47cd-8acb-4afba8162c66` | C→S | `(optionId)` | Select a catalog option by id (category not labelled near the call). |
| 9 | 1069 | `916dd4c1-08d2-4f8a-b9b4-bf47c1df4b89` | INV | `(a, b, c)` | Text customisation (licence plate); `false` → "Filtered". |
| 10 | 1122 | `60b8b516-407c-4028-8a96-498c91341d89` | C→S | `(level: number)` | Engine level (HP). |
| 11 | 1187 | `1abb577e-b113-4715-8c72-d55612d5e6fe` | C→S | `(level: number)` | Brakes level (BF). |
| 12 | 1252 | `1d3443a1-1139-459b-8acc-be02f385e2c2` | C→S | `(level: number)` | Armor level. |
| 13 | 1306 | `abdcce8b-377f-4b7b-9b5f-4d6567966cc1` | C→S | `(height)` | Suspension height. |
| 14 | 1351 | `22c98822-e099-4f71-87fd-a56fac27e1f6` | C→S | `(rimName)` | Rims. |
| 15 | 1381 | `a2ecd26d-bc23-4cd3-9741-f25712e99fef` | C→S | `(attachmentGroup, nil)` | Remove attachment in group. |
| 16 | 1412 | `a2ecd26d…` | C→S | `(attachmentGroup, attachmentName)` | Select attachment in group. |

### PS.layout.guis.turnableLadderDisplay
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 68 | `7b068d82-521a-41d0-b553-95be68a3a7b3` | C→S | `(ladderVehicle, control, active: boolean)` | Turntable ladder control input pressed/released. |
| 2 | 205 | `011aac9d-549a-4c74-b8e8-2215b72f5a30` | C→S | `(ladderVehicle, enabled: boolean)` | Toggle turntable ladder mode. |

### PS.layout.guis.tutorialResumePrompt
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 84 | `d459b8dd-9c8f-40db-9be5-56ffe32427d3` | C→S | `(tutorialType)` | Resume tutorial. |
| 2 | 92 | `b98b3e4a-b9b8-4340-b702-96bf5795fa63` | C→S | `()` | Decline/skip tutorial. |

### PS.layout.guis.tutorialSelectMenu
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 111 | `b98b3e4a-b9b8-4340-b702-96bf5795fa63` | C→S | `()` | Skip/exit tutorial (confirm), hide tutorial menu. |

### PS.layout.guis.tutorialStatusDisplay
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 152 | `b98b3e4a…` | C→S | `()` | Exit tutorial (internal helper), clear tutorial data. |
| 2 | 613 | `b98b3e4a…` | C→S | `()` | Exit tutorial (button). |
| 3 | 724 | `b98b3e4a…` | C→S | `()` | Exit tutorial and reopen tutorial menu. |
| 4 | 741 | `b98b3e4a…` | C→S | `()` | Exit tutorial (confirm dialog). |

### PS.layout.guis.vehicleDisplay
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 301 | `b356e03c-9f6d-4c50-91d2-193fd3681a40` | C→S | `(vehicle, state: boolean)` | Vehicle HUD button: engine/ignition toggle (same remote as `vehicleDrive` L98). |
| 2 | 341 | `59a61944-23f6-41a0-ae20-4d62376f073f` | C→S | `(vehicle, locked: boolean)` | Vehicle HUD lock button. |

### PS.layout.guis.vehicleRefuelPopup
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 200 | `d5cb002e-3407-4333-a168-c493f3ff243e` | C→S | `()` | Confirm paid refuel. |

### PS.layout.guis.vehicleRepairPopup
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 195 | `16a63bc2-ea27-4da2-9cbc-1bc6bc034204` | C→S | `()` | Confirm paid repair. |

### PS.layout.guis.vehicleTowRequest
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 74 | `1676ea4a-bbd9-4912-a066-675d26512044` | C→S | `(requestId, true)` | Accept tow request. (Same remote is S→C in `vehicleTowController`.) |
| 2 | 85 | `1676ea4a…` | C→S | `(requestId, false)` | Decline tow request. |

### PS.layout.guis.vehicleTowingMenu
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 82 | `2bf59ebf-adf9-46c5-a036-aec1d8cce9e3` | C→S | `(false)` | Tow truck bed up. |
| 2 | 93 | `2bf59ebf…` | C→S | `(true)` | Tow truck bed down. |
| 3 | 122 | `e572fca7-1613-4b25-8157-433eac01d975` | C→S | `()` | "Tow Vehicle": attach the vehicle and close the menu. |
| 4 | 134 | `1df64c5f-e10b-4b25-bbf6-2c7b81dc7f48` | C→S | `()` | "Release Vehicle" and close the menu. |

### PS.layout.topbar.left.accessoriesIcon
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 44 | `cf3cdd3e-4bcd-4ee6-9d9f-9bc4730dcc09` | C→S | `(visible: boolean)` | Toggle accessories visibility. |

### PS.modules.weather.lightning
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 57 | `e9d31418-6d6b-43d9-a380-20646f07af80` | S→C | `(strikeData)` | Lightning strike effect. |

---

## Shared components in ReplicatedStorage (client + server code)

These modules run on both sides. Lines using `ServerEvents[...]` are **server-side** code that ships with the client. They show how the server handles or sends a remote. Dir values: `SRV←` = server listens (client→server), `SRV→` = server fires to client(s).

### RS.components.character.characterCuffing
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 59 | `aa00d4c6-8e11-40e7-b72e-ae723fb3a146` | SRV← | `(player)` | Handle "Release". Ignored unless `player.Name == attributes.CuffingPlayer`. |
| 2 | 71 | `0c9eabc3-47c9-4a74-a990-9fed33a3ad78` | SRV← | `(player)` | Handle "Detain". Same `CuffingPlayer` check. |
| 3 | 217 | `5e88d2df-6251-4de6-8ad4-7b42ef2f2867` | SRV→ | `(officer, { title = "Active Arrest", message, color, ... })` | Notify the officer of the timer to bring the criminal to prison. |
| 4 | 236 | `11f81657-beb2-4927-9f03-25168eefb59e` | SRV→ | `(officer, notificationId)` | Hide that notification on cleanup. |
| 5 | 240 | `5e88d2df…` | SRV→ | `(cuffedPlayer, { title = "Released", ... })` | Cuff timer expired: suspect released. |
| 6 | 246 | `5e88d2df…` | SRV→ | `(officer, { title = "Failed Arrest", ... })` | Cuff timer expired: officer failed arrest. |

### RS.components.character.characterFists
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 65 | `8ac30d9c-afab-4c0d-8dd5-418e827190ed` | S→C | `(player)` | Another player punched: play swing sound on their character. |
| 2 | 120 | `8ac30d9c…` | SRV← | `(player, ...)` | Server punch handler (`onPunchServer`). |
| 3 | 186 | `8ac30d9c…` | C→S | `()` | `onPunchInput`: local punch (animation + swing). |
| 4 | 258 | `8ac30d9c…` | SRV→ | `broadcast(player)` | Server rebroadcasts the punch and raises a security stimulus. |

### RS.components.character.characterWaistMovement
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 59 | `c7a728e7-c87c-4a62-b37e-5fdf782b4009` (unreliable) | SRV← | `(player, pitch)` | Server receives waist pitch, only from the owning player. |
| 2 | 125 | `c7a728e7…` | C→S | `(pitch: number)` | `sendWaistPitch`: replicate the upper-body look pitch. |

### RS.components.destructible.vehicleDestructible
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 91 | `c1bf487f-a483-4b0b-beb9-1839b362535c` | S→C | `(destructible, cframe, anchored)` | Server rejected a break: `rollbackBreak`. |
| 2 | 111 | `c8a65865-c5ec-4077-aa77-0a55ee6defc1` | SRV← | `(player, p21, destructible)` | Server receives a break claim. Ignored if already `Destroyed`. |
| 3 | 128 | `c1bf487f…` | SRV→ | `(player, destructible, Main.CFrame, Main.Anchored)` | Server sends the rollback to the claimant. |
| 4 | 265 | `c8a65865…` | C→S | `(vehicle, destructible)` | `breakClient`: claim a vehicle broke a destructible (e.g. a bollard). Rolls back on timeout. |

### RS.components.interactables.driveSeatInteractable
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 171 | `5e88d2df-6251-4de6-8ad4-7b42ef2f2867` | SRV→ | `(player, { title = "Cannot Refuel/Recharge", message = "This vehicle is in the tuning garage." })` | Notification. |
| 2 | 188 | `5e88d2df…` | SRV→ | `(player, { title = "Refueled/Recharged", ... })` | Notification. |
| 3 | 195 | `5e88d2df…` | SRV→ | `(player, { title = "Cannot ...", message = "You can only refuel/recharge empty ..." })` | Notification. |
| 4 | 215 | `4349d861-1900-4d26-aea7-f7908ae29f68` | SRV (predict) | `:predict(player, seatParent)` | Server locally runs the handlers of a client→server event as if `player` had sent it, then destroys a character model. |

### RS.components.interactables.fuelStationInteractable
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 156 | `5e88d2df…` | SRV→ | `(player, { title = "Cannot Refuel", message = "You don't have enough money ..." })` | Notification. |
| 2 | 166 | `5e88d2df…` | SRV→ | `(player, { title = "Refueled/Recharged", ... })` | Notification. |

### RS.components.interactables.handcuffsInteractable
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 261 | `5e88d2df…` | SRV→ | `(suspect, { title = "Handcuffed", message = "You have been handcuffed ..." })` | Notification to the cuffed player. |
| 2 | 267 | `5e88d2df…` | SRV→ | `(officer, { title = "Handcuffed", message = "You have successfully cuffed ..." })` | Notification to the officer. |

### RS.components.interactables.interactable  (base class for all interactables)
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 62 | `cf383dd6-44a2-45fa-9c3c-a98d7bfc3d0b` | SRV← | `(player, instance, identifier, action)` | Server interaction handler; filters by instance. |
| 2 | 101 | `b7aac264-d02f-4f54-880d-77b90dbc8ca4` | SRV→ | `broadcast(instance, identifier, "cancel", player)` | Broadcast interaction cancelled. |
| 3 | 122 | `b7aac264…` | SRV→ | `broadcast(instance, identifier, "start", player)` | Broadcast interaction started (10 s server-side timeout). |
| 4 | 144 | `b7aac264…` | SRV→ | `broadcast(instance, identifier, "stop", player)` | Broadcast interaction completed. |
| 5 | 166 | `b7aac264…` | S→C | `(instance, identifier, action, player)` | Client receives interaction state for its instance (progress bars/animations). |
| 6 | 211 | `cf383dd6…` | C→S | `(instance, identifier, "start")` | `interactStart`: begin holding interact. |
| 7 | 231 | `cf383dd6…` | C→S | `(instance, identifier, "stop")` | `interact`: interaction completed. |
| 8 | 244 | `cf383dd6…` | C→S | `(instance, identifier, "cancel")` | `interactCancel`: interaction aborted. |

> `cf383dd6` is the single generic remote for every interactable: doors, handcuffs, fuel pumps, repairs, item pickups, drive seats and so on. The subclass's `onInteractServer` does the real work.

### RS.components.interactables.playerDropInteractable
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 137 | `5e88d2df…` | SRV→ | `(player, { title = "Cannot Collect", message = "... already have one of this type." })` | Notification. |
| 2 | 149 | `5e88d2df…` | SRV→ | `(player, { ..., "... don't own the crime boss gamepass." })` | Notification. |
| 3 | 163 | `5e88d2df…` | SRV→ | `(player, { ..., "... collected too many items from this player recently." })` | Notification. |

### RS.components.interactables.railroadCrossingRepairInteractable
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 141 | `5e88d2df…` | SRV→ | `(player, { title = "Repaired", ... railroad crossing })` | Notification. |

### RS.components.interactables.trafficLightRepairInteractable
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 175 | `5e88d2df…` | SRV→ | `(player, { title = "Repaired", ... traffic light })` | Notification. |

### RS.components.snowball
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 64 | `ef2db223-e89d-49fb-8439-748e552ffea3` | SRV→ | `fire(hitPlayer)` | Tell the hit player they were struck by a snowball. |

### RS.components.tools.circularSaw
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 76 | `be442d2d-fb4e-4cac-99c4-dce842b21a4a` | SRV← | `(player, tool, running)` | Server: enable/disable saw (`onEnableSaw`, owner-only). |
| 2 | 115 | `c39c539a-7dc4-4021-a37c-0eae1e9a2f3a` | S→C | `(...)` | Saw hit feedback (`onHitEventClient`). |
| 3 | 148 | `be442d2d…` | C→S | `(tool, false)` | Saw input released. |
| 4 | 158 | `be442d2d…` | C→S | `(tool, true)` | Saw input pressed. |
| 5 | 266 | `c39c539a…` | SRV→ | `(player, progress)` | Server sends cut progress to the user. |

### RS.components.tools.consumeableTool
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 51 | `f1564d7b-63e8-457d-ab5d-b543f7a9bbb2` | SRV← | `(player, tool)` | Server consume handler. |
| 2 | 87 | `f1564d7b…` | C→S | `(tool)` | `onConsumeInput`: eat/drink item (plays animation). |
| 3 | 145 | `42973ec6-a9f4-4592-b74e-5f1f0634fbff` | SRV→ | `(player, ConsumeStamina)` | Server grants stamina after consumption. |

### RS.components.tools.fireHoseTool
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 105 | `ca2abb86-eb42-45a0-9134-29877700a013` | SRV← | `(player, tool, enabled)` | Server: start/stop water (`onEnableServer`). |
| 2 | 209 | `ca2abb86…` | C→S | `(tool, useHeld: boolean)` | `onUseInput`: spray pressed/released. |

### RS.components.tools.ladderTool
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 56 | `2b7a599a-c69c-43e1-8407-7dd1bdc44a1f` | SRV← | `(player, tool, cframe)` | Server: place ladder (owner check). |
| 2 | 95 | `2b7a599a…` | C→S | `(tool, RootPart.CFrame * offsetCFrame)` | `onPlaceInput`: place ladder in front of player. |
| 3 | 136 | `5e88d2df-6251-4de6-8ad4-7b42ef2f2867` | SRV→ | `(player, { title = "Cannot Place", ... })` | Placement rejected notification. |

### RS.components.tools.meleeWeaponTool
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 81 | `7347b26d-a390-46bb-9799-eadd733edc0b` | SRV← | `(player, tool)` | Server: attack (`onAttackServer`, server-side hitbox). |
| 2 | 104 | `c672ce09-23e6-4b9c-ae54-2c78db57c98d` | S→C | `(...)` | Melee hit feedback (`onHitEventClient`). |
| 3 | 141 | `7347b26d…` | C→S | `(tool)` | Swing melee weapon. |
| 4 | 215 | `c672ce09…` | SRV→ | `(player, hitmarker)` | Server sends hit-marker to attacker. |

### RS.components.tools.placeableTool
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 54 | `21373eb3-a5de-49f8-add7-2cdb82d41b00` | SRV← | `(player, tool, position, orientation?)` | Server: create placeable (cones, barriers, etc.). |
| 2 | 149 | `21373eb3…` | C→S | `(tool, position: Vector3, Vector3.new(0, rootYaw, 0))` | Place, oriented to the player's facing. |
| 3 | 154 | `21373eb3…` | C→S | `(tool, position: Vector3)` | Place without orientation. |

### RS.components.tools.radarGunTool
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 75 | `37e4d124-0f46-430d-85a2-83b69bcee585` | SRV← | `(player, tool, origin, direction)` | Server performs the radar raycast. |
| 2 | 338 | `37e4d124…` | C→S | `(tool, Head.Position + offset, Camera.LookVector)` | `onMeasureInput`: measure speed. |
| 3 | 417 | `5e88d2df…` | SRV→ | `(officer, { title = "Radar Control", message = "... {overSpeeding} too fast." })` | Radar result notification. |

### RS.components.tools.sandbagTool
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 58 | `9403d035-3116-4824-a1cc-d111a4d2c38c` | SRV← | `(player, tool)` | Server: use sandbag. |
| 2 | 95 | `9403d035…` | C→S | `(tool)` | `onUseInput`: place sandbag (2 s animation). |

### RS.components.tools.tapeTool
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 74 | `98d1ebe5-256c-4be3-a2bb-0959e4de9266` | SRV← | `(player, tool, startPoint, endPoint)` | Server: create barrier tape. |
| 2 | 178 | `98d1ebe5…` | C→S | `(tool, startPoint: Vector3, endPoint: Vector3)` | Place barrier tape between two points. |

### RS.components.tools.taserTool
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 72 | `6ddc1bb1-9fbb-49dc-893e-4c8cce2181ff` | S→C | `(tool, hit?, ...)` | Replicated taser deploy effect (`onDeployEventClient`). |
| 2 | 86 | `6ddc1bb1…` | SRV← | `(player, tool, origin, direction)` | Server taser raycast (`onDeployEventServer`). |
| 3 | 300 | `6ddc1bb1…` | C→S | `(tool, Head.Position + offset, Camera.LookVector)` | `deployClient`: fire taser (local effect predicted). |
| 4 | 362 | `6ddc1bb1…` | SRV→ | `broadcast(tool)` | Broadcast miss. |
| 5 | 401 | `6ddc1bb1…` | SRV→ | `broadcast(tool)` | Broadcast (target already tased / invalid). |
| 6 | 417 | `6ddc1bb1…` | SRV→ | `broadcast(tool, hitInstance)` | Broadcast hit. |

### RS.components.tools.throwableTool
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 108 | `e35f3474-9e22-4fe4-9f0a-48a303241bf1` | SRV← | `(player, tool, targetPosition)` | Server: throw (`onThrowServer`). |
| 2 | 236 | `e35f3474…` | C→S | `fire(tool, targetPosition: Vector3)` | Throw (flashbang, snowball, etc.) at aimed position. |

### RS.components.trafficLight
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 538 | `5e88d2df…` | SRV→ | `(player, { title = "You ran a red light", message = "You got fined {finePrice} ..." })` | Red-light fine notification. |
| 2 | 552 | `e38a8718-3770-41dd-a523-bcfd7794ccc8` | SRV→ | `(player)` | Camera flash effect, the same remote `speedCameraController` listens on. |

### RS.components.vehicle.vehicleControls
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 189 | `870172e5-b6ed-43d6-8799-a19ed7180712` | SRV← | `(player, vehicle, throttle)` | Server: throttle input from the driver only. |
| 2 | 201 | `e66d5975-07c3-4ace-b172-1cd5be707f70` | SRV← | `(player, vehicle, steer)` | Server: steering input from the driver only. |
| 3 | 242 | `870172e5…` | C→S | `(vehicle, throttle: number [-1..1])` | `updateControls`: throttle changed. |
| 4 | 249 | `e66d5975…` | C→S | `(vehicle, steer: number [-1..1])` | `updateControls`: steering changed. |

### RS.components.vehicle.vehicleEls  (emergency lighting & siren)
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 80 | `c3c684ef-3f83-4bfe-9406-85a2a0d222e6` | SRV← | `(player, vehicle, sirenMode?)` | Server siren handler. |
| 2 | 84 | `dfe4a52d-56c9-4239-ba2c-0523fddfde42` | SRV← | `(player, vehicle, enabled, serverTime)` | Server blue-lights handler. |
| 3 | 90 | `dfac7c8f-42c7-499b-8ab2-d15aad8efaaa` | SRV← | `(player, vehicle, option)` | Server presence-lights handler (only if `elsConfig.presenceLights`). |
| 4 | 588 | `dfe4a52d…` | C→S | `(vehicle, enabled: boolean, Workspace:GetServerTimeNow())` | `onElsInput`: toggle blue lights. |
| 5 | 592 | `c3c684ef…` | C→S | `(vehicle, nil)` | Lights off → siren off. |
| 6 | 603 | `c3c684ef…` | C→S | `(vehicle, sirenTone)` | `R` key: siren tone 1 / cycle. |
| 7 | 616 | `c3c684ef…` | C→S | `(vehicle, sirenTone)` | `T` key: siren tone 2. |

### RS.components.vehicle.vehicleHealth
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 68 | `89282d3b-5ce5-40be-97b6-3d7d8de2e9ec` | SRV← | `(player, vehicle, impact)` | Server accident/damage handler. |
| 2 | 102 | `89282d3b…` | C→S | `(vehicle, impactMagnitude: number)` | `onRender`: client-detected collision, reports damage and shakes the camera. |
| 3 | 172 | `5e88d2df-6251-4de6-8ad4-7b42ef2f2867` | SRV→ | `(owner, { title = "Vehicle Damaged", ... })` | Damage notification. |

### RS.components.vehicle.vehicleIgnition
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 55 | `b356e03c-9f6d-4c50-91d2-193fd3681a40` | SRV← | `(player, vehicle, on)` | Server ignition handler. |
| 2 | 98 | `b356e03c…` | C→S | `(vehicle, not IsOn)` | `onIgnitionInput`: toggle engine. |

### RS.components.vehicle.vehicleIndicators
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 60 | `74c71e39-1fac-4a7a-8643-31b1ff5d3c70` | SRV← | `(player, vehicle, state, serverTime)` | Server indicator handler. |
| 2 | 336 | `74c71e39…` | C→S | `(vehicle, "Off", serverTime)` | Turn indicators off. |
| 3 | 344 | `74c71e39…` | C→S | `(vehicle, state: "Left"\|"Right"\|"Hazard", serverTime)` | Set indicators (keyboard). |
| 4 | 374 | `74c71e39…` | C→S | `(vehicle, state, serverTime)` | Set indicators (touch UI). |

### RS.components.vehicle.vehicleLock
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 49 | `59a61944-23f6-41a0-ae20-4d62376f073f` | SRV← | `(player, vehicle, locked)` | Server lock handler. |
| 2 | 86 | `59a61944…` | C→S | `(vehicle, not Locked)` | `onLockInput`: toggle lock. |

### RS.components.vehicle.vehicleMatrix
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 43 | `460c2948-ac34-47c3-b5af-53052b960913` | SRV← | `(player, vehicle, side, messageKey?)` | Server LED-matrix handler (`onMatrixEventServer`). |

### RS.components.vehicle.vehicleSurroundingLights
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 42 | `93b1e081-8589-43db-84a0-345cd8cc2780` | SRV← | `(player, vehicle, option)` | Server surrounding/scene-lights handler. |

### RS.components.vehicle.vehicleTurnableLadder
| # | Line | Remote | Dir | Args | Description |
|---|---|---|---|---|---|
| 1 | 202 | `011aac9d-549a-4c74-b8e8-2215b72f5a30` | SRV← | `(player, vehicle, enabled)` | Server ladder-mode handler. |
| 2 | 214 | `7b068d82-521a-41d0-b553-95be68a3a7b3` | SRV← | `(player, vehicle, control, active)` | Server ladder movement handler. |
| 3 | 386 | `011aac9d…` | C→S | `fire(vehicle, enabled)` | `onToggleLadderInput`: toggle ladder mode. |
| 4 | 404 | `7b068d82…` | C→S | `fire(vehicle, control, inputState == Begin)` | `onLadderInput`: ladder control pressed/released. |

---

## Index by remote

One row per remote. **Client dirs** = what the client does with it (C→S fire, S→C listen, INV invoke). **Server dirs** = what the shared components show the server doing with it (SRV← handles, SRV→ sends). "Call sites" lists `script:line` for every reference.

| Remote | Kind | Client dirs | Server dirs | Purpose | Call sites |
|---|---|---|---|---|---|
| `011aac9d-549a-4c74-b8e8-2215b72f5a30` | RemoteEvent | C→S | SRV← | Turntable ladder mode `(vehicle, enabled)` | turnableLadderDisplay:205, vehicleTurnableLadder:202, vehicleTurnableLadder:386 |
| `015339aa-c93f-4dbc-89b6-5d5be1d1c9d3` | RemoteEvent | C→S | — | Update player settings `(patch: table)`: hints, controls, haptics, accessibility, voiceRadioMuted, … | hintController:73, settingsApp:143, settingsApp:313, 399, 456, 517, 574, 619, 634, 679, 694, 709, 724, 817, incidentSystem:1250 |
| `01984919-e615-45c8-af2a-7616588a51f9` | RemoteEvent | C→S | — | Item store "Sell" / "Unequip" `(itemName, storeName)` | itemStore:901 |
| `01c9a374-fe42-41ae-9651-58e6c5498d53` | RemoteEvent | C→S | — | Vehicle rim colour `(Color3)` | tuningGarage:842, tuningGarage:866 |
| `038f7c59-f9ee-4ac5-a665-010b3f7ff7b3` | RemoteEvent | C→S | — | Place a build object (MouseButton1 / R2). | buildingSystem:373 |
| `0427af8b-51e7-47cd-8acb-4afba8162c66` | RemoteEvent | C→S | — | Select a catalog option by id (category not labelled near the call). | tuningGarage:922 |
| `0559dc52-522e-41eb-ba24-c46234bb1df6` | RemoteEvent | C→S | — | "Spawn Vehicle", then close the dealership. | dealership:771 |
| `07922edf-8f8a-4c8a-b3db-9755f2e9f63f` | RemoteEvent | C→S | — | Apply / clear a creator code ("Creator Codes" box). | shopSystem:739 |
| `0c9eabc3-47c9-4a74-a990-9fed33a3ad78` | RemoteEvent | C→S | SRV← | Cuffing: Detain | cuffingSystem:67, characterCuffing:71 |
| `10967a74-c035-45c6-9e34-703e9bd39c6f` | RemoteEvent | C→S | — | Place an emergency call (110/112), sets last-call cooldown. | emergencyApp:289 |
| `1175180f-32f3-41c7-ad9d-9333494ce83c` | Function (RemoteEvent + request id) | INV | — | Bank transfer to another player; | bankApp:544 |
| `11f81657-beb2-4927-9f03-25168eefb59e` | RemoteEvent | S→C | SRV→ | Hide notification `(id)` | notificationController:36, characterCuffing:236 |
| `1424579e-9d30-4e7c-80c6-a92b4fcecf53` | RemoteEvent | C→S | — | `onStart`: register/subscribe this electrical box with the server. | electricalBoxClientComponent:54 |
| `1676ea4a-bbd9-4912-a066-675d26512044` | RemoteEvent | C→S S→C | — | Tow request: prompt (S→C) / answer `(requestId, accepted)` (C→S) | vehicleTowController:29, vehicleTowRequest:74, vehicleTowRequest:85 |
| `16a63bc2-ea27-4da2-9cbc-1bc6bc034204` | RemoteEvent | C→S | — | Confirm paid repair. | vehicleRepairPopup:195 |
| `1883d2c3-a727-4ace-9bf3-2c88df745d0d` | RemoteEvent | S→C | — | Open delivery (truck driver) menu. | deliverySystemController:29 |
| `1a48144f-2701-4708-a73a-1768ee2cf766` | RemoteEvent | C→S | — | Request backup `(team)` | incidentSystem:417, incidentSystem:648, incidentSystem:816 |
| `1abb577e-b113-4715-8c72-d55612d5e6fe` | RemoteEvent | C→S | — | Brakes level (BF). | tuningGarage:1187 |
| `1c4e7b68-67c7-4313-a5a0-61add6f8103f` | RemoteEvent | C→S | — | Unequip current tool | inventoryController:99, inventoryController:170, animationsMenu:264 |
| `1d3443a1-1139-459b-8acc-be02f385e2c2` | RemoteEvent | C→S | — | Armor level. | tuningGarage:1252 |
| `1df64c5f-e10b-4b25-bbf6-2c7b81dc7f48` | RemoteEvent | C→S | — | "Release Vehicle" and close the menu. | vehicleTowingMenu:134 |
| `21373eb3-a5de-49f8-add7-2cdb82d41b00` | RemoteEvent | C→S | SRV← | Place placeable `(tool, position, orientation?)` | placeableTool:54, placeableTool:149, placeableTool:154 |
| `22a3489e-d651-4059-b2ca-f9bda78e8060` | Function (RemoteEvent + request id) | INV | — | Rename a channel (reverts text on failure). | messengerApp:742 |
| `22c98822-e099-4f71-87fd-a56fac27e1f6` | RemoteEvent | C→S | — | Rims. | tuningGarage:1351 |
| `247a8145-18ce-41c9-be59-1e43ebaa566e` | RemoteEvent | C→S | — | "Shutdown server" (after confirmation dialog). | adminApp:213 |
| `2709e6ae-6bf2-41bb-bb7e-0372120d512e` | RemoteEvent | C→S | — | Request gift purchase prompt `(productId)` | gamepassCard:47, gamepassCard:111, moneyCard:88, moneyCard:121, xpBoostCard:49, xpBoostCard:67 |
| `2711d477-d992-4a10-854e-aee8239cc105` | Function (RemoteEvent + request id) | INV | — | Messenger request returning `{ success }` (likely create chat) | messengerApp:209 |
| `27361261-3e65-4d72-a80e-81fb556e05b7` | RemoteEvent | C→S | — | "Respawn" while downed. | downedDisplay:261 |
| `2b7a599a-c69c-43e1-8407-7dd1bdc44a1f` | RemoteEvent | C→S | SRV← | Place ladder `(tool, cframe)` | ladderTool:56, ladderTool:95 |
| `2bf59ebf-adf9-46c5-a036-aec1d8cce9e3` | RemoteEvent | C→S | — | Tow truck bed `(down: boolean)` | vehicleTowingMenu:82, vehicleTowingMenu:93 |
| `2c529036-d48f-4775-a495-9d07549e0798` | RemoteEvent | C→S | — | Redeem a promo code. | settingsApp:134 |
| `2dfe6048-3d71-4928-98c2-a8e7c25bf2a0` | Function (RemoteEvent + request id) | INV | — | Save current build (input reset on completion). | savedBuilds:94 |
| `30cdb763-49a5-43b3-b53d-b19cd49d2e33` | RemoteEvent | C→S | — | Ban/unban a player from the private server. | bans:116 |
| `33811c9f-fa46-4603-b615-bb57a8cc9431` | RemoteEvent | C→S | — | Respond to / join an incident (branch when not yet responding). | incidentDetails:327 |
| `33c0894c-b65e-46ff-8194-518dd723dad7` | RemoteEvent | S→C | — | Box countdown update → `updateCountdown`. | electricalBoxClientComponent:71 |
| `3477181c-0ea4-405b-8e82-ff8e3c786fc5` | RemoteEvent | S→C | — | Replicate another player's projectile (ignored if local player is shooter). | projectileController:63 |
| `34d67b1e-49a7-4709-9294-16ebc64b1fc6` | RemoteEvent | C→S | — | `equipTool`: equip an inventory tool. | inventoryController:152 |
| `35e6ee16-7eda-40b2-aacb-64eabfc6cac9` | RemoteEvent | C→S | — | Confirmed building action (clear all builds), then returns to tools page. | buildingTools:214 |
| `366c554c-bf79-47a0-938a-72d57d825534` | Function (RemoteEvent + request id) | INV | — | Fetch which products the gift recipient already owns (returns list). | shopSystem:199 |
| `37e4d124-0f46-430d-85a2-83b69bcee585` | RemoteEvent | C→S | SRV← | Radar gun measure `(tool, origin, direction)` | radarGunTool:75, radarGunTool:338 |
| `3cc79f30-10a4-4175-a10b-b9515dd5476b` | RemoteEvent | S→C | — | Connected with an empty handler (unused on client). | projectileController:122 |
| `3de45dff-9dbe-4cc5-9829-90dc5154dbfb` | RemoteEvent | C→S | — | Horn pressed/released. | clientVehicleHorn:106 |
| `3e8498bb-158d-4b85-a172-350176cbcaa8` | Function (RemoteEvent + request id) | INV | — | Get server join data before connecting | serverApp:81, serverDetails:48 |
| `42973ec6-a9f4-4592-b74e-5f1f0634fbff` | RemoteEvent | S→C | SRV→ | Give stamina `(amount)` | characterStaminaController:28, consumeableTool:145 |
| `4349d861-1900-4d26-aea7-f7908ae29f68` | RemoteEvent | — | SRV | Server-side predicted event (drive seat) | driveSeatInteractable:215 |
| `439bb7b9-61ea-443f-b1f2-fde92e1806ea` | Function (RemoteEvent + request id) | INV | — | Confirmed action on a saved build (likely delete). | savedBuildRow:142 |
| `45f16f49-8de9-41bb-8545-1920f5416692` | RemoteEvent | S→C | — | Current job shift data. | shiftDataController:27 |
| `460c2948-ac34-47c3-b5af-53052b960913` | RemoteEvent | C→S | SRV← | Vehicle LED matrix set/clear `(vehicle, side, messageKey?)` | vehicleApp:684, vehicleApp:713, vehicleMatrix:43 |
| `48df9c48-4afd-4cfe-bcdc-36654a90519b` | RemoteEvent | C→S | — | Repair vehicle (shown when `currentHealth ≠ maxHealth`). | tuningGarage:188 |
| `4982e0d7-f0f4-4d6a-8378-3d10c5649b99` | RemoteEvent | C→S | — | Report: output message matching server-configured `banLogs`. | antiCheatController:54 |
| `5025f0ba-1f35-4409-87f9-372d64d3d94a` | RemoteEvent | C→S S→C | — | Electrical box: interact (C→S) / cancel countdown (S→C) | electricalBoxClientComponent:68, electricalBoxClientComponent:99 |
| `56544c20-5026-4efa-afde-5264d780b3f9` | RemoteEvent | S→C | — | Server config (incl. | serverConfigController:27 |
| `5698273a-98ce-457e-bef9-a0d0d2652cd6` | RemoteEvent | C→S | — | `onReloadInput`: request reload; | clientFirearmTool:569 |
| `5712d9db-7707-4f80-9bba-eef92dc4f249` | Function (RemoteEvent + request id) | INV | — | Confirmed action on a saved build (likely overwrite/save). | savedBuildRow:111 |
| `58d2b4de-4a76-4fdd-ae1b-8cbf62946a6c` | RemoteEvent | C→S | — | Item store "Buy" / "Equip" `(itemName, storeName)` | itemStore:821 |
| `59a61944-23f6-41a0-ae20-4d62376f073f` | RemoteEvent | C→S | SRV← | Vehicle lock / unlock `(vehicle, locked)` | vehicleApp:489, vehicleDisplay:341, vehicleLock:49, vehicleLock:86 |
| `5cf2f90b-6d1c-4300-9c00-a3352d99bcb8` | RemoteEvent | S→C | — | Set local player's rank in the store. | playerRankController:27 |
| `5e88d2df-6251-4de6-8ad4-7b42ef2f2867` | RemoteEvent | S→C | SRV→ | Show notification `(player, { title, message, color, … })` | notificationController:32, characterCuffing:217, characterCuffing:240, characterCuffing:246, driveSeatInteractable:171, driveSeatInteractable:188, driveSeatInteractable:195, fuelStationInteractable:156, fuelStationInteractable:166, handcuffsInteractable:261, handcuffsInteractable:267, playerDropInteractable:137, playerDropInteractable:149, playerDropInteractable:163, railroadCrossingRepairInteractable:141, trafficLightRepairInteractable:175, ladderTool:136, radarGunTool:417, trafficLight:538, vehicleHealth:172 |
| `60216f7b-b697-4046-9ac5-212d746b89d6` | RemoteEvent | S→C | — | Player-data delta update (`updatePlayerData`). | playerDataController:31 |
| `60b8b516-407c-4028-8a96-498c91341d89` | RemoteEvent | C→S | — | Engine level (HP). | tuningGarage:1122 |
| `61076db1-7938-4f60-8e34-dfbeeb093618` | RemoteEvent | S→C | — | Show player-info overlay for a target instance. | playerInfoController:27 |
| `61848e17-f99f-4afc-aa3d-46e875205bb1` | RemoteEvent | S→C | — | Show/hide teleport loading screen (nil → hide). | startScreenController:30 |
| `61f39306-ac15-4ca4-b5e1-67cc266dece2` | RemoteEvent | C→S | — | `onLightInput`: toggle weapon-mounted flashlight (client-predicted state). | clientFirearmTool:496 |
| `6574a8a3-7528-4385-a96f-45ca60e1dcfc` | RemoteEvent | S→C | — | Toggle staff ESP in the store. | espController:27 |
| `69aaae39-6ee9-446f-b349-5ee93705852f` | RemoteEvent | S→C | — | Puzzle reset/end → cleans up puzzle state. | electricalBoxClientComponent:90 |
| `6b850e11-4eea-4389-b3ba-022823d55771` | RemoteEvent | C→S | — | Toggle vehicle headlights. | clientVehicleHeadlights:175 |
| `6dcdf5fa-da19-4b49-b067-f06c830e9650` | RemoteEvent | C→S | — | Report: suspicious PlayerGui child name. | antiCheatController:137 |
| `6ddc1bb1-9fbb-49dc-893e-4c8cce2181ff` | RemoteEvent | C→S S→C | SRV← SRV→ | Taser deploy `(tool, origin, direction)` / broadcast | taserTool:72, taserTool:86, taserTool:300, taserTool:362, taserTool:401, taserTool:417 |
| `708baca6-9f5e-48c1-a9d8-53ad025f59da` | RemoteEvent | S→C | — | Projectile spread RNG seed. | projectileController:59 |
| `71579667-1b46-447f-97c8-aec78628c6e4` | RemoteEvent | C→S | — | Update private-server settings `(patch: table)`: publicServer, serverLock, voiceChatRequired, language, groups, teams, … | accessSettings:94, accessSettings:110, accessSettings:126, generalSettings:83, groupSettings:181, groupTeamSettings:267, languageSelection:39, languageSelection:76 |
| `71ed1dce-2514-4de5-8694-f9a899cb645b` | Function (RemoteEvent + request id) | INV | — | Load a preset build. | presetBuildRow:26 |
| `7347b26d-a390-46bb-9799-eadd733edc0b` | RemoteEvent | C→S | SRV← | Melee attack `(tool)` | meleeWeaponTool:81, meleeWeaponTool:141 |
| `7383bec6-9543-4b47-991d-cf281a5b3c6b` | RemoteEvent | C→S | — | Add/remove a private-server moderator. | moderators:53 |
| `74c71e39-1fac-4a7a-8643-31b1ff5d3c70` | RemoteEvent | C→S | SRV← | Vehicle indicators `(vehicle, state, serverTime)` | vehicleIndicators:60, vehicleIndicators:336, vehicleIndicators:344, vehicleIndicators:374 |
| `74e3dc54-1aae-48e0-8476-a6b6dd9fe743` | RemoteEvent | S→C | — | Display a hint. | hintController:33 |
| `7615b4c9-7107-4c40-908f-7de803659e3f` | Function (RemoteEvent + request id) | INV | — | No-arg server action from the details page (purpose not labelled in UI code). | serverDetails:108 |
| `7a4dbd41-6284-4719-8f6d-02cf784c9434` | RemoteEvent | S→C | — | Private/reserved server data (`setReservedServerData`). | reservedServerDataController:27 |
| `7b068d82-521a-41d0-b553-95be68a3a7b3` | RemoteEvent | C→S | SRV← | Turntable ladder control `(vehicle, control, active)` | turnableLadderDisplay:68, vehicleTurnableLadder:214, vehicleTurnableLadder:404 |
| `7b4f566c-1742-4212-b6d2-b2af572f7d9c` | RemoteEvent | C→S | — | Drop an item after the hold-to-drop duration. | itemDropSystem:51 |
| `7bf58abe-b050-4f02-b21b-4e6af7aa6ebc` | RemoteEvent | S→C | — | Remove an incident. | incidentController:37 |
| `7c8cd9d6-03a4-4894-a3c7-8aa453315efa` | RemoteEvent | S→C | — | Server forces focus mode off. | focusedController:69 |
| `7ce04399-2947-4d57-8990-3bb16be2f31d` | RemoteEvent | C→S | — | `fireProjectile`: report a fired projectile (id counter, cast params, synced server tick). | projectileController:162 |
| `7e0ce8e3-ae34-4748-a2cb-8d1f31e62413` | RemoteEvent | C→S | — | Set/clear focus target `(instance\|nil)` | focusedController:130, focusedController:139 |
| `7e901d80-336f-467f-be0b-4dc031449ceb` | Function (RemoteEvent + request id) | INV | — | Load a build by share code. | savedBuilds:139 |
| `826e2348-28f2-4523-96c5-bbb180c31b47` | RemoteEvent | C→S | — | Report: CoreGui reference detected (`watchCoreGuiReference`). | antiCheatController:85 |
| `870172e5-b6ed-43d6-8799-a19ed7180712` | RemoteEvent | C→S | SRV← | Vehicle throttle `(vehicle, -1..1)` | vehicleControls:189, vehicleControls:242 |
| `8861df9f-b6df-4c7b-b394-66ba4a3b2e78` | RemoteEvent | C→S | — | Purchase/refund pending tuning (label "Purchase"/"Refund"/"Buy Money"). | tuningGarage:564 |
| `88ddb696-7006-4da6-b73e-9ad7400d0ee6` | RemoteEvent | C→S | — | Update a private-server package `(packageName, optionsPatch)`: adminVehicles, building, roleplay, webhookLogging | adminVehicles:37, building:42, roleplay:110, roleplay:135, roleplay:149, roleplay:163, roleplay:177, roleplay:191, roleplay:205, roleplay:219, emergencySettings:25, emergencySettings:39, emergencySettings:53, worldSettings:31, webhookLogging:36 |
| `89282d3b-5ce5-40be-97b6-3d7d8de2e9ec` | RemoteEvent | C→S | SRV← | Vehicle collision damage `(vehicle, impact)` | vehicleHealth:68, vehicleHealth:102 |
| `898abb5e-b7d3-4e9c-a2fd-65ffd07ebeed` | RemoteEvent | C→S | — | Remove streaming focus `(focus)` | menuCameraController:359, securityCameraController:53 |
| `89da40d8-42b6-4a1a-8bfb-f4a14e3c0e8e` | UnreliableRemoteEvent | S→C | — | Server tick sync; | networkSynchronizationController:27 |
| `8ac30d9c-afab-4c0d-8dd5-418e827190ed` | RemoteEvent | C→S S→C | SRV← SRV→ | Fist punch / broadcast | characterFists:65, characterFists:120, characterFists:186, characterFists:258 |
| `8c399dfb-f975-4acf-bae6-cb30d4b0d7b3` | Function (RemoteEvent + request id) | INV | — | Fetch online reserved servers (filter/sort/paging) → store. | onlineServers:66 |
| `8c64c735-706c-4843-a06e-9cf7c47a57d9` | RemoteEvent | S→C | — | Projectile impact → `playImpactEffect`; | projectileController:97 |
| `8c842319-f9f5-458d-956b-314391ca2623` | RemoteEvent | S→C | — | Keypad state broadcast (who entered / result) → effects. | safeKeypadClientComponent:107 |
| `8c9f6d76-067a-41ba-bf62-f510b5ab4832` | RemoteEvent | C→S | — | "Detach Trailer". | vehicleApp:502 |
| `8dab3555-8b39-49ef-9e02-e8eb2613442e` | Function (RemoteEvent + request id) | INV | — | Join a server `(serverId, joinCode?)` | enterJoinCode:79, serverDetails:92 |
| `916dd4c1-08d2-4f8a-b9b4-bf47c1df4b89` | Function (RemoteEvent + request id) | INV | — | Text customisation (licence plate); | tuningGarage:1069 |
| `93b1e081-8589-43db-84a0-345cd8cc2780` | RemoteEvent | C→S | SRV← | Vehicle surrounding lights `(vehicle, option)` | vehicleApp:634, vehicleSurroundingLights:42 |
| `9403d035-3116-4824-a1cc-d111a4d2c38c` | RemoteEvent | C→S | SRV← | Use sandbag `(tool)` | sandbagTool:58, sandbagTool:95 |
| `95c2a51b-c1f6-475d-88ce-0389bf1af9c4` | RemoteEvent | C→S | — | Add favorite server. | serverDetails:143 |
| `973f524a-6dee-4f87-a232-97db53206d74` | RemoteEvent | C→S | — | Add streaming focus `(focus)` | menuCameraController:365, securityCameraController:70 |
| `97e00e27-b844-4234-90e0-ebbe17230213` | RemoteEvent | C→S | — | `pushKeypad`: submit the entered combination. | safeKeypadClientComponent:139 |
| `97e85902-e5b0-49d7-abbc-20db72bc961b` | RemoteEvent | C→S | — | Item store "Refill" `(itemName, storeName)` | itemStore:920 |
| `98092b99-48f1-4571-8b2b-9fce9247a5f0` | RemoteEvent | S→C | — | Local player's wanted level/data. | wantedController:31 |
| `98c75284-dff1-4282-b6fe-8a7ef7cfbad5` | RemoteEvent | C→S | — | Add a player to a channel. | messengerApp:1031 |
| `98d1ebe5-256c-4be3-a2bb-0959e4de9266` | RemoteEvent | C→S | SRV← | Place barrier tape `(tool, start, end)` | tapeTool:74, tapeTool:178 |
| `9b2db197-3744-4352-94fc-d5621e596982` | RemoteEvent | C→S | — | "Cancel": discard pending tuning changes. | tuningGarage:520 |
| `9c4530fb-1555-4467-b9a8-9cf84b924584` | RemoteEvent | S→C | — | Return to start screen (hide tutorial, start menu camera). | startScreenController:48 |
| `9f6af1ff-81a5-41b8-ab35-3eb7018d47e4` | RemoteEvent | S→C | — | Tutorial progress data. | tutorialController:38 |
| `a2ecd26d-bc23-4cd3-9741-f25712e99fef` | RemoteEvent | C→S | — | Set / remove vehicle attachment `(group, name\|nil)` | tuningGarage:1381, tuningGarage:1412 |
| `a5ec0d7d-13f5-4a54-b309-7b83c8a6b8da` | Function (RemoteEvent + request id) | INV | — | Set / reset gift recipient `(userId?)` | shopSystem:137, shopSystem:626 |
| `a80daeec-0d7b-48e2-b93d-8ecdb30c2633` | RemoteEvent | C→S | — | Buy / unlock vehicle `(vehicleName)` | dealership:670, dealership:944 |
| `aa00d4c6-8e11-40e7-b72e-ae723fb3a146` | RemoteEvent | C→S | SRV← | Cuffing: Release | cuffingSystem:79, characterCuffing:59 |
| `ab9307e8-e96a-4e00-83ee-0b5d6d79201f` | RemoteEvent | S→C | — | Full player-data snapshot (`setPlayerData`). | playerDataController:27 |
| `abdcce8b-377f-4b7b-9b5f-4d6567966cc1` | RemoteEvent | C→S | — | Suspension height. | tuningGarage:1306 |
| `aebf731a-110e-4eab-87be-cdd6e1736d71` | RemoteEvent | C→S | — | Confirmation dialog of any other type accepted (non-buy, most likely sell). | dealership:949 |
| `af273539-0976-4dc5-bc0c-5a3e9eca1a37` | RemoteEvent | C→S | — | Start a shift (join job team). | shiftMenu:841 |
| `b20eeca6-ba8b-4102-8368-a4c0d04a80e7` | RemoteEvent | S→C | — | Spectate/watch a player (`watchPlayer`). | watchController:28 |
| `b356e03c-9f6d-4c50-91d2-193fd3681a40` | RemoteEvent | C→S | SRV← | Vehicle ignition `(vehicle, on)` | vehicleDrive:98, vehicleDisplay:301, vehicleIgnition:55, vehicleIgnition:98 |
| `b4bd8eda-7aca-4893-a04f-a291e3834987` | Function (RemoteEvent + request id) | INV | — | Load a saved build. | savedBuildRow:84 |
| `b5272a35-5311-44fd-9932-4b0a5fbe8c24` | RemoteEvent | C→S | — | Request rewarded ad for money product. | moneyAdBanner:28 |
| `b7aac264-d02f-4f54-880d-77b90dbc8ca4` | RemoteEvent | S→C | SRV→ | Interactable state broadcast `(instance, identifier, action, player)` | interactable:101, interactable:122, interactable:144, interactable:166 |
| `b98b3e4a-b9b8-4340-b702-96bf5795fa63` | RemoteEvent | C→S | — | Exit / skip tutorial | tutorialResumePrompt:92, tutorialSelectMenu:111, tutorialStatusDisplay:152, tutorialStatusDisplay:613, tutorialStatusDisplay:724, tutorialStatusDisplay:741 |
| `bae0b83a-a489-41b5-8ff0-558fcc28f0ad` | Function (RemoteEvent + request id) | INV | — | Accept a delivery job; | deliverySystem:97 |
| `bc6b0067-8e8b-4122-a966-460d941aa47f` | UnreliableRemoteEvent | S→C | — | Receives police helicopter physics snapshots; | clientPoliceHelicopter:72 |
| `be1e81a8-3741-40b2-894e-597d053bf260` | RemoteEvent | S→C | — | Refresh rewarded-ad availability. | adController:28 |
| `be442d2d-fb4e-4cac-99c4-dce842b21a4a` | RemoteEvent | C→S | SRV← | Circular saw on/off `(tool, running)` | circularSaw:76, circularSaw:148, circularSaw:158 |
| `c1bf487f-a483-4b0b-beb9-1839b362535c` | RemoteEvent | S→C | SRV→ | Destructible break rollback `(destructible, cframe, anchored)` | vehicleDestructible:91, vehicleDestructible:128 |
| `c26d96fb-bcfa-4237-8769-b3ae0ba69a29` | RemoteEvent | S→C | — | Server-triggered camera shake (`shakeCamera`). | cameraController:97 |
| `c39c539a-7dc4-4021-a37c-0eae1e9a2f3a` | RemoteEvent | S→C | SRV→ | Circular saw cut progress | circularSaw:115, circularSaw:266 |
| `c3c684ef-3f83-4bfe-9406-85a2a0d222e6` | RemoteEvent | C→S | SRV← | Vehicle siren `(vehicle, tone\|nil)` | vehicleEls:80, vehicleEls:592, vehicleEls:603, vehicleEls:616 |
| `c56690df-6ba8-4bb5-99ef-f5168ba2a4d4` | RemoteEvent | S→C | — | Enable/disable admin fly. | flyController:89 |
| `c61b57d9-a4e2-4dea-b1d8-da4b90a7f9e8` | RemoteEvent | S→C | — | List of wanted players. | wantedController:27 |
| `c672ce09-23e6-4b9c-ae54-2c78db57c98d` | RemoteEvent | S→C | SRV→ | Melee hit-marker | meleeWeaponTool:104, meleeWeaponTool:215 |
| `c7a728e7-c87c-4a62-b37e-5fdf782b4009` | UnreliableRemoteEvent | C→S | SRV← | Waist pitch replication `(pitch)` | characterWaistMovement:59, characterWaistMovement:125 |
| `c8a65865-c5ec-4077-aa77-0a55ee6defc1` | RemoteEvent | C→S | SRV← | Destructible break claim `(vehicle, destructible)` | vehicleDestructible:111, vehicleDestructible:265 |
| `c968bfa1-e377-4b69-a2ea-fbe6fbe807d5` | RemoteEvent | S→C | — | Server forces radio transmit off. | voiceRadioController:107 |
| `ca2abb86-eb42-45a0-9134-29877700a013` | RemoteEvent | C→S | SRV← | Fire hose spray `(tool, held)` | fireHoseTool:105, fireHoseTool:209 |
| `cf383dd6-44a2-45fa-9c3c-a98d7bfc3d0b` | RemoteEvent | C→S | SRV← | Generic interactable `(instance, identifier, "start"\|"stop"\|"cancel")` | interactable:62, interactable:211, interactable:231, interactable:244 |
| `cf3cdd3e-4bcd-4ee6-9d9f-9bc4730dcc09` | RemoteEvent | C→S | — | Toggle accessories visibility. | accessoriesIcon:44 |
| `d0b80bed-b5ad-49d8-a908-7a756257d4c2` | RemoteEvent | C→S | — | "Copy join link": request the join link for the current code. | accessSettings:73 |
| `d3bee6e1-f326-4a06-8786-a909eba0a54d` | RemoteEvent | S→C | — | Show a system chat message. | messengerController:34 |
| `d459b8dd-9c8f-40db-9be5-56ffe32427d3` | RemoteEvent | C→S | — | Start / resume tutorial `(tutorialType)` | tutorialCard:118, tutorialResumePrompt:84 |
| `d474879f-9c5e-4d1f-9e7a-48ae4b053c3b` | RemoteEvent | C→S | — | Anti-cheat report `(category, message)` | antiCheatController:39, antiCheatController:44, antiCheatController:162, antiCheatController:169, antiCheatController:176 |
| `d596dd6e-cec8-4908-9f3c-bf4f6cf1b6b7` | RemoteEvent | C→S | — | Remove favorite server. | serverDetails:136 |
| `d5cb002e-3407-4333-a168-c493f3ff243e` | RemoteEvent | C→S | — | Confirm paid refuel. | vehicleRefuelPopup:200 |
| `d647cebb-e151-43d0-99ec-cbc1705fa5d2` | RemoteEvent | C→S | — | "Toggle Criminal Gear" when the character already has `CriminalGear`: take gear off. | criminalApp:195 |
| `d68144d5-15d2-4417-876a-0b4bb0b32378` | RemoteEvent | C→S | — | Rotate a puzzle tile/wire of the electrical box. | electricalBoxInteractComponent:73 |
| `dc062939-8f50-4445-baa1-80d9d06d8cd2` | RemoteEvent | S→C | — | Local player hit by flashbang → screen/audio effect. | flashbangController:32 |
| `dfac7c8f-42c7-499b-8ab2-d15aad8efaaa` | RemoteEvent | C→S | SRV← | Vehicle presence lights `(vehicle, option)` | vehicleApp:612, vehicleEls:90 |
| `dfe4a52d-56c9-4239-ba2c-0523fddfde42` | RemoteEvent | C→S | SRV← | Vehicle blue lights `(vehicle, enabled, serverTime)` | vehicleEls:84, vehicleEls:588 |
| `e1e58671-bee6-4f7c-b87b-82e2052bb473` | RemoteEvent | S→C | — | Add/update an emergency incident (callout). | incidentController:33 |
| `e35f3474-9e22-4fe4-9f0a-48a303241bf1` | RemoteEvent | C→S | SRV← | Throw throwable `(tool, targetPosition)` | throwableTool:108, throwableTool:236 |
| `e38a8718-3770-41dd-a523-bcfd7794ccc8` | RemoteEvent | S→C | SRV→ | Speed/red-light camera flash | speedCameraController:28, trafficLight:552 |
| `e4a17502-bde4-4b11-b7ff-fc4763601d34` | RemoteEvent | C→S | — | Delete-mode click: remove a placed build object. | buildingSystem:346 |
| `e572fca7-1613-4b25-8157-433eac01d975` | RemoteEvent | C→S | — | "Tow Vehicle": attach the vehicle and close the menu. | vehicleTowingMenu:122 |
| `e66d5975-07c3-4ace-b172-1cd5be707f70` | RemoteEvent | C→S | SRV← | Vehicle steering `(vehicle, -1..1)` | vehicleControls:201, vehicleControls:249 |
| `e6741ef6-5774-449e-8ee0-3398ece61596` | RemoteEvent | C→S | — | Vehicle body colour `(Color3)` | tuningGarage:705, tuningGarage:729 |
| `e68af1f5-930e-4eb9-98b6-476ce52eb353` | RemoteEvent | C→S | — | "Delete Chat" (if creator) / "Leave Chat". | messengerApp:826 |
| `e776334c-579b-44ca-8c82-987bedeab88b` | RemoteEvent | C→S | — | "Send Attachment → Current Location": share your location in the chat. | messengerApp:1136 |
| `e97cf433-a133-4b21-9bbf-f688a00aac23` | Function (RemoteEvent + request id) | INV | — | Resolve a private-server join code. | enterJoinCode:35 |
| `e9d31418-6d6b-43d9-a380-20646f07af80` | RemoteEvent | S→C | — | Lightning strike effect. | lightning:57 |
| `ee7095bb-df05-4d99-9099-ee379233b2f2` | RemoteEvent | C→S | — | Voice radio transmit `(on)` | voiceRadioController:155, voiceRadioController:169 |
| `eeede98e-2b55-4e3e-bdd9-e3e6f754ae37` | RemoteEvent | C→S | — | "Toggle Criminal Gear" otherwise: put criminal gear on. | criminalApp:200 |
| `ef07dc2f-093e-471e-b05b-78a02686962f` | RemoteEvent | C→S | — | Firearm aim down sights `(tool, aiming)` | clientFirearmTool:351, clientFirearmTool:381 |
| `ef2db223-e89d-49fb-8439-748e552ffea3` | RemoteEvent | S→C | SRV→ | Hit by snowball | snowballController:30, snowball:64 |
| `efc5458a-5fcf-4ffd-a2fd-982a39e06347` | RemoteEvent | C→S | — | `detonateBombs`: detonate placed explosives. | inventoryController:161 |
| `f0ede2a9-c80c-4ceb-9a21-c5ca6cc9cd2f` | RemoteEvent | C→S | — | End shift. | shiftMenu:941 |
| `f1564d7b-63e8-457d-ab5d-b543f7a9bbb2` | RemoteEvent | C→S | SRV← | Consume item `(tool)` | consumeableTool:51, consumeableTool:87 |
| `f1782370-50c9-4535-8ddb-5b592c35d078` | RemoteEvent | C→S | — | After group-join prompt resolves: claim community reward. | communityRewardBanner:39 |
| `f3963a2b-a65c-4a99-a3d3-80440eda08f4` | RemoteEvent | C→S | — | Anti-cheat integrity report `(value)` | antiCheatController:102, antiCheatController:119 |
| `f75e4731-6a2e-4c66-b556-f7aa7401d08f` | RemoteEvent | C→S | — | Leave an incident (then `onLeave`). | incidentDetails:332 |
| `f7bffc6e-a16a-4501-9869-cbd61e1d7989` | RemoteEvent | S→C | — | Hide delivery menu. | deliverySystemController:33 |
| `fa393128-138b-4bb9-902e-e32d213315ec` | Function (RemoteEvent + request id) | INV | — | Fetch a Roblox group's roles (Promise). | groupRolePicker:40 |
| `fbd88ac7-1261-4d0d-b0dc-dcedc923a482` | RemoteEvent | C→S | — | "Generate" a new private-server join code. | accessSettings:60 |
| `fc7c0043-aaa8-4ee3-b6d8-94c055d961b0` | RemoteEvent | C→S | — | After favorite prompt completes: claim favorite reward. | favoriteRewardBanner:30 |
| `fe101622-0b0b-48fd-9db0-96fd5ddebf69` | RemoteEvent | C→S | — | Remove a player from a channel (after confirm). | messengerApp:1083 |

### Remotes with no client references

These exist in `ClientEvents`/`ClientFunctions` (and in `ReplicatedStorage.KOx`/`V6r`), but no client script or shared component references them. They are either server-only or for features the client doesn't wire up yet.

| Remote | Kind |
|---|---|
| `034c130a-012b-450f-a0a9-db0d274c73af` | RemoteEvent |
| `19fc01b9-ce9e-4511-99b0-80bcc0b4fe40` | RemoteEvent |
| `3b695a4b-2133-4d48-be97-da900a0a131f` | RemoteEvent |
| `6da400cf-5f40-4215-8d87-37e989494275` | Function (RemoteEvent + request id) |
| `c6935f19-4973-4b88-8717-42343723bb58` | RemoteEvent |
| `ffa1934c-701b-4cb3-9ed5-0d5993a6793f` | RemoteEvent |

### Totals

- Remotes declared: 184 (161 events, 3 unreliable events, 20 functions)
- Remotes referenced: 178; unreferenced: 6
- Documented call-site rows: 318 (the settingsApp "3–14" row stands for 12 sites)
- Scripts with remote references: 133 (scanned 798 LuaSourceContainers)

