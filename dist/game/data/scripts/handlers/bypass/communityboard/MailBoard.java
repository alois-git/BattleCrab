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
package handlers.bypass.communityboard;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.Timestamp;
import java.time.format.DateTimeFormatter;
import java.util.ArrayList;
import java.util.Calendar;
import java.util.Comparator;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.StringTokenizer;
import java.util.TreeSet;
import java.util.concurrent.ConcurrentHashMap;
import java.util.logging.Logger;

import org.l2jmobius.commons.database.DatabaseFactory;
import org.l2jmobius.commons.util.StringUtil;
import org.l2jmobius.gameserver.cache.HtmCache;
import org.l2jmobius.gameserver.communitybbs.BB.Mail;
import org.l2jmobius.gameserver.config.GeneralConfig;
import org.l2jmobius.gameserver.data.sql.PlayerInfoTable;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.holders.player.BlockList;
import org.l2jmobius.gameserver.handler.CommunityBoardHandler;
import org.l2jmobius.gameserver.handler.IWriteBoardHandler;
import org.l2jmobius.gameserver.mechanics.events.Containers;
import org.l2jmobius.gameserver.mechanics.events.EventType;
import org.l2jmobius.gameserver.mechanics.events.holders.actor.player.OnPlayerLogin;
import org.l2jmobius.gameserver.mechanics.events.listeners.ConsumerEventListener;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.enums.MailType;
import org.l2jmobius.gameserver.network.serverpackets.ExMailArrived;
import org.l2jmobius.gameserver.network.serverpackets.SystemMessage;
import org.l2jmobius.gameserver.util.HtmlUtil;

/**
 * Handles the logic for the mail board system.<br>
 * This class manages how players interact with and write to the community mail board.
 * @author Skache
 */
public class MailBoard implements IWriteBoardHandler
{
	private static final Logger LOGGER = Logger.getLogger(MailBoard.class.getName());
	private static final DateTimeFormatter DATE_FORMATTER = DateTimeFormatter.ofPattern("yyyy-MM-dd HH:mm");
	
	private static final String SELECT_MAILS = "SELECT * FROM bbs_mail ORDER BY id ASC";
	private static final String INSERT_MAIL = "INSERT INTO bbs_mail (id,receiver_id,sender_id,location,recipients,subject,message,sent_date,is_unread) VALUES (?,?,?,?,?,?,?,?,?)";
	private static final String DELETE_MAIL = "DELETE FROM bbs_mail WHERE id=?";
	private static final long MAIL_EXPIRE_TIME = 90L * 24 * 60 * 60 * 1000;
	private static final String UPDATE_MAIL_AS_READ = "UPDATE bbs_mail SET is_unread=0 WHERE id=?";
	private static final String UPDATE_MAIL_LOCATION = "UPDATE bbs_mail SET location=? WHERE id=?";
	
	private final Map<Integer, Set<Mail>> _mails = new ConcurrentHashMap<>();
	private int _lastMailId = 0;
	
	/**
	 * Initializes the {@code MailBoard} instance.<br>
	 * Registers a login listener for players.<br>
	 * Loads all mail data from the database into memory.<br>
	 * Updates the internal cache of mails and the last known mail ID.
	 */
	public MailBoard()
	{
		Containers.Global().addListener(new ConsumerEventListener(Containers.Global(), EventType.ON_PLAYER_LOGIN, (OnPlayerLogin event) -> onPlayerLogin(event), this));
		try (Connection con = DatabaseFactory.getConnection();
			PreparedStatement ps = con.prepareStatement(SELECT_MAILS);
			ResultSet rs = ps.executeQuery())
		{
			// Mail is deleted automatically after 90 days.
			final List<Integer> expired = new ArrayList<>();
			final long expireBefore = System.currentTimeMillis() - MAIL_EXPIRE_TIME;
			while (rs.next())
			{
				int receiverId = rs.getInt("receiver_id");
				Mail mail = new Mail(rs);
				if (mail.getSentDate().getTime() < expireBefore)
				{
					expired.add(mail.getId());
					continue;
				}
				
				Set<Mail> mails = _mails.computeIfAbsent(receiverId, k -> new TreeSet<>(Comparator.comparing(Mail::getSentDate).reversed()));
				mails.add(mail);
				
				// Calculate last used mail ID
				int mailId = rs.getInt("id");
				if (mailId > _lastMailId)
				{
					_lastMailId = mailId;
				}
			}
			
			try (PreparedStatement delete = con.prepareStatement(DELETE_MAIL))
			{
				for (int mailId : expired)
				{
					delete.setInt(1, mailId);
					delete.addBatch();
				}
				
				delete.executeBatch();
			}
		}
		catch (Exception e)
		{
			LOGGER.warning("Couldn't load mails.");
		}
	}
	
