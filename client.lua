local HttpService = game:GetService("HttpService")
local Players = game:GetService("Players")

local LocalPlayer = Players.LocalPlayer
local PlayerGui = LocalPlayer:WaitForChild("PlayerGui")

function getinstancepath(instance)
    local rs = game:GetService("ReplicatedStorage")
    local path = {}

    local current = instance
    while current and current ~= rs do
        table.insert(path, 1, current.Name)
        current = current.Parent
    end

    local output = 'game:GetService("ReplicatedStorage")'

    for _, name in ipairs(path) do
        output = output .. string.format('["%s"]', name)
    end

    return output
end

local function getGameVersion()
    for _, obj in ipairs(PlayerGui:GetDescendants()) do
        if obj:IsA("TextLabel")
            and obj.AnchorPoint == Vector2.new(1, 1)
            and obj.Position == UDim2.new(0.995, 0, 0.995, 0)
            and obj.Size == UDim2.new(0.2, 0, 0.02, 0) then

            local version = obj.Text:match("(%d+%.%d+%.%d+)")
            if version then
                return version
            end
        end
    end

    return "unknown"
end

-- PS = LocalPlayer.PlayerScripts.Code, RS = ReplicatedStorage.Code
local roots = {
    PS = LocalPlayer:WaitForChild("PlayerScripts"):WaitForChild("Code"),
    RS = game:GetService("ReplicatedStorage"):WaitForChild("Code"),
}

-- Looks up a dotted path under a root. Returns nil if any part is missing,
-- so one moved script doesn't stop the others from being sent.
local function resolve(root, path)
    local current = roots[root]
    for part in string.gmatch(path, "[^%.]+") do
        current = current and current:FindFirstChild(part)
    end
    return current
end

