/*
 * Copyright (c) 2013 L2jMobius
 * 
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 * 
 * The above copyright notice and this permission notice shall be
 * included in all copies or substantial portions of the Software.
 * 
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
 * WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
 * IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
 */
package ai.others.NpcBuffers;

import org.l2jmobius.commons.threads.ThreadPool;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.instance.TamedBeast;
import org.l2jmobius.gameserver.entity.zone.ZoneId;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.LocationUtil;

/**
 * This class handles the artificial intelligence for NPCs that provide buffs to other entities.<br>
 * It manages the logic for casting {@code Skill} effects and maintaining active {@code BuffInfo} states.
 * @author UnAfraid, Mobius
 */
public class NpcBufferAI implements Runnable
{
	private final Npc _npc;
	private static final int SPECIAL_CHRISTMAS_TREE = 13007;
	
	private final NpcBufferSkillData _skillData;
	
	/**
	 * Initializes a new instance of the {@code NpcBufferAI} class.<br>
	 * This constructor sets up the required NPC and skill data for the AI task.
	 * @param npc The {@code Npc} entity that will perform the buffering action.
	 * @param skill The {@code NpcBufferSkillData} containing the specific skill details.
	 */
	protected NpcBufferAI(Npc npc, NpcBufferSkillData skill)
	{
		_npc = npc;
		_skillData = skill;
	}
	
	@Override
	public void run()
	{
		if ((_npc == null) || !_npc.isSpawned() || _npc.isDecayed() || _npc.isDead() || (_skillData == null) || (_skillData.getSkill() == null))
		{
			return;
		}
		
		if ((_npc.getSummoner() == null) || !_npc.getSummoner().isPlayer())
		{
			return;
		}
		
		// The Special Christmas Tree has no effect in peace zones.
		if ((_npc.getId() == SPECIAL_CHRISTMAS_TREE) && _npc.isInsideZone(ZoneId.PEACE))
		{
			ThreadPool.schedule(this, _skillData.getDelay());
			return;
		}
		
		final Skill skill = _skillData.getSkill();
		final Player player = _npc.getSummoner().asPlayer();
		
		switch (_skillData.getAffectScope())
		{
			case PARTY:
			{
				if (player.isInParty())
				{
					for (Player member : player.getParty().getMembers())
					{
						if (LocationUtil.checkIfInRange(skill.getAffectRange(), _npc, member, true) && !member.isDead())
						{
							skill.applyEffects(player, member);
						}
					}
				}
				else
				{
					if (LocationUtil.checkIfInRange(skill.getAffectRange(), _npc, player, true) && !player.isDead())
					{
						skill.applyEffects(player, player);
					}
				}
				break;
			}
			case RANGE:
			{
				World.forEachVisibleObjectInRange(_npc, Creature.class, skill.getAffectRange(), target ->
				{
					switch (_skillData.getAffectObject())
					{
						case FRIEND:
						{
							if (isFriendly(player, target) && !target.isDead())
							{
								skill.applyEffects(target, target);
							}
							break;
						}
						case NOT_FRIEND:
						{
							if (isEnemy(player, target) && !target.isDead())
							{
								// Update PvP status
								if (target.isPlayable())
								{
									player.updatePvPStatus(target);
								}
								
								skill.applyEffects(target, target);
							}
							break;
						}
					}
				});
				break;
			}
		}
		
		ThreadPool.schedule(this, _skillData.getDelay());
	}
	
	/**
	 * Checks if a {@code Player} is friendly toward a specific {@code Creature}.<br>
	 * This method returns {@code true} if the targets are the same person.<br>
	 * It also checks for shared party, channel, clan, ally, or siege status.<br>
	 * If none of these conditions are met, it returns {@code false}.
	 * @param player The {@code Player} to check.
	 * @param target The {@code Creature} being checked against the player.
	 * @return {@code true} if the entities are friendly, otherwise {@code false}.
	 */
	private boolean isFriendly(Player player, Creature target)
	{
		if (target.isPlayable())
		{
			final Player targetPlayer = target.asPlayer();
			if (player == targetPlayer)
			{
				return true;
			}
			
			if (player.isInPartyWith(targetPlayer))
			{
				return true;
			}
			
			if (player.isInCommandChannelWith(targetPlayer))
			{
				return true;
			}
			
			if (player.isInClanWith(targetPlayer))
			{
				return true;
			}
			
			if (player.isInAllyWith(targetPlayer))
			{
				return true;
			}
			
			if (player.isOnSameSiegeSideWith(targetPlayer))
			{
				return true;
			}
		}
		
		return false;
	}
	
	/**
	 * Checks if a specific {@code Creature} is considered an enemy of a {@code Player}.<br>
	 * This method evaluates friendship, tamed beast ownership, and monster status.<br>
	 * It also checks for PvP flags, karma, war status, and zone restrictions.
	 * @param player The {@code Player} performing the check.
	 * @param target The {@code Creature} being checked as a potential enemy.
	 * @return {@code true} if the target is an enemy, {@code false} otherwise.
	 */
	private boolean isEnemy(Player player, Creature target)
	{
		if (isFriendly(player, target))
		{
			return false;
		}
		
		if (target instanceof TamedBeast)
		{
			return isEnemy(player, ((TamedBeast) target).getOwner());
		}
		
		if (target.isMonster())
		{
			return true;
		}
		
		if (target.isPlayable())
		{
			final Player targetPlayer = target.asPlayer();
			if (!isFriendly(player, targetPlayer))
			{
				if (targetPlayer.getPvpFlag() != 0)
				{
					return true;
				}
				
				if (targetPlayer.getKarma() != 0)
				{
					return true;
				}
				
				if (player.isAtWarWith(targetPlayer))
				{
					return true;
				}
				
				if (targetPlayer.isInsideZone(ZoneId.PVP))
				{
					return true;
				}
			}
		}
		
		return false;
	}
}