	private static final String[] COMMANDS =
	{
		"_bbsmail",
		"_maillist_0_1_0_",
	};
	
	/**
	 * Retrieves the list of valid commands for this board.<br>
	 * This method returns all available command strings.
	 * @return An array of {@code String} containing the allowed commands.
	 */
	@Override
	public String[] getCommandList()
	{
		return COMMANDS;
	}
	
	/**
	 * Handles the execution of a specific command.<br>
	 * This method processes the input from a {@code Player}.<br>
	 * It sends an HTML message to the user.
	 * @param command The string representing the command entered by the player.
	 * @param player The {@code Player} object who executed the command.
	 * @return {@code false} as this method handles bypass commands and does not consume them.
	 */
	@Override
	public boolean onCommand(String command, Player player)
	{
		CommunityBoardHandler.getInstance().addBypass(player, "Mail Command", command);
		
		if (command.equals("_bbsmail") || command.equals("_maillist_0_1_0_"))
		{
			showMailList(player, 1, MailType.INBOX);
		}
		else if (command.startsWith("_bbsmail"))
		{
			final StringTokenizer st = new StringTokenizer(command, ";");
			st.nextToken();
			final String action = st.nextToken().toLowerCase();
			
			try
			{
				switch (action)
				{
					case "inbox":
					case "sentbox":
					case "archive":
					case "temparchive":
					{
						final int page = st.hasMoreTokens() ? Integer.parseInt(st.nextToken()) : 1;
						final String sType = st.hasMoreTokens() ? st.nextToken() : "";
						final String search = st.hasMoreTokens() ? st.nextToken() : "";
						showMailList(player, page, MailType.valueOf(action.toUpperCase()), sType, search);
						break;
					}
					case "write":
					{
						showWriteView(player);
						break;
					}
					case "view":
					{
						final int viewLetterId = st.hasMoreTokens() ? Integer.parseInt(st.nextToken()) : -1;
						final Mail viewMail = getMail(player, viewLetterId);
						if (viewMail != null)
						{
							showMailView(player, viewMail);
							if (viewMail.isUnread())
							{
								setMailAsRead(player, viewMail.getId());
							}
						}
						else
						{
							showLastForum(player);
						}
						break;
					}
					case "reply":
					{
						final int replyLetterId = st.hasMoreTokens() ? Integer.parseInt(st.nextToken()) : -1;
						final Mail replyMail = getMail(player, replyLetterId);
						if (replyMail != null)
						{
							showWriteView(player, replyMail);
						}
						else
						{
							showLastForum(player);
						}
						break;
					}
					case "del":
					{
						final int delLetterId = st.hasMoreTokens() ? Integer.parseInt(st.nextToken()) : -1;
						final Mail delMail = getMail(player, delLetterId);
						if (delMail != null)
						{
							deleteMail(player, delMail.getId());
						}
						
						showLastForum(player);
						break;
					}
					case "store":
					{
						final int storeLetterId = st.hasMoreTokens() ? Integer.parseInt(st.nextToken()) : -1;
						final Mail storeMail = getMail(player, storeLetterId);
						if (storeMail != null)
						{
							setMailLocation(player, storeMail.getId(), MailType.ARCHIVE);
						}
						
						showMailList(player, 1, MailType.ARCHIVE);
						break;
					}
					default:
					{
						LOGGER.warning("Unknown action: " + action);
						break;
					}
				}
			}
			catch (IllegalArgumentException e)
			{
				LOGGER.warning("Invalid MailType or command format: " + action);
			}
		}
		
		return false;
	}
	
	/**
	 * Processes a command to manage mail actions for the community board.<br>
	 * This method handles sending mail or searching through different mail types.<br>
	 * It returns {@code false} regardless of whether the action was performed.
	 * @param player The {@code Player} who sent the command.
	 * @param arg1 The first argument, used to identify the "Send" or "Search" action.
	 * @param arg2 The second argument of the command.
	 * @param arg3 The third argument of the command.
	 * @param arg4 The fourth argument of the command.
	 * @param arg5 The fifth argument of the command.
	 * @return {@code false} as this method does not return a success status.
	 */
	@Override
	public boolean writeCommunityBoardCommand(Player player, String arg1, String arg2, String arg3, String arg4, String arg5)
	{
		if (arg1.equals("Send"))
		{
			sendMail(arg3, arg4, arg5, player);
			showMailList(player, 1, MailType.SENTBOX);
		}
		else if (arg1.startsWith("Search"))
		{
			final StringTokenizer st = new StringTokenizer(arg1, ";");
			st.nextToken();
			
			showMailList(player, 1, Enum.valueOf(MailType.class, st.nextToken().toUpperCase()), arg4, arg5);
		}
		
		return false;
	}
	
