//! NPC chat-say broadcasts (moved from helpers).
//!
//! CT_0's `NpcSay` carries only a literal string: the Interlude client has no
//! `NpcString` table, so every line the scripts address by a (later-chronicle)
//! `NpcStringId` is resolved to its English text here, the way CT_0's own
//! scripts hard-code it (`new NpcSay(npc, NPC_GENERAL, "Removing intruders.")`).

use crate::game_loop::net::broadcast;
use crate::model::npc::Npc;
use crate::network::server_packets::{self, CHAT_NPC_GENERAL};
use crate::world::World;

/// `npc.broadcastPacket(new NpcSay(npc, NPC_GENERAL, text))` for a line the
/// script names by `NpcStringId` — an NPC says it to everyone nearby.
///
/// Lifted out of `QuestCtx` so a **boss script** can use it: the body only ever
/// needed the world and the speaker, and the quest coupling was incidental.
/// `QuestCtx::npc_say` now delegates here.
pub(crate) fn npc_say(world: &World, npc_oid: i32, npc_string_id: i32) {
    npc_say_param(world, npc_oid, npc_string_id, None);
}

/// [`npc_say`] with the line's single `$s1` filled in server-side (CT_0 builds
/// the whole sentence before sending it).
pub(crate) fn npc_say_param(world: &World, npc_oid: i32, npc_string_id: i32, param: Option<&str>) {
    let Some(npc) = world.objects.get_component::<Npc>(&npc_oid) else {
        return;
    };
    let Some(pkt) = npc_string_packet(npc_oid, npc.npc_id, CHAT_NPC_GENERAL, npc_string_id, param)
    else {
        return;
    };
    broadcast::broadcast_from(world, npc_oid, &pkt);
}

/// `npc.broadcastSay(NPC_GENERAL, text)` — a literal-text chat bubble.
pub(crate) fn npc_say_text(world: &World, npc_oid: i32, text: &str) {
    let Some(npc) = world.objects.get_component::<Npc>(&npc_oid) else {
        return;
    };
    let pkt = server_packets::npc_say(npc_oid, CHAT_NPC_GENERAL, npc.npc_id, text);
    broadcast::broadcast_from(world, npc_oid, &pkt);
}

/// `World.broadcastToVisiblePlayers(npc, new NpcSay(npc, NPC_SHOUT, text))`.
pub(crate) fn npc_shout_text(world: &World, npc_oid: i32, text: &str) {
    let Some(npc) = world.objects.get_component::<Npc>(&npc_oid) else {
        return;
    };
    let pkt = server_packets::npc_say(npc_oid, server_packets::CHAT_NPC_SHOUT, npc.npc_id, text);
    broadcast::broadcast_from(world, npc_oid, &pkt);
}

/// The `NpcSay` for an `NpcStringId` line: its English text with `$s1`
/// replaced by `param`. `None` (and a debug log) for an id this table does not
/// carry — sending the raw id would print garbage on an Interlude client.
pub(crate) fn npc_string_packet(
    npc_oid: i32,
    npc_id: i32,
    chat_type: i32,
    npc_string_id: i32,
    param: Option<&str>,
) -> Option<Vec<u8>> {
    let Some(text) = npc_string_text(npc_string_id) else {
        tracing::debug!("NpcSay: no Interlude text for npc string {npc_string_id}");
        return None;
    };
    let text = match param {
        Some(p) => text.replace("$s1", p),
        None => text.to_string(),
    };
    Some(server_packets::npc_say(npc_oid, chat_type, npc_id, &text))
}