-- {name the server uses, root, path under the root}
local scripts = {
    {"globalNetworking", "RS", "modules.globalNetworking"},

    -- PlayerScripts components
    {"clientPoliceHelicopter", "PS", "components.clientPoliceHelicopter"},
    {"clientFirearmTool", "PS", "components.firearm.clientFirearmTool"},
    {"electricalBoxClientComponent", "PS", "components.robberies.electricalBox.electricalBoxClientComponent"},
    {"electricalBoxInteractComponent", "PS", "components.robberies.electricalBox.electricalBoxInteractComponent"},
    {"safeKeypadClientComponent", "PS", "components.robberies.safeKeypadClientComponent"},
    {"clientVehicleHeadlights", "PS", "components.vehicle.clientVehicleHeadlights"},
    {"clientVehicleHorn", "PS", "components.vehicle.clientVehicleHorn"},
    {"vehicleDrive", "PS", "components.vehicle.vehicleDrive"},

    -- PlayerScripts controllers
    {"adController", "PS", "controllers.adController"},
    {"antiCheatController", "PS", "controllers.antiCheatController"},
    {"cameraController", "PS", "controllers.cameraController"},
    {"characterStaminaController", "PS", "controllers.character.characterStaminaController"},
    {"deliverySystemController", "PS", "controllers.deliverySystemController"},
    {"espController", "PS", "controllers.espController"},
    {"flashbangController", "PS", "controllers.flashbangController"},
    {"flyController", "PS", "controllers.flyController"},
    {"focusedController", "PS", "controllers.focusedController"},
    {"hintController", "PS", "controllers.hintController"},
    {"incidentController", "PS", "controllers.incidentController"},
    {"inventoryController", "PS", "controllers.inventoryController"},
    {"menuCameraController", "PS", "controllers.menuCameraController"},
    {"messengerController", "PS", "controllers.messengerController"},
    {"networkSynchronizationController", "PS", "controllers.networkSynchronizationController"},
    {"notificationController", "PS", "controllers.notificationController"},
    {"playerDataController", "PS", "controllers.playerDataController"},
    {"playerInfoController", "PS", "controllers.playerInfoController"},
    {"playerRankController", "PS", "controllers.playerRankController"},
    {"projectileController", "PS", "controllers.projectile.projectileController"},
    {"reservedServerDataController", "PS", "controllers.reservedServerDataController"},
    {"serverConfigController", "PS", "controllers.serverConfigController"},
    {"shiftDataController", "PS", "controllers.shiftDataController"},
    {"snowballController", "PS", "controllers.snowballController"},
    {"speedCameraController", "PS", "controllers.speedCameraController"},
    {"startScreenController", "PS", "controllers.startScreenController"},
    {"tutorialController", "PS", "controllers.tutorial.tutorialController"},
    {"vehicleTowController", "PS", "controllers.vehicleTowController"},
    {"voiceRadioController", "PS", "controllers.voiceRadioController"},
    {"wantedController", "PS", "controllers.wantedController"},
    {"watchController", "PS", "controllers.watchController"},

    -- PlayerScripts layout components
    {"adminApp", "PS", "layout.components.apps.adminApp"},
    {"accessSettings", "PS", "layout.components.apps.adminApp.accessSettings"},
    {"buildingTools", "PS", "layout.components.apps.adminApp.building.buildingTools"},
    {"presetBuildRow", "PS", "layout.components.apps.adminApp.building.presetBuildRow"},
    {"savedBuildRow", "PS", "layout.components.apps.adminApp.building.savedBuildRow"},
    {"savedBuilds", "PS", "layout.components.apps.adminApp.building.savedBuilds"},
    {"generalSettings", "PS", "layout.components.apps.adminApp.generalSettings"},
    {"groupRolePicker", "PS", "layout.components.apps.adminApp.groupConnections.groupRolePicker"},
    {"bans", "PS", "layout.components.apps.adminApp.moderation.bans"},
    {"moderators", "PS", "layout.components.apps.adminApp.moderation.moderators"},
    {"buildingPackage", "PS", "layout.components.apps.adminApp.packages.building"},
    {"bankApp", "PS", "layout.components.apps.bankApp"},
    {"criminalApp", "PS", "layout.components.apps.criminalApp"},
    {"emergencyApp", "PS", "layout.components.apps.emergencyApp"},
    {"messengerApp", "PS", "layout.components.apps.messengerApp"},
    {"enterJoinCode", "PS", "layout.components.apps.serverApp.enterJoinCode"},
    {"onlineServers", "PS", "layout.components.apps.serverApp.onlineServers"},
    {"serverDetails", "PS", "layout.components.apps.serverApp.serverDetails"},
    {"settingsApp", "PS", "layout.components.apps.settingsApp"},
    {"vehicleApp", "PS", "layout.components.apps.vehicleApp"},
    {"incidentDetails", "PS", "layout.components.incidents.incidentDetails"},
    {"communityRewardBanner", "PS", "layout.components.shop.communityRewardBanner"},
    {"favoriteRewardBanner", "PS", "layout.components.shop.favoriteRewardBanner"},
    {"gamepassCard", "PS", "layout.components.shop.gamepassCard"},
    {"moneyAdBanner", "PS", "layout.components.shop.moneyAdBanner"},
    {"tutorialCard", "PS", "layout.components.tutorial.tutorialCard"},

    -- PlayerScripts guis
    {"buildingSystem", "PS", "layout.guis.buildingSystem"},
    {"cuffingSystem", "PS", "layout.guis.cuffingSystem"},
    {"dealership", "PS", "layout.guis.dealership"},
    {"deliverySystem", "PS", "layout.guis.deliverySystem"},
    {"downedDisplay", "PS", "layout.guis.downedDisplay"},
    {"incidentSystem", "PS", "layout.guis.incidentSystem"},
    {"itemDropSystem", "PS", "layout.guis.itemDropSystem"},
    {"itemStore", "PS", "layout.guis.itemStore"},
    {"shiftMenu", "PS", "layout.guis.shiftMenu"},
    {"shopSystem", "PS", "layout.guis.shopSystem"},
    {"tuningGarage", "PS", "layout.guis.tuningGarage"},
    {"turnableLadderDisplay", "PS", "layout.guis.turnableLadderDisplay"},
    {"tutorialResumePrompt", "PS", "layout.guis.tutorialResumePrompt"},
    {"vehicleDisplay", "PS", "layout.guis.vehicleDisplay"},
    {"vehicleRefuelPopup", "PS", "layout.guis.vehicleRefuelPopup"},
    {"vehicleRepairPopup", "PS", "layout.guis.vehicleRepairPopup"},
    {"vehicleTowingMenu", "PS", "layout.guis.vehicleTowingMenu"},
    {"accessoriesIcon", "PS", "layout.topbar.left.accessoriesIcon"},
    {"lightning", "PS", "modules.weather.lightning"},

    -- ReplicatedStorage components (shared client/server code)
    {"characterFists", "RS", "components.character.characterFists"},
    {"characterWaistMovement", "RS", "components.character.characterWaistMovement"},
    {"vehicleDestructible", "RS", "components.destructible.vehicleDestructible"},
    {"driveSeatInteractable", "RS", "components.interactables.driveSeatInteractable"},
    {"handcuffsInteractable", "RS", "components.interactables.handcuffsInteractable"},
    {"interactable", "RS", "components.interactables.interactable"},
    {"itemCollectInteractable", "RS", "components.interactables.itemCollectInteractable"},
    {"moneyCollectInteractable", "RS", "components.interactables.moneyCollectInteractable"},
    {"moneyDropInteractable", "RS", "components.interactables.moneyDropInteractable"},
    {"circularSaw", "RS", "components.tools.circularSaw"},
    {"consumeableTool", "RS", "components.tools.consumeableTool"},
    {"fireHoseTool", "RS", "components.tools.fireHoseTool"},
    {"ladderTool", "RS", "components.tools.ladderTool"},
    {"meleeWeaponTool", "RS", "components.tools.meleeWeaponTool"},
    {"placeableTool", "RS", "components.tools.placeableTool"},
    {"radarGunTool", "RS", "components.tools.radarGunTool"},
    {"sandbagTool", "RS", "components.tools.sandbagTool"},
    {"tapeTool", "RS", "components.tools.tapeTool"},
    {"taserTool", "RS", "components.tools.taserTool"},
    {"throwableTool", "RS", "components.tools.throwableTool"},
    {"vehicleControls", "RS", "components.vehicle.vehicleControls"},
    {"vehicleEls", "RS", "components.vehicle.vehicleEls"},
    {"vehicleHealth", "RS", "components.vehicle.vehicleHealth"},
    {"vehicleIndicators", "RS", "components.vehicle.vehicleIndicators"},
    {"vehicleTurnableLadder", "RS", "components.vehicle.vehicleTurnableLadder"},
}

local weatherpath

local ok, result = pcall(function()
    return getinstancepath(
        require(game:GetService("ReplicatedStorage").Code.assets.values).default.Weather
    )
end)

if ok then
    weatherpath = result
else
    weatherpath = nil
end

local archive = {
    version = getGameVersion(),
    weather = weatherpath
}

for _, entry in ipairs(scripts) do
    local name, root, path = entry[1], entry[2], entry[3]
    local obj = resolve(root, path)

    local ok, bytecode = pcall(getscriptbytecode, obj)
    if obj and ok and bytecode then
        archive[name] = crypt.base64encode(bytecode)
    else
        warn(("Failed to dump %s (%s.%s)"):format(name, root, path))
    end
end

local encoded = HttpService:JSONEncode(archive)

local response = request({
    Url = "http://localhost:4943/process",
    Method = "POST",
    Headers = {
        ["Content-Type"] = "application/json"
    },
    Body = encoded
})
config = loadstring(HttpService:JSONDecode(response.Body).output)()
print(config.EquipRemoteEvent:GetFullName())