	/**
	 * Generates a unique identifier for a new mail.<br>
	 * This method increments the internal counter and returns the next value.
	 * @return The newly generated {@code int} ID for the mail.
	 */
	private synchronized int getNewMailId()
	{
		return ++_lastMailId;
	}
	
	/**
	 * Retrieves the set of {@code Mail} objects for a specific object ID.<br>
	 * This method uses a cache to store and manage these mails.
	 * @param objectId The unique identifier for the object.
	 * @return A {@code Set} containing all {@code Mail} objects associated with the given {@code objectId}.
	 */
	private Set<Mail> getMails(int objectId)
	{
		return _mails.computeIfAbsent(objectId, m -> ConcurrentHashMap.newKeySet());
	}
	
	/**
	 * Retrieves a specific {@code Mail} object for a given player.<br>
	 * It searches through the player's mail list using the provided ID.
	 * @param player The {@code Player} who owns the mail.
	 * @param mailId The unique identifier of the mail to retrieve.
	 * @return The matching {@code Mail} object, or {@code null} if not found.
	 */
	private Mail getMail(Player player, int mailId)
	{
		return getMails(player.getObjectId()).stream().filter(l -> l.getId() == mailId).findFirst().orElse(null);
	}
	
	/**
	 * Checks if the specified player has any unread mail.<br>
	 * This method retrieves all mails for the {@code Player}.<br>
	 * It returns {@code true} if at least one mail is marked as unread.
	 * @param player The {@code Player} to check for unread mail.
	 * @return {@code true} if there is an unread mail, otherwise {@code false}.
	 */
	public boolean checkIfUnreadMail(Player player)
	{
		return getMails(player.getObjectId()).stream().anyMatch(Mail::isUnread);
	}
	
	/**
	 * Displays the list of mails to a specific player.<br>
	 * This method handles pagination and filters by mail type.
	 * @param player The {@code Player} who will view the mail list.
	 * @param page The page number to display.
	 * @param type The {@code MailType} used to filter the results.
	 */
	private void showMailList(Player player, int page, MailType type)
	{
		showMailList(player, page, type, "", "");
	}
	
