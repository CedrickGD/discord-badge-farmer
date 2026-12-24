/// Built-in games, grouped into tray submenus.
///
/// `exe` is copied verbatim from Discord's detectable-applications list
/// (`https://discord.com/api/v10/applications/detectable`, win32 entries,
/// non-launchers). Some entries are relative paths (for example
/// `win64/cs2.exe`); Discord matches those against the process path suffix, so
/// the carrier is placed under the same relative folders inside the carrier
/// directory. Plain names work directly.
#[derive(Clone, Copy, Debug)]
pub struct Game {
    pub name: &'static str,
    pub category: &'static str,
    pub exe: &'static str,
    pub title: &'static str,
}

pub const CAT_POPULAR: &str = "Popular";
pub const CAT_SURVIVAL: &str = "Survival & Shooters";
pub const CAT_INDIE: &str = "Indie & Co-op";
pub const CAT_STRATEGY: &str = "Strategy & Sim";
pub const CAT_ADULT: &str = "18+ (Steam)";

pub const CATEGORIES: &[&str] = &[
    CAT_POPULAR,
    CAT_SURVIVAL,
    CAT_INDIE,
    CAT_STRATEGY,
    CAT_ADULT,
];

pub const GAMES: &[Game] = &[
    // ----- Popular ---------------------------------------------------------
    Game { name: "Overwatch", category: CAT_POPULAR, exe: "overwatch.exe", title: "Overwatch" },
    Game { name: "Grand Theft Auto V Legacy", category: CAT_POPULAR, exe: "gta5.exe", title: "Grand Theft Auto V" },
    Game { name: "ELDEN RING", category: CAT_POPULAR, exe: "game/eldenring.exe", title: "ELDEN RING" },
    Game { name: "Baldur's Gate III", category: CAT_POPULAR, exe: "bin/bg3.exe", title: "Baldur's Gate 3" },
    Game { name: "Cyberpunk 2077", category: CAT_POPULAR, exe: "cyberpunk2077.exe", title: "Cyberpunk 2077" },
    Game { name: "The Witcher 3: Wild Hunt", category: CAT_POPULAR, exe: "witcher3.exe", title: "The Witcher 3: Wild Hunt" },
    Game { name: "Red Dead Redemption 2", category: CAT_POPULAR, exe: "red dead redemption 2/rdr2.exe", title: "Red Dead Redemption 2" },
    Game { name: "The Elder Scrolls V: Skyrim - Special Edition", category: CAT_POPULAR, exe: "skyrim special edition/skyrimse.exe", title: "Skyrim Special Edition" },
    Game { name: "Fallout 4", category: CAT_POPULAR, exe: "fallout4.exe", title: "Fallout 4" },
    Game { name: "ROBLOX", category: CAT_POPULAR, exe: "robloxplayerbeta.exe", title: "Roblox" },
    Game { name: "League of Legends", category: CAT_POPULAR, exe: "league of legends.exe", title: "League of Legends (TM) Client" },
    Game { name: "World of Warcraft", category: CAT_POPULAR, exe: "_retail_/wow-64.exe", title: "World of Warcraft" },
    Game { name: "Marvel Rivals", category: CAT_POPULAR, exe: "win64/marvel-win64-shipping.exe", title: "Marvel Rivals" },
    Game { name: "VALORANT", category: CAT_POPULAR, exe: "win64/valorant-win64-shipping.exe", title: "VALORANT" },
    Game { name: "Diablo IV", category: CAT_POPULAR, exe: "diablo iv/diablo iv.exe", title: "Diablo IV" },
    Game { name: "Destiny 2", category: CAT_POPULAR, exe: "destiny2.exe", title: "Destiny 2" },
    Game { name: "Warframe", category: CAT_POPULAR, exe: "warframe.exe", title: "Warframe" },
    Game { name: "Rainbow Six Siege", category: CAT_POPULAR, exe: "rainbowsix.exe", title: "Rainbow Six Siege" },

    // ----- Survival & Shooters --------------------------------------------
    Game { name: "ARK: Survival Evolved", category: CAT_SURVIVAL, exe: "shootergame.exe", title: "ARK: Survival Evolved" },
    Game { name: "ARK: Survival Ascended", category: CAT_SURVIVAL, exe: "win64/arkascended_be.exe", title: "ARK: Survival Ascended" },
    Game { name: "Rust", category: CAT_SURVIVAL, exe: "rustclient.exe", title: "Rust" },
    Game { name: "Counter-Strike 2", category: CAT_SURVIVAL, exe: "win64/cs2.exe", title: "Counter-Strike 2" },
    Game { name: "Apex Legends", category: CAT_SURVIVAL, exe: "apex/r5apex.exe", title: "Apex Legends" },
    Game { name: "PUBG: BATTLEGROUNDS", category: CAT_SURVIVAL, exe: "tslgame.exe", title: "PUBG: BATTLEGROUNDS" },
    Game { name: "DayZ", category: CAT_SURVIVAL, exe: "dayz.exe", title: "DayZ" },
    Game { name: "Escape from Tarkov", category: CAT_SURVIVAL, exe: "escapefromtarkov.exe", title: "Escape from Tarkov" },
    Game { name: "HELLDIVERS 2", category: CAT_SURVIVAL, exe: "bin/helldivers2.exe", title: "HELLDIVERS 2" },
    Game { name: "Palworld", category: CAT_SURVIVAL, exe: "win64/palworld-win64-shipping.exe", title: "Palworld" },
    Game { name: "Valheim", category: CAT_SURVIVAL, exe: "valheim/valheim.exe", title: "Valheim" },
    Game { name: "The Forest", category: CAT_SURVIVAL, exe: "theforest.exe", title: "The Forest" },
    Game { name: "Sons of the Forest", category: CAT_SURVIVAL, exe: "sons of the forest/sonsoftheforest.exe", title: "Sons Of The Forest" },
    Game { name: "7 Days to Die", category: CAT_SURVIVAL, exe: "7daystodie.exe", title: "7 Days to Die" },
    Game { name: "Unturned", category: CAT_SURVIVAL, exe: "unturned.exe", title: "Unturned" },
    Game { name: "Satisfactory", category: CAT_SURVIVAL, exe: "factorygame-win64-shipping.exe", title: "Satisfactory" },
    Game { name: "Subnautica", category: CAT_SURVIVAL, exe: "subnautica.exe", title: "Subnautica" },
    Game { name: "No Man's Sky", category: CAT_SURVIVAL, exe: "nms.exe", title: "No Man's Sky" },
    Game { name: "Sea of Thieves", category: CAT_SURVIVAL, exe: "sotgame.exe", title: "Sea of Thieves" },
    Game { name: "VRChat", category: CAT_SURVIVAL, exe: "vrchat/vrchat.exe", title: "VRChat" },
    Game { name: "Phasmophobia", category: CAT_SURVIVAL, exe: "phasmophobia/phasmophobia.exe", title: "Phasmophobia" },
    Game { name: "Project Zomboid", category: CAT_SURVIVAL, exe: "projectzomboid64.exe", title: "Project Zomboid" },

    // ----- Indie & Co-op ---------------------------------------------------
    Game { name: "Celeste", category: CAT_INDIE, exe: "celeste.exe", title: "Celeste" },
    Game { name: "Hades", category: CAT_INDIE, exe: "hades.exe", title: "Hades" },
    Game { name: "Cuphead", category: CAT_INDIE, exe: "cuphead.exe", title: "Cuphead" },
    Game { name: "Hollow Knight", category: CAT_INDIE, exe: "hollow_knight.exe", title: "Hollow Knight" },
    Game { name: "Terraria", category: CAT_INDIE, exe: "terraria.exe", title: "Terraria" },
    Game { name: "Stardew Valley", category: CAT_INDIE, exe: "stardew valley.exe", title: "Stardew Valley" },
    Game { name: "Vampire Survivors", category: CAT_INDIE, exe: "vampiresurvivors/vampiresurvivors.exe", title: "Vampire Survivors" },
    Game { name: "Slay the Spire", category: CAT_INDIE, exe: "slaythespire.exe", title: "Slay the Spire" },
    Game { name: "Dead Cells", category: CAT_INDIE, exe: "deadcells.exe", title: "Dead Cells" },
    Game { name: "UNDERTALE", category: CAT_INDIE, exe: "undertale.exe", title: "UNDERTALE" },
    Game { name: "Portal 2", category: CAT_INDIE, exe: "portal2.exe", title: "Portal 2" },
    Game { name: "The Binding of Isaac: Rebirth", category: CAT_INDIE, exe: "isaac-ng.exe", title: "The Binding of Isaac: Rebirth" },
    Game { name: "Lethal Company", category: CAT_INDIE, exe: "lethal company/lethal company.exe", title: "Lethal Company" },
    Game { name: "Content Warning", category: CAT_INDIE, exe: "content warning/content warning.exe", title: "Content Warning" },
    Game { name: "R.E.P.O.", category: CAT_INDIE, exe: "repo/repo.exe", title: "R.E.P.O." },
    Game { name: "Schedule I", category: CAT_INDIE, exe: "schedule i/schedule i.exe", title: "Schedule I" },
    Game { name: "Among Us", category: CAT_INDIE, exe: "among us/among us.exe", title: "Among Us" },
    Game { name: "Overcooked! 2", category: CAT_INDIE, exe: "overcooked2.exe", title: "Overcooked! 2" },
    Game { name: "It Takes Two", category: CAT_INDIE, exe: "win64/ittakestwo.exe", title: "It Takes Two" },
    Game { name: "Balatro", category: CAT_INDIE, exe: "balatro/balatro.exe", title: "Balatro" },
    Game { name: "Doki Doki Literature Club!", category: CAT_INDIE, exe: "ddlc.exe", title: "Doki Doki Literature Club!" },

    // ----- Strategy & Sim --------------------------------------------------
    Game { name: "Factorio", category: CAT_STRATEGY, exe: "factorio.exe", title: "Factorio" },
    Game { name: "RimWorld", category: CAT_STRATEGY, exe: "rimworldwin.exe", title: "RimWorld" },
    Game { name: "Kerbal Space Program", category: CAT_STRATEGY, exe: "ksp_x64.exe", title: "Kerbal Space Program" },
    Game { name: "Cities: Skylines", category: CAT_STRATEGY, exe: "cities.exe", title: "Cities: Skylines" },
    Game { name: "Cities: Skylines II", category: CAT_STRATEGY, exe: "cities skylines ii/cities2.exe", title: "Cities: Skylines II" },
    Game { name: "Sid Meier's Civilization VI", category: CAT_STRATEGY, exe: "civilizationvi.exe", title: "Sid Meier's Civilization VI" },
    Game { name: "Hearts of Iron IV", category: CAT_STRATEGY, exe: "hoi4.exe", title: "Hearts of Iron IV" },
    Game { name: "Europa Universalis IV", category: CAT_STRATEGY, exe: "eu4.exe", title: "Europa Universalis IV" },
    Game { name: "Crusader Kings III", category: CAT_STRATEGY, exe: "binaries/ck3.exe", title: "Crusader Kings III" },
    Game { name: "Age of Empires IV", category: CAT_STRATEGY, exe: "age of empires iv/reliccardinal.exe", title: "Age of Empires IV" },

    // ----- 18+ (Steam) -----------------------------------------------------
    Game { name: "HuniePop", category: CAT_ADULT, exe: "huniepop.exe", title: "HuniePop" },
    Game { name: "HuniePop 2: Double Date", category: CAT_ADULT, exe: "huniepop 2 - double date/huniepop 2 - double date.exe", title: "HuniePop 2: Double Date" },
    Game { name: "HunieCam Studio", category: CAT_ADULT, exe: "huniecamstudio.exe", title: "HunieCam Studio" },
    Game { name: "House Party", category: CAT_ADULT, exe: "houseparty.exe", title: "House Party" },
    Game { name: "Mirror", category: CAT_ADULT, exe: "mirror/game.exe", title: "Mirror" },
    Game { name: "Booty Calls", category: CAT_ADULT, exe: "booty calls/bootycalls.exe", title: "Booty Calls" },
    Game { name: "FreshWomen", category: CAT_ADULT, exe: "freshwomen/freshwomen.exe", title: "FreshWomen" },
    Game { name: "Subverse", category: CAT_ADULT, exe: "win64/subverse-win64-shipping.exe", title: "Subverse" },
    Game { name: "OnlyCans: Thirst Date", category: CAT_ADULT, exe: "onlycans/onlycans thirst date.exe", title: "OnlyCans: Thirst Date" },
    Game { name: "DEEP SPACE WAIFU", category: CAT_ADULT, exe: "deep space waifu.exe", title: "DEEP SPACE WAIFU" },
    Game { name: "LEWDAPOCALYPSE Hentai Evil", category: CAT_ADULT, exe: "lewdapocalypse/lewdapocalypse.exe", title: "LEWDAPOCALYPSE Hentai Evil" },
    Game { name: "Hentai vs. Furries", category: CAT_ADULT, exe: "win64/avf2-win64-shipping.exe", title: "Hentai vs. Furries" },
    Game { name: "Hooked on You: A Dead by Daylight Dating Sim", category: CAT_ADULT, exe: "hooked on you/hooked on you.exe", title: "Hooked on You: A Dead by Daylight Dating Sim" },
    Game { name: "Dream Daddy: A Dad Dating Simulator", category: CAT_ADULT, exe: "dream daddy/ddadds.exe", title: "Dream Daddy: A Dad Dating Simulator" },
    Game { name: "Being a DIK", category: CAT_ADULT, exe: "being a dik/beingadik.exe", title: "Being a DIK" },
    Game { name: "Treasure of Nadia", category: CAT_ADULT, exe: "treasure of nadia/game.exe", title: "Treasure of Nadia" },
    Game { name: "Acting Lessons", category: CAT_ADULT, exe: "windows-i686/actinglessons.exe", title: "Acting Lessons" },
    Game { name: "College Kings", category: CAT_ADULT, exe: "college kings/collegekings.exe", title: "College Kings" },
    Game { name: "FlipWitch - Forbidden Sex Hex", category: CAT_ADULT, exe: "steambuild1.5/flipwitch.exe", title: "FlipWitch - Forbidden Sex Hex" },
    Game { name: "Crush Crush", category: CAT_ADULT, exe: "crushcrush.exe", title: "Crush Crush" },
    Game { name: "Booty Farm", category: CAT_ADULT, exe: "booty farm/booty farm.exe", title: "Booty Farm" },
    Game { name: "Waifu Shop", category: CAT_ADULT, exe: "waifu shop/waifu shop.exe", title: "Waifu Shop" },
    Game { name: "Doki Doki Literature Club Plus!", category: CAT_ADULT, exe: "doki doki literature club plus/doki doki literature club plus.exe", title: "Doki Doki Literature Club Plus!" },
];

pub fn default_game() -> Game {
    GAMES[0]
}

/// Normalise a relative executable path for comparisons and storage:
/// backslashes become forward slashes, leading "./" is dropped, ASCII
/// lowercase.
pub fn normalize_exe(exe: &str) -> String {
    let mut s = exe.trim().replace('\\', "/");
    while let Some(rest) = s.strip_prefix("./") {
        s = rest.to_string();
    }
    s.to_ascii_lowercase()
}

pub fn same_exe(a: &str, b: &str) -> bool {
    normalize_exe(a) == normalize_exe(b)
}

pub fn find_by_exe(exe: &str) -> Option<Game> {
    let wanted = normalize_exe(exe);
    GAMES.iter().copied().find(|g| normalize_exe(g.exe) == wanted)
}
