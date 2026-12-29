//! CT_0 party / clan selection helpers (`Quest.getRandomPartyMember*`,
//! `executeForEachPlayer`, `getClanLeaderQuestState`).
//!
//! Java returns a `Player` or a `QuestState` and the script then calls
//! `giveItems(member, …)` / `st.setCond(…)` on it. The port's ctx is bound to
//! one player, so these helpers return the chosen player's object id and the
//! script switches the ctx onto it with [`QuestCtx::retarget`]; every later
//! `give_items`/`set_cond`/`play_sound` then lands on that member, exactly as
//! the Java calls on the returned object do.

use super::QuestCtx;
use crate::game_loop::helpers;
use crate::model::components::social::Quests;
use crate::model::quest::QuestState;
use crate::world::World;

impl<'w> QuestCtx<'w> {
    /// Point the ctx at another player (Java: using the `Player` /
    /// `QuestState` a selection helper returned). Returns the previous player
    /// so a script can switch back. `ctx.npc` is unchanged.
    pub fn retarget(&mut self, player: i32) -> i32 {
        let prev = self.player;
        self.player = player;
        self.client_id = helpers::client_for_player(self.world, player).unwrap_or(0);
        prev
    }

    fn qs_of(&self, player: i32) -> Option<&QuestState> {
        self.world
            .objects
            .get_component::<Quests>(&player)?
            .0
            .get(self.script.name())
    }

    /// `player.getParty().getMembers()`: `None` when the player is solo.
    pub fn party_members_of(&self, player: i32) -> Option<Vec<i32>> {
        self.party_of(player)
    }

    /// The party (or `None` when solo / the party is empty).
    fn party_of(&self, player: i32) -> Option<Vec<i32>> {
        crate::game_loop::party::party_members(self.world, player).filter(|m| !m.is_empty())
    }

    /// Java `checkDistanceToTarget(player, npc)`: `npc == null` passes,
    /// otherwise `LocationUtil.checkIfInRange(ALT_PARTY_RANGE, player, npc,
    /// true)` (3D, collision radii added, same instance).
    fn near_npc(&self, player: i32) -> bool {
        if self.npc == 0 {
            return true;
        }
        let world: &World = self.world;
        helpers::instance_of(world, player) == helpers::instance_of(world, self.npc)
            && crate::geo::distance::within_3d_collision(
                world,
                player,
                self.npc,
                f64::from(world.cfg.character.alt_party_range),
            )
    }

    /// The anchor of Java's `player.getTarget()`-or-self range checks.
    fn target_or_self(&self, player: i32) -> i32 {
        self.world
            .objects
            .get_component::<crate::model::components::combat::TargetRef>(&player)
            .and_then(|t| t.0)
            .unwrap_or(player)
    }

    /// CT_0 `getRandomPartyMemberState(player, condition, playerChance, npc)`
    /// with `npc = ctx.npc`: candidates are the party members whose state is
    /// STARTED (`condition == -1`) or exactly on `condition`, the acting
    /// player counted `player_chance` times; the pick must stand within
    /// `AltPartyRange` of the NPC. Solo: the player or nothing. Returns the
    /// chosen player's oid — `ctx.retarget(oid)` it before rewarding.
    pub fn random_party_member_state(&self, condition: i32, player_chance: i32) -> Option<i32> {
        if player_chance < 1 {
            return None;
        }
        let ok = |oid: i32| {
            self.qs_of(oid).is_some_and(|qs| {
                if condition == -1 {
                    qs.is_started()
                } else {
                    qs.is_cond(condition)
                }
            })
        };
        let me = self.player;
        let Some(members) = self.party_of(me) else {
            return (ok(me) && self.near_npc(me)).then_some(me);
        };
        let mut candidates = Vec::new();
        if ok(me) {
            candidates.extend(std::iter::repeat_n(me, player_chance as usize));
        }
        candidates.extend(members.into_iter().filter(|&m| m != me && ok(m)));
        if candidates.is_empty() {
            return None;
        }
        let pick = candidates[self.roll(candidates.len() as i32) as usize];
        self.near_npc(pick).then_some(pick)
    }