	/**
	 * Displays the list of mails to a player based on specific filters.<br>
	 * It handles pagination and generates HTML content for the community board.<br>
	 * The method processes search queries for titles or sender names.
	 * @param player The {@code Player} who will view the mail list.
	 * @param pageValue The current page number to display.
	 * @param type The {@code MailType} category of mails to show.
	 * @param sType The search type such as "title" or empty.
	 * @param search The string used to filter the mail results.
	 */
	private void showMailList(Player player, int pageValue, MailType type, String sType, String search)
	{
		Set<Mail> mails;
		if (!sType.isEmpty() && !search.isEmpty())
		{
			mails = ConcurrentHashMap.newKeySet();
			
			final boolean byTitle = sType.equalsIgnoreCase("title");
			
			for (Mail mail : getMails(player.getObjectId()))
			{
				if (byTitle && mail._subject.toLowerCase().contains(search.toLowerCase()))
				{
					mails.add(mail);
				}
				else if (!byTitle)
				{
					final String writer = getPlayerName(mail.getSenderId());
					if (writer.toLowerCase().contains(search.toLowerCase()))
					{
						mails.add(mail);
					}
				}
			}
		}
		else
		{
			mails = getMails(player.getObjectId());
		}
		
		final int objectId = player.getObjectId();
		final int countMails = getMailCount(objectId, type, sType, search);
		final int maxpage = getPagesCount(countMails);
		int page = pageValue;
		if (page > maxpage)
		{
			page = maxpage;
		}
		
		if (page < 1)
		{
			page = 1;
		}
		
		player.setMailPosition(page);
		
		int index = 0;
		int minIndex = 0;
		int maxIndex = 0;
		maxIndex = (page == 1 ? page * 9 : (page * 10) - 1);
		minIndex = maxIndex - 9;
		
		String content = HtmCache.getInstance().getHtm(player, "data/html/CommunityBoard/mail/mail.html");
		
		int inboxCount = getMailCount(objectId, MailType.INBOX, "", "");
		int sentboxCount = getMailCount(objectId, MailType.SENTBOX, "", "");
		int archiveCount = getMailCount(objectId, MailType.ARCHIVE, "", "");
		int tempArchiveCount = getMailCount(objectId, MailType.TEMPARCHIVE, "", "");
		
		String inbox = (type == MailType.INBOX) ? MailType.INBOX.getDescription() + "&nbsp;(" + inboxCount + ")" : MailType.INBOX.getBypass() + "&nbsp;(" + inboxCount + ")";
		String sentbox = (type == MailType.SENTBOX) ? MailType.SENTBOX.getDescription() + "&nbsp;(" + sentboxCount + ")" : MailType.SENTBOX.getBypass() + "&nbsp;(" + sentboxCount + ")";
		String archive = (type == MailType.ARCHIVE) ? MailType.ARCHIVE.getDescription() + "&nbsp;(" + archiveCount + ")" : MailType.ARCHIVE.getBypass() + "&nbsp;(" + archiveCount + ")";
		
		content = content.replace("%inbox%", inbox);
		content = content.replace("%sentbox%", sentbox);
		content = content.replace("%archive%", archive);
		content = content.replace("%temparchive%", Integer.toString(tempArchiveCount));
		content = content.replace("%type%", type.getDescription());
		content = content.replace("%htype%", type.toString().toLowerCase());
		
		final StringBuilder sb = new StringBuilder();
		for (Mail mail : mails)
		{
			if (mail.getMailType().equals(type))
			{
				if (index < minIndex)
				{
					index++;
					continue;
				}
				
				if (index > maxIndex)
				{
					break;
				}
				
				sb.append("<table width=610><tr><td width=5></td><td width=150>");
				final String writer = getPlayerName(mail.getSenderId());
				sb.append(writer);
				sb.append("</td><td width=300><a action=\"bypass _bbsmail;view;");
				sb.append(mail.getId());
				sb.append("\">");
				
				if (mail.isUnread())
				{
					sb.append("<font color=\"LEVEL\">");
				}
				
				sb.append(abbreviate(mail.getSubject(), 30));
				if (mail.isUnread())
				{
					sb.append("</font>");
				}
				
				StringUtil.append(sb, "</a></td><td width=150>", mail.getFormattedSentDate(), "</td><td width=5></td></tr></table><img src=\"L2UI.Squaregray\" width=610 height=1>");
				index++;
			}
		}
		
		content = content.replace("%maillist%", sb.toString());
		
		// Cleanup sb..
		sb.setLength(0);
		
		final String fullSearch = (!sType.isEmpty() && !search.isEmpty()) ? ";" + sType + ";" + search : "";
		
		// Previous page button.
		sb.append("<td><table><tr><td></td></tr><tr><td><button action=\"bypass _bbsmail;");
		sb.append(type);
		sb.append(';');
		sb.append((page == 1 ? page : page - 1));
		sb.append(fullSearch);
		sb.append("\" back=\"l2ui_ch3.prev1_down\" fore=\"l2ui_ch3.prev1\" width=16 height=16></td></tr></table></td>");
		int i = 0;
		if (maxpage > 21)
		{
			if (page <= 11)
			{
				for (i = 1; i <= (10 + page); i++)
				{
					if (i == page)
					{
						sb.append("<td> ");
						sb.append(i);
						sb.append(" </td>");
					}
					else
					{
						sb.append("<td><a action=\"bypass _bbsmail;");
						sb.append(type);
						sb.append(';');
						sb.append(i);
						sb.append(fullSearch);
						sb.append("\"> ");
						sb.append(i);
						sb.append(" </a></td>");
					}
				}
			}
			else if ((page > 11) && ((maxpage - page) > 10))
			{
				for (i = (page - 10); i <= (page - 1); i++)
				{
					if (i == page)
					{
						continue;
					}
					
					sb.append("<td><a action=\"bypass _bbsmail;");
					sb.append(type);
					sb.append(';');
					sb.append(i);
					sb.append(fullSearch);
					sb.append("\"> ");
					sb.append(i);
					sb.append(" </a></td>");
				}
				
				for (i = page; i <= (page + 10); i++)
				{
					if (i == page)
					{
						sb.append("<td> ");
						sb.append(i);
						sb.append(" </td>");
					}
					else
					{
						sb.append("<td><a action=\"bypass _bbsmail;");
						sb.append(type);
						sb.append(';');
						sb.append(i);
						sb.append(fullSearch);
						sb.append("\"> ");
						sb.append(i);
						sb.append(" </a></td>");
					}
				}
			}
			else if ((maxpage - page) <= 10)
			{
				for (i = (page - 10); i <= maxpage; i++)
				{
					if (i == page)
					{
						sb.append("<td> ");
						sb.append(i);
						sb.append(" </td>");
					}
					else
					{
						sb.append("<td><a action=\"bypass _bbsmail;");
						sb.append(type);
						sb.append(';');
						sb.append(i);
						sb.append(fullSearch);
						sb.append("\"> ");
						sb.append(i);
						sb.append(" </a></td>");
					}
				}
			}
		}
		else
		{
			for (i = 1; i <= maxpage; i++)
			{
				if (i == page)
				{
					sb.append("<td> ");
					sb.append(i);
					sb.append(" </td>");
				}
				else
				{
					sb.append("<td><a action=\"bypass _bbsmail;");
					sb.append(type).append(';');
					sb.append(i);
					sb.append(fullSearch);
					sb.append("\"> ");
					sb.append(i);
					sb.append(" </a></td>");
				}
			}
		}
		
		// Next page button.
		sb.append("<td><table><tr><td></td></tr><tr><td><button action=\"bypass _bbsmail;");
		sb.append(type).append(';');
		sb.append((page == maxpage ? page : page + 1));
		sb.append(fullSearch);
		sb.append("\" back=\"l2ui_ch3.next1_down\" fore=\"l2ui_ch3.next1\" width=16 height=16></td></tr></table></td>");
		content = content.replace("%maillistlength%", sb.toString());
		HtmlUtil.sendCBHtml(player, content);
	}
	