/// The English text of the `NpcStringId` lines the scripts speak (taken from
/// the Classic `NpcStringId` table the port was written against).
pub(crate) fn npc_string_text(npc_string_id: i32) -> Option<&'static str> {
    Some(match npc_string_id {
        2005 => "Are you trying to tame me? Don't do that!",
        2006 => "Don't give such a thing. You can endanger yourself!",
        2007 => "Yuck! What is this? It tastes terrible!",
        2008 => "I'm hungry. Give me a little more, please.",
        2009 => "What is this? Is this edible?",
        2010 => "Don't worry about me.",
        2011 => "Thank you. That was delicious!",
        2012 => "I think I am starting to like you!",
        2013 => "Eeeeek! Eeeeek!",
        2014 => "Don't keep trying to tame me. I don't want to be tamed.",
        2015 => "It is just food to me. Although it may also be your hand.",
        2016 => "If I keep eating like this, won't I become fat? *chomp chomp*",
        2017 => "Why do you keep feeding me?",
        2018 => "Don't trust me. I'm afraid I may betray you later.",
        2019 => "Grrrrr....",
        2020 => "You brought this upon yourself...!",
        2021 => "I feel strange...! I keep having these evil thoughts...!",
        2022 => "Alas... so this is how it all ends...",
        2023 => "I don't feel so good... Oh, my mind is very troubled...!",
        2024 => "$s1, so what do you think it is like to be tamed?",
        2025 => {
            "$s1, whenever I see spice, I think I will miss your hand that used to feed it to me."
        }
        2026 => "$s1, don't go to the village. I don't have the strength to follow you.",
        2027 => "Thank you for trusting me, $s1. I hope I will be helpful to you.",
        2028 => "$s1, will I be able to help you?",
        2029 => "I guess it's just my animal magnetism.",
        2030 => "Too much spicy food makes me sweat like a beast.",
        2031 => "Animals need love too.",
        2114 => "What did you just do to me?",
        8058 => "Help me!",
        8059 => "Don't miss!",
        8060 => "Keep pushing!",
        8165 => "Einhasad is calling me.",
        23060 => "START DUEL",
        23061 => "RULE VIOLATION",
        23062 => "I LOSE",
        23063 => "Whhiisshh!",
        23065 => "I'm sorry, Lord!",
        23066 => "Whish! Fight!",
        23068 => "Lost! Sorry, Lord!",
        23072 => "So shall we start?!",
        23074 => "Ugh! I lost...!",
        23075 => "I'll walk all over you!",
        23077 => "Ugh! Can this be happening?!",
        31603 => "Why do you oppress us so?",
        33511 => "We'll take the property of the ancient empire!",
        40306 => "You childish fool, do you think you can catch me?",
        40307 => "I must do something about this shameful incident...",
        40909 => "The sacred flame is ours!",
        40910 => "Arrghh...we shall never.. surrender...",
        40913 => "As you wish, master!",
        42231 => "Hey, it seems like you need my help, doesn't it?",
        42232 => "Almost got it... Ouch! Stop! Damn these bloody manacles!",
        42233 => "Oh, that smarts!",
        42234 => "Hey, master! Pay attention! I'm dying over here!",
        42235 => "What have I done to deserve this?",
        42236 => "Oh, this is just great! What are you going to do now?",
        42237 => "You inconsiderate moron! Can't you even take care of little old me?!",
        42238 => "Oh no! The man who eats one's sins has died! Penitence is further away~!",
        42239 => "Using a special skill here could trigger a bloodbath!",
        42240 => "Hey, what do you expect of me?",
        42241 => "Ugggggh! Push! It's not coming out!",
        42242 => "Ah, I missed the mark!",
        42243 => "Yawwwwn! It's so boring here. We should go and find some action!",
        42244 => "Hey, if you continue to waste time you will never finish your penance!",
        42245 => "I know you don't like me. The feeling is mutual!",
        42246 => "I need a drink.",
        42247 => {
            "Oh, this is dragging on too long... At this rate I won't make it home before the seven seals are broken."
        }
        60000 => "I'll start the furnace mechanism. Watch for the pattern.",
        99702 => "What are you looking at?",
        1_000_001 => "A non-permitted target has been discovered.",
        1_000_002 => "Intruder removal system initiated.",
        1_000_003 => "Removing intruders.",
        1_000_004 => "A fatal error has occurred.",
        1_000_005 => "System is being shut down...",
        1_000_288 => "$s1! How dare you interrupt our fight! Hey guys, help!",
        1_000_294 => "Come out, you children of darkness!",
        1_000_308 => "Adena",
        1_000_388 => "$s1! Hey! We're having a duel here!",
        1_000_389 => "The duel is over! Attack!",
        1_000_390 => "Foul! Kill the coward!",
        1_000_391 => "How dare you interrupt a sacred duel! You must be taught a lesson!",
        1_000_392 => "Die, you coward!",
        1_000_394 => "Kill the coward!",
        1_000_403 => "Show yourselves!",
        1_000_404 => "Forces of darkness! Follow me!",
        1_000_405 => "Destroy the enemy, my brothers!",
        1_000_406 => "Now the fun starts!",
        1_000_407 => "Enough fooling around. Get ready to die!",
        1_000_408 => "You idiot! I've just been toying with you!",
        1_000_409 => "Witness my true power!",
        1_000_410 => "Now the battle begins!",
        1_000_411 => "I must admit, no one makes my blood boil quite like you do!",
        1_000_412 => "It's stronger than expected!",
        1_000_413 => "I'll double my strength!",
        1_000_414 => "Prepare to die!",
        1_000_443 => "The defenders of $s1 castle will be teleported to the inner castle.",
        1_000_502 => "The monsters have spawned!",
        1_010_479 => "The poison device has now been destroyed.",
        1_010_480 => "The P. Atk. reduction device has now been destroyed.",
        1_800_832 => "Wait... Wait! Stop! Save me, and I'll give you 10,000,000 Adena!!",
        1_800_833 => "I... don't want to fight...",
        1_800_834 => "Is this really necessary...?",
        1_800_835 => "Th... Thanks... I could have become good friends with you...",
        1_800_836 => {
            "I'll give you 10,000,000 Adena, like I promised! I might be an orc who keeps my promises!"
        }
        1_800_837 => "Thanks, but that thing about 10,000,000 Adena was a lie! See ya!!",
        1_800_838 => "You're pretty dumb to believe me!",
        1_800_839 => "A curse upon you!",
        1_800_840 => "I really... didn't want... to fight...",
        1_800_871 => "Sorry but this is all I have.. Give me a break!",
        _ => return None,
    })
}