    /// C4 party pick of the noblesse quests: a random party member (or the solo
    /// player) who is at `cond` and playing a subclass. Nobody gets the drop
    /// when the picked member is too far from the NPC.
    pub fn random_party_member_on_subclass(&self, cond: i32) -> Option<i32> {
        let me = self.player;
        let candidates: Vec<i32> = self
            .party_of(me)
            .unwrap_or_else(|| vec![me])
            .into_iter()
            .filter(|&member| self.has_active_subclass(member))
            .filter(|&member| self.qs_of(member).is_some_and(|qs| qs.is_cond(cond)))
            .collect();
        let picked = self.pick_one(&candidates)?;
        self.near_npc(picked).then_some(picked)
    }

    /// One of them, each with the same chance; no roll without a choice.
    fn pick_one(&self, candidates: &[i32]) -> Option<i32> {
        match candidates {
            [] => None,
            [only] => Some(*only),
            several => Some(several[self.roll(several.len() as i32) as usize]),
        }
    }

    /// The party members (or the solo player) in party range of the NPC who pass
    /// `test`, which sees the ctx pointed at each of them in turn.
    pub fn party_near_npc_where(&mut self, test: impl Fn(&Self) -> bool) -> Vec<i32> {
        let killer = self.player;
        let mut members = self.party_of(killer).unwrap_or_else(|| vec![killer]);
        members.retain(|&member| {
            self.retarget(member);
            test(self) && self.near_npc(member)
        });
        self.retarget(killer);
        members
    }

    /// aCis `getRandomPartyMember`: one of [`Self::party_near_npc_where`], the killer
    /// having no better chance than the others.
    pub fn random_party_member_where(&mut self, test: impl Fn(&Self) -> bool) -> Option<i32> {
        let candidates = self.party_near_npc_where(test);
        self.pick_one(&candidates)
    }