	/**
	 * Shortens a string if it exceeds a specific length.<br>
	 * It returns the original string if it is already short enough.
	 * @param s The input {@code String} to be shortened.
	 * @param maxWidth The maximum allowed length for the result.
	 * @return A truncated or original {@code String}.
	 */
	private static String abbreviate(String s, int maxWidth)
	{
		return s.length() > maxWidth ? s.substring(0, maxWidth) : s;
	}
	
	/**
	 * Displays the content of a specific mail to the player.<br>
	 * If the provided {@code Mail} object is {@code null}, it shows the inbox list instead.<br>
	 * It replaces placeholders in an HTML template with actual mail data before sending it to the client.
	 * @param player The {@code Player} who will view the mail.
	 * @param mail The {@code Mail} object containing the content to display.
	 */
	private void showMailView(Player player, Mail mail)
	{
		if (mail == null)
		{
			showMailList(player, 1, MailType.INBOX);
			return;
		}
		
		String content = HtmCache.getInstance().getHtm(player, "data/html/CommunityBoard/mail/mail-show.html");
		
		final String subject = mail.getSubject();
		String link = mail.getMailType().getBypass() + "&nbsp;&gt;&nbsp;" + subject;
		content = content.replace("%maillink%", link);
		
		content = content.replace("%writer%", getPlayerName(mail.getSenderId()));
		content = content.replace("%sentDate%", mail.getFormattedSentDate() + " (" + Math.max(0, (mail.getSentDate().getTime() + MAIL_EXPIRE_TIME - System.currentTimeMillis()) / 86400000) + " days left)");
		content = content.replace("%receiver%", mail.getRecipients());
		content = content.replace("%delDate%", "Unknown");
		content = content.replace("%title%", subject.replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll("\"", "&quot;"));
		content = content.replace("%mes%", mail.getMessage().replaceAll("\r\n", "<br>").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll("\"", "&quot;"));
		content = content.replace("%mailId%", String.valueOf(mail.getId()));
		
		HtmlUtil.sendCBHtml(player, content);
	}
	
	/**
	 * Displays the mail writing interface to the player.<br>
	 * This method retrieves the required HTML from {@code HtmCache}.<br>
	 * It then sends the content to the {@code Player} using {@code HtmlUtil}.
	 * @param player The {@code Player} who will see the write view.
	 */
	private static void showWriteView(Player player)
	{
		String content = HtmCache.getInstance().getHtm(player, "data/html/CommunityBoard/mail/mail-write.html");
		HtmlUtil.sendCBHtml(player, content);
	}
	
	/**
	 * Displays the mail reply interface to a specific player.<br>
	 * This method generates an HTML view for replying to a message.<br>
	 * It replaces placeholders in the template with actual mail data.
	 * @param player The {@code Player} who will see the reply screen.
	 * @param mail The {@code Mail} object being replied to.
	 */
	private static void showWriteView(Player player, Mail mail)
	{
		String content = HtmCache.getInstance().getHtm(player, "data/html/CommunityBoard/mail/mail-reply.html");
		
		final int mailId = mail.getId();
		String link = mail.getMailType().getBypass() + "&nbsp;&gt;&nbsp;<a action=\"bypass _bbsmail;view;" + mailId + "\">" + mail.getSubject() + "</a>&nbsp;&gt;&nbsp;";
		content = content.replace("%maillink%", link);
		
		content = content.replace("%recipients%", mail.getSenderId() == player.getObjectId() ? mail.getRecipients() : getPlayerName(mail.getSenderId()));
		content = content.replace("%mailId%", String.valueOf(mailId));
		HtmlUtil.sendCBHtml(player, content);
	}
	
