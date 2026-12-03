# EMH Autoupdater
[Remote Documentation](RemoteDocs.md)

The EMH Autoupdater is a server-based version of my original and private Lua implementation, which required the script maintainer to manually update remote references after every game update that broke compatibility.

The new implementation moves the extraction process to the server, significantly reducing the workload on the client.

It also includes an archive of RemoteEvents organized by game version, allowing previously extracted references to be retained and accessed.

**Average response time:** ~0.4 seconds per request.

## What is this?

The EMH Autoupdater extracts RemoteEvent references from client bytecode and provides the corresponding identifiers and component IDs used by the project.

Traditionally, scripts handled this process entirely on the client by decompiling multiple scripts and identifying the required references themselves. This can be performance-heavy and unnecessarily increases client workload.

By moving the extraction process server-side, the client no longer needs to perform the entire extraction process locally.

## How to use

### Requirements

- [Rust](https://rustup.rs/) (stable, 1.85 or newer)

### Installation

Clone the repository and build it:

```bash
git clone https://github.com/getvortex/auto_updater.git
cd auto_updater
cargo build --release
```

### Configuration

The application is configured through environment variables, which can also be set in `.env`.

| Variable | Description | Default |
|---|---|---|
| `VERSION_CACHE` | Saves outputs to `decompiled/<version>/` and serves saved versions without decompiling. | `true` |
| `MAX_CONCURRENT_DECOMPILES` | Maximum decompiles running at once, across all requests. | `8` |
| `PORT` | Server listening port. | `4943` |
| `MEDAL_PATH` | Path to the medal binary, relative to the working directory. | `medal` (`medal.exe` on Windows) |
| `MEDAL_ENCODE_KEY` | Opcode encode key passed to medal. Roblox client bytecode uses `203`. | `203` |

### Starting the server

Start the application from the repository root, because `medal`, `.env`, `decompiled/` and `requests.log` are all looked up in the working directory:

```bash
cargo run --release
```

On startup the server launches `medal serve` on a free local port and talks to it over HTTP. If medal crashes, the next request restarts it.

Once the server is running, execute `client.lua` to test the server.

If everything is working correctly, it should print the full instance path of the `EquipRemoteEvent`.


## How to add new RemoteEvents
THIS IS KIND OF OBSOLETE AS THIS VERSION ALREADY HAS ALL REMOTE EVENTS
This guide explains how to identify and add new RemoteEvents to the autoupdater. 

For this example, we'll find the RemoteEvent responsible for equipping tools.

### 1. Find the script containing the RemoteEvent

First, identify which client script handles the interaction you're looking for.

For example, tool equipping is handled by the inventory system, so the `InventoryController` is a good place to start.

### 2. Add the script to the client

Open `client.lua` and check whether the script is already in the `scripts` table (about 110 scripts are). If it isn't, add an entry: the name the server uses, the root (`PS` = `LocalPlayer.PlayerScripts.Code`, `RS` = `ReplicatedStorage.Code`), and the path under that root.

Example:

```lua
{"inventoryController", "PS", "controllers.inventoryController"},
```

Make sure to use the exact same script name on the server side. If a script is missing in the game, the client warns and sends the others anyway.

### 3. Identify the RemoteEvent's position

If the script only contains one RemoteEvent call, you can skip directly to step 4.

If there are multiple RemoteEvent calls, you need to identify the position of the one you're looking for.

An easy way to do this is to copy the decompiled script into ChatGPT and ask:

> List the remote calls in the order they appear in the code and briefly explain what each one does.

ChatGPT will list the RemoteEvent calls in their order of appearance.

Positions are counted in medal's output, which can order code differently from your executor's decompiler. For example, Potassium shows `buildingSystem`'s delete call first, but medal shows the place call first. When in doubt, decompile the bytecode with `./medal decompile -i script.bin -o script.lua` and count there.

For example, in the `InventoryController`, equipping tools is RemoteEvent **#2**.

### 4. Add the RemoteEvent to the table

Most remotes go in the `EXTRA` table in `src/remotes.rs`, one row each:

```rust
("EquipRemoteEvent", "inventoryController", Pick(1), Kind::Remote),
```

- **Name** – The identifier used to access the RemoteEvent from your script.
- **Script** – The script name from `client.lua`.
- **Position** – `Pick(n)` is the n-th remote (counting from 0) that the script calls, fires, broadcasts or connects to, as found by `get_all_remotes()`. Use `Ref(n)` instead when the remote is stored in a local before it is used (`local v = x["id"]`) or only used with methods like `:predict()`. It counts every `x["<guid>"]` access in order.
- **Kind** – `Kind::Remote` writes the RemoteEvent instance path, `Kind::Function` a RemoteFunction instance path, and `Kind::Plain` only the id as a string. Plain was originally used for metatable-based remote blocking, but is somewhat obsolete since you can access `instance.Name` directly.

If a script or position can't be found, that entry is `nil` in the output and a warning is logged, so one broken row doesn't break the whole config.

The core fields at the top of `build()` (the original set, such as `SilentAimRemote`) work the other way: if one fails, the whole request fails with a 422. Use these only for remotes your script can't work without.

Rebuild with `cargo build --release` and restart the server afterwards.

### 5. Check the result

Run `client.lua` and look up your new name in the returned table. To check the GUID, look it up in a remote reference or in the decompiled script.

### 6. Access the RemoteEvent from your script

Once the entry has been added to the table, you can access it from your Lua script.

For example:

```lua
local config = loadstring(remotes)

config.EquipRemoteEvent:FireServer("Taser")
```

`EquipRemoteEvent` is the name you passed to `Field::remote`.

### 7. Check for changes after game updates

Always verify your RemoteEvent references after every game update.

Developers may restructure their code, move RemoteEvent calls, or introduce new ones. This can change the order in which the events appear and cause previously working indices to point to different RemoteEvents.

If that happens, repeat the extraction process and update the corresponding entries in `src/remotes.rs`. The `EXTRA` table was mapped against version 3.16.5 (PlaceVersion 13753).

## RemoteEvent Archive

The autoupdater also maintains an archive of extracted RemoteEvents organized by game version.