    /// Q336's own `getRandomPlayerFromParty(Coin)`: the killer counts twice
    /// when started on `memo_state`, with no range check; then every party
    /// member (the killer again among them) on `memo_state` within
    /// `AltPartyRange` of the NPC counts once. `without_item` drops anyone
    /// holding that item. One `getRandom(size)` picks among them.
    pub fn random_party_member_memo_weighted(&self, memo_state: i32, without_item: Option<i32>) -> Option<i32> {
        let ok = |oid: i32| {
            let on_memo = self.qs_of(oid).is_some_and(|qs| {
                qs.is_started()
                    && qs.vars.get("memoState").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0) == memo_state
            });
            let holds = without_item.is_some_and(|item| {
                self.world
                    .objects
                    .get_component::<crate::model::inventory::Inventory>(&oid)
                    .is_some_and(|inv| inv.count_of(item) > 0)
            });
            on_memo && !holds
        };
        self.killer_weighted_pick(ok)
    }

    /// Q384's and Q386's own `getRandomPlayerFromParty`: as
    /// [`Self::random_party_member_memo_weighted`], on any started quest.
    pub fn random_party_member_started_weighted(&self) -> Option<i32> {
        self.killer_weighted_pick(|oid| self.qs_of(oid).is_some_and(|qs| qs.is_started()))
    }

    /// The killer twice if `ok`, then every `ok` party member (the killer
    /// again among them) near the NPC once; one `getRandom(size)` picks.
    fn killer_weighted_pick(&self, ok: impl Fn(i32) -> bool) -> Option<i32> {
        let me = self.player;
        let mut candidates = Vec::new();
        if ok(me) {
            candidates.extend([me, me]);
        }
        if let Some(members) = self.party_of(me) {
            candidates.extend(members.into_iter().filter(|&m| ok(m) && self.near_npc(m)));
        }
        if candidates.is_empty() {
            return None;
        }
        Some(candidates[self.roll(candidates.len() as i32) as usize])
    }

    /// Q348's own party pick (`getRandomFabricHolder`): every party member
    /// (or the player alone) whose quest is started on one of `memo_states`,
    /// who holds `item` and stands within `range` (3D, no collision radii)
    /// of the NPC; one roll picks among them.
    pub fn random_party_member_memo_holding(&self, memo_states: &[i32], item: i32, range: f64) -> Option<i32> {
        let ok = |oid: i32| {
            let on_memo = self.qs_of(oid).is_some_and(|qs| {
                qs.is_started()
                    && memo_states
                        .contains(&qs.vars.get("memoState").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0))
            });
            let holds = self
                .world
                .objects
                .get_component::<crate::model::inventory::Inventory>(&oid)
                .is_some_and(|inv| inv.count_of(item) > 0);
            on_memo && holds && crate::geo::distance::within_3d(self.world, oid, self.npc, range)
        };
        let me = self.player;
        let candidates: Vec<i32> = self.party_of(me).unwrap_or_else(|| vec![me]).into_iter().filter(|&m| ok(m)).collect();
        if candidates.is_empty() {
            return None;
        }
        Some(candidates[self.roll(candidates.len() as i32) as usize])
    }

    /// CT_0 `getRandomPartyMember(player, var, value)`: solo — the player if
    /// their var equals `value` (case-insensitive); in a party — a random
    /// member whose var matches, standing within `AltPartyRange` (3D) of the
    /// player's target (or the player) in the same instance.
    pub fn random_party_member_var(&self, var: &str, value: &str) -> Option<i32> {
        let matches = |oid: i32| {
            self.qs_of(oid)
                .and_then(|qs| qs.vars.get(var))
                .is_some_and(|v| v.eq_ignore_ascii_case(value))
        };
        let me = self.player;
        let Some(members) = self.party_of(me) else {
            return matches(me).then_some(me);
        };
        let anchor = self.target_or_self(me);
        let range = f64::from(self.world.cfg.character.alt_party_range);
        let instance = helpers::instance_of(self.world, me);
        let candidates: Vec<i32> = members
            .into_iter()
            .filter(|&m| {
                matches(m)
                    && crate::geo::distance::within_3d(self.world, m, anchor, range)
                    && helpers::instance_of(self.world, m) == instance
            })
            .collect();
        if candidates.is_empty() {
            return None;
        }
        Some(candidates[self.roll(candidates.len() as i32) as usize])
    }

    /// CT_0 `getRandomPartyMember(player, cond)` — the `"cond"` var form.
    pub fn random_party_member_cond(&self, cond: i32) -> Option<i32> {
        self.random_party_member_var(crate::model::quest::COND_VAR, &cond.to_string())
    }

    /// CT_0 `getRandomPartyMemberState(player, byte state)` — same shape as
    /// [`random_party_member_var`](Self::random_party_member_var) on the
    /// quest state.
    pub fn random_party_member_with_state(&self, state: u8) -> Option<i32> {
        let matches = |oid: i32| self.qs_of(oid).is_some_and(|qs| qs.state == state);
        let me = self.player;
        let Some(members) = self.party_of(me) else {
            return matches(me).then_some(me);
        };
        let anchor = self.target_or_self(me);
        let range = f64::from(self.world.cfg.character.alt_party_range);
        let instance = helpers::instance_of(self.world, me);
        let candidates: Vec<i32> = members
            .into_iter()
            .filter(|&m| {
                matches(m)
                    && crate::geo::distance::within_3d(self.world, m, anchor, range)
                    && helpers::instance_of(self.world, m) == instance
            })
            .collect();
        if candidates.is_empty() {
            return None;
        }
        Some(candidates[self.roll(candidates.len() as i32) as usize])
    }

    /// CT_0 `getRandomPartyMember(player)` — any member of the player's party
    /// in the player's instance (the player when solo). No quest check.
    pub fn random_party_member_any(&self) -> i32 {
        let me = self.player;
        let Some(members) = self.party_of(me) else {
            return me;
        };
        let instance = helpers::instance_of(self.world, me);
        let same: Vec<i32> = members
            .into_iter()
            .filter(|&m| helpers::instance_of(self.world, m) == instance)
            .collect();
        if same.is_empty() {
            return me;
        }
        same[self.roll(same.len() as i32) as usize]
    }

    /// CT_0 `getRandomPartyMember(player, npc)` with the default
    /// `checkPartyMember = true` (no CT_0 quest overrides it): the player must
    /// be near `ctx.npc`; in a party, each member rolls `getRandom(1000)` and
    /// the highest roll wins (a roll of 0 never wins); the winner must also be
    /// near the NPC.
    pub fn random_party_member_near_npc(&self) -> Option<i32> {
        let me = self.player;
        if !self.near_npc(me) {
            return None;
        }
        let lucky = match self.party_of(me) {
            None => Some(me),
            Some(members) => {
                let mut best = 0;
                let mut lucky = None;
                for m in members {
                    let rnd = self.roll(1000);
                    if rnd > best {
                        best = rnd;
                        lucky = Some(m);
                    }
                }
                lucky
            }
        };
        lucky.filter(|&p| self.near_npc(p))
    }

    /// The players CT_0 `executeForEachPlayer(player, npc, isSummon,
    /// includeParty, includeCommandChannel)` hands to `actionForEachPlayer`:
    /// the command channel's members, else the party's, else the player.
    /// Loop over them with [`retarget`](Self::retarget).
    pub fn for_each_player_targets(&self, include_party: bool, include_cc: bool) -> Vec<i32> {
        use crate::game_loop::party::command_channel as cc;
        let me = self.player;
        if (include_party || include_cc)
            && let Some(party_id) = cc::party_id_of(self.world, me)
        {
            if include_cc && let Some(cc_id) = cc::cc_id_of_party(self.world, party_id) {
                return cc::cc_members(self.world, cc_id);
            }
            if include_party && let Some(members) = self.party_of(me) {
                return members;
            }
        }
        vec![me]
    }

    /// The parties of the command channel `player` leads, each as its
    /// members. `None` unless `player` leads both a party and its command
    /// channel.
    pub fn led_command_channel(&self, player: i32) -> Option<Vec<Vec<i32>>> {
        use crate::game_loop::party::command_channel as cc;
        let party = cc::party_id_of(self.world, player)?;
        let leads_party = self.world.parties.get(&party).is_some_and(|p| p.leader() == player);
        let channel = cc::cc_id_of_party(self.world, party)?;
        let channel = self.world.command_channels.get(&channel)?;
        if !leads_party || channel.leader != player {
            return None;
        }
        let members = |party: &u32| self.world.parties.get(party).map(|p| p.members.clone());
        Some(channel.parties.iter().filter_map(members).collect())
    }

    /// CT_0 `getClanLeaderQuestState(player, npc)` as the oid whose state to
    /// use: the player when they lead their clan and stand within
    /// `AltPartyRange` of `ctx.npc`; otherwise their clan leader, if online,
    /// alive and within that range of the NPC. `None` otherwise (Java's null).
    pub fn clan_leader_quest_holder(&self) -> Option<i32> {
        let range = f64::from(self.world.cfg.character.alt_party_range);
        let me = self.player;
        let near = |oid: i32| crate::geo::distance::within_3d(self.world, oid, self.npc, range);
        if self.is_clan_leader() && near(me) {
            return Some(me);
        }
        let clan_id = self
            .world
            .objects
            .get_component::<crate::model::Player>(&me)
            .map(|p| p.clan_id)
            .filter(|&c| c != 0)?;
        let leader = self.world.clans.get(&clan_id)?.leader_id;
        helpers::client_for_player(self.world, leader)?;
        (!helpers::is_dead(self.world, leader) && near(leader)).then_some(leader)
    }
}