	/**
	 * Sends a new mail message to multiple recipients.<br>
	 * This method validates the sender's daily limit and recipient count.<br>
	 * It also checks for blocked players and full mailboxes before delivery.
	 * @param recipients The semicolon-separated list of player names to receive the mail.
	 * @param subject The title of the mail message.
	 * @param message The content of the mail body.
	 * @param player The {@code Player} object who is sending the mail.
	 */
	public void sendMail(String recipients, String subject, String message, Player player)
	{
		// Current time.
		final long currentDate = Calendar.getInstance().getTimeInMillis();
		
		// Get the current time - 1 day under timestamp format.
		final Timestamp ts = new Timestamp(currentDate - 86400000L);
		
		// Check sender mails based on previous timestamp. If more than 10 mails have been found for today, then cancel the use.
		final int objectId = player.getObjectId();
		if (getMails(objectId).stream().filter(l -> l.getSentDate().after(ts) && (l.getMailType() == MailType.SENTBOX)).count() >= 10)
		{
			player.sendPacket(SystemMessageId.NO_MORE_MESSAGES_MAY_BE_SENT_AT_THIS_TIME_EACH_ACCOUNT_IS_ALLOWED_10_MESSAGES_PER_DAY);
			return;
		}
		
		// Format recipient names. If more than 5 are found, cancel the mail.
		final String[] recipientNames = recipients.trim().split(";");
		if ((recipientNames.length > 5) && !player.isGM())
		{
			player.sendPacket(SystemMessageId.YOU_ARE_LIMITED_TO_FIVE_RECIPIENTS_AT_A_TIME);
			return;
		}
		
		// Edit subject.
		if ((subject == null) || subject.isEmpty())
		{
			subject = "(no subject)";
		}
		
		// Edit message.
		message = message.replaceAll("\n", "<br1>");
		
		// Get the current time under timestamp format.
		final Timestamp time = new Timestamp(currentDate);
		final String formattedTime = time.toLocalDateTime().format(DATE_FORMATTER);
		
		try (Connection con = DatabaseFactory.getConnection();
			PreparedStatement ps = con.prepareStatement(INSERT_MAIL))
		{
			ps.setInt(3, objectId);
			ps.setString(4, "inbox");
			ps.setString(5, recipients);
			ps.setString(6, subject);
			ps.setString(7, message);
			ps.setTimestamp(8, time);
			ps.setInt(9, 1);
			
			for (String recipientName : recipientNames)
			{
				// Recipient is an invalid player, or is the sender.
				final int recipientId = PlayerInfoTable.getInstance().getIdByName(recipientName);
				if ((recipientId <= 0) || (recipientId == objectId))
				{
					player.sendPacket(SystemMessageId.INVALID_TARGET);
					continue;
				}
				
				final Player recipientPlayer = World.getPlayer(recipientId);
				
				if (!player.isGM())
				{
					// Sender is a regular player, while recipient is a GM.
					if (PlayerInfoTable.getInstance().getAccessLevelById(recipientId) > 0)
					{
						final SystemMessage sm = new SystemMessage(SystemMessageId.YOUR_MESSAGE_TO_S1_DID_NOT_REACH_IT_S_RECIPIENT_YOU_CANNOT_SEND_MAIL_TO_THE_GM_STAFF);
						sm.addString(recipientName);
						player.sendPacket(sm);
						continue;
					}
					
					// Check if the recipient is in block mode or has blocked the sender.
					if (recipientPlayer != null)
					{
						// Check if the recipient is blocking all messages.
						if (recipientPlayer.getMessageRefusal())
						{
							final SystemMessage sm = new SystemMessage(SystemMessageId.S1_IS_BLOCKING_EVERYTHING);
							sm.addString(recipientName);
							player.sendPacket(sm);
							continue;
						}
						
						// Check if the recipient has blocked the sender.
						if (BlockList.isInBlockList(recipientPlayer, player))
						{
							final SystemMessage sm = new SystemMessage(SystemMessageId.S1_HAS_BLOCKED_YOU_YOU_CANNOT_SEND_MAIL_TO_S1);
							sm.addString(recipientName);
							player.sendPacket(sm);
							continue;
						}
					}
					
					// The recipient box is already full.
					if (isInboxFull(recipientId))
					{
						player.sendPacket(SystemMessageId.THE_MESSAGE_WAS_NOT_SENT);
						if (recipientPlayer != null)
						{
							recipientPlayer.sendPacket(SystemMessageId.YOUR_MAILBOX_IS_FULL_THERE_IS_A_100_MESSAGE_LIMIT);
						}
						
						continue;
					}
				}
				
				final int id = getNewMailId();
				
				ps.setInt(1, id);
				ps.setInt(2, recipientId);
				ps.addBatch();
				
				getMails(recipientId).add(new Mail(id, recipientId, objectId, MailType.INBOX, recipients, subject, message, time, formattedTime, true));
				
				if (recipientPlayer != null)
				{
					recipientPlayer.sendPacket(SystemMessageId.YOU_VE_GOT_MAIL);
					recipientPlayer.sendPacket(ExMailArrived.STATIC_PACKET);
				}
			}
			
			// Create a copy into player's sent box, if at least one recipient has been reached.
			final int[] result = ps.executeBatch();
			if (result.length > 0)
			{
				final int id = getNewMailId();
				
				ps.setInt(1, id);
				ps.setInt(2, objectId);
				ps.setInt(3, objectId);
				ps.setString(4, "sentbox");
				ps.setString(5, recipients);
				ps.setString(6, subject);
				ps.setString(7, message);
				ps.setTimestamp(8, time);
				ps.setInt(9, 0);
				ps.execute();
				
				getMails(objectId).add(new Mail(id, objectId, objectId, MailType.SENTBOX, recipients, subject, message, time, formattedTime, false));
				
				player.sendPacket(SystemMessageId.YOU_VE_SENT_MAIL);
			}
		}
		catch (Exception e)
		{
			LOGGER.warning(MailBoard.class.getSimpleName() + ": Couldn't send mail for player " + player.getName() + ". Exception: " + e.getMessage());
		}
	}
	
	/**
	 * Calculates the number of mails that match specific criteria.<br>
	 * It filters mails based on their location, type, and search terms.
	 * @param objectId The unique identifier for the mail container.
	 * @param location The {@code MailType} to filter by.
	 * @param type The category of the search, such as "title" or sender name.
	 * @param search The string used to filter the results.
	 * @return The total count of mails matching the provided filters.
	 */
	private int getMailCount(int objectId, MailType location, String type, String search)
	{
		int count = 0;
		if (!type.isEmpty() && !search.isEmpty())
		{
			boolean byTitle = type.equalsIgnoreCase("title");
			for (Mail mail : getMails(objectId))
			{
				if (!mail.getMailType().equals(location))
				{
					continue;
				}
				
				final String searchLower = search.toLowerCase();
				if (byTitle && mail.getSubject().toLowerCase().contains(searchLower))
				{
					count++;
				}
				else if (!byTitle)
				{
					String writer = getPlayerName(mail.getSenderId());
					if (writer.toLowerCase().contains(searchLower))
					{
						count++;
					}
				}
			}
		}
		else
		{
			for (Mail mail : getMails(objectId))
			{
				if (mail.getMailType().equals(location))
				{
					count++;
				}
			}
		}
		
		return count;
	}
	
	/**
	 * Removes a specific mail from the player's list.<br>
	 * This method cleans up both the memory cache and the database.
	 * @param player The {@code Player} who owns the mail.
	 * @param mailId The unique identifier of the mail to delete.
	 */
	private void deleteMail(Player player, int mailId)
	{
		// Cleanup memory.
		getMails(player.getObjectId()).removeIf(m -> m.getId() == mailId);
		
		// Cleanup database.
		try (Connection con = DatabaseFactory.getConnection();
			PreparedStatement ps = con.prepareStatement(DELETE_MAIL))
		{
			ps.setInt(1, mailId);
			ps.execute();
		}
		catch (Exception e)
		{
			LOGGER.warning(MailBoard.class.getSimpleName() + ": Couldn't delete mail #" + mailId + ". Exception: " + e.getMessage());
		}
	}
	
	/**
	 * Marks a specific mail as read in the database.<br>
	 * This method updates the status of the mail associated with the provided {@code mailId}.<br>
	 * It also updates the {@code Mail} object in the current session if it exists.
	 * @param player The {@code Player} who is viewing the mail.
	 * @param mailId The unique identifier of the mail to be marked as read.
	 */
	private void setMailAsRead(Player player, int mailId)
	{
		final Mail mail = getMail(player, mailId);
		if (mail != null)
		{
			mail.setAsRead();
		}
		
		try (Connection con = DatabaseFactory.getConnection();
			PreparedStatement ps = con.prepareStatement(UPDATE_MAIL_AS_READ))
		{
			ps.setInt(1, mailId);
			ps.execute();
		}
		catch (Exception e)
		{
			LOGGER.warning(MailBoard.class.getSimpleName() + ": Couldn't set read status for mail #" + mailId + ". Exception: " + e.getMessage());
		}
	}
	
	/**
	 * Updates the storage location of a specific mail for a player.<br>
	 * This method modifies the {@code MailType} in memory and updates the database.<br>
	 * If the mail does not exist, no changes are made.
	 * @param player The {@code Player} who owns the mail.
	 * @param mailId The unique identifier of the mail to update.
	 * @param location The new {@code MailType} for the mail.
	 */
	private void setMailLocation(Player player, int mailId, MailType location)
	{
		final Mail mail = getMail(player, mailId);
		if (mail != null)
		{
			mail.setMailType(location);
		}
		
		try (Connection con = DatabaseFactory.getConnection();
			PreparedStatement ps = con.prepareStatement(UPDATE_MAIL_LOCATION))
		{
			ps.setString(1, location.toString().toLowerCase());
			ps.setInt(2, mailId);
			ps.execute();
		}
		catch (Exception e)
		{
			LOGGER.warning(MailBoard.class.getSimpleName() + ": Couldn't set mail #" + mailId + " location. Exception: " + e.getMessage());
		}
	}
	
	/**
	 * Checks if the inbox for a specific object is full.<br>
	 * It returns {@code true} if there are 100 or more mails in the inbox.
	 * @param objectId The unique identifier of the object to check.
	 * @return {@code true} if the inbox is full, {@code false} otherwise.
	 */
	private boolean isInboxFull(int objectId)
	{
		return getMailCount(objectId, MailType.INBOX, "", "") >= 100;
	}
	
	/**
	 * Displays the last forum page for a specific player.<br>
	 * This method calculates the correct page and type based on the {@code Player} mail position.<br>
	 * It then calls {@code showMailList} to render the content.
	 * @param player The {@code Player} object whose mail list will be displayed.
	 */
	private void showLastForum(Player player)
	{
		final int mailPosition = player.getMailPosition();
		final int page = mailPosition % 1000;
		final int type = mailPosition / 1000;
		
		showMailList(player, page, MailType.VALUES[type]);
	}
	
	/**
	 * Retrieves the display name of a player based on their unique ID.<br>
	 * It returns {@code Unknown} if no name is found in the database.
	 * @param objectId The unique identifier for the player.
	 * @return The name of the player as a {@code String}.
	 */
	private static String getPlayerName(int objectId)
	{
		final String name = PlayerInfoTable.getInstance().getNameById(objectId);
		return (name == null) ? "Unknown" : name;
	}
	
	/**
	 * Calculates the total number of pages based on the amount of mail.<br>
	 * Each page displays up to {@code 10} items.
	 * @param mailCount The total number of mails to be displayed.
	 * @return The calculated number of pages as an {@code int}.
	 */
	private static int getPagesCount(int mailCount)
	{
		if (mailCount < 1)
		{
			return 1;
		}
		
		if ((mailCount % 10) == 0)
		{
			return mailCount / 10;
		}
		
		return (mailCount / 10) + 1;
	}
	
	/**
	 * Handles the logic when a player logs into the game.<br>
	 * It checks if the community board feature is enabled in {@code GeneralConfig}.<br>
	 * If the player has unread mail, it sends them a notification message.
	 * @param event The {@code OnPlayerLogin} event containing the player data.
	 */
	private void onPlayerLogin(OnPlayerLogin event)
	{
		if (GeneralConfig.ENABLE_COMMUNITY_BOARD)
		{
			final Player player = event.getPlayer();
			if (checkIfUnreadMail(player))
			{
				player.sendPacket(SystemMessageId.YOU_VE_GOT_MAIL);
				player.sendPacket(ExMailArrived.STATIC_PACKET);
			}
		}
	}
	
	/**
	 * Retrieves the singleton instance of the {@code MailBoard} class.<br>
	 * This method provides a global access point for the mail board system.
	 * @return The single instance of {@code MailBoard}.
	 */
	public static MailBoard getInstance()
	{
		return SingletonHolder.INSTANCE;
	}
	
	private static class SingletonHolder
	{
		protected static final MailBoard INSTANCE = new MailBoard();
	}
}
