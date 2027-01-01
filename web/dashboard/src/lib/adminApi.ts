import {
  del,
  post,
  put,
  request,
  type AdminAccountDetail,
  type AdminAccountList,
  type AdminGameAccount,
  type AdminSortDir,
  type AdminSortKey,
  type ConnectedClient,
  type ConnectedClients,
  type IpBan,
  type IpBanCreated,
  type IpBanInput,
  type IpBans,
  type LogSearchParams,
  type LogSearchResult,
  type LogStreams,
  type MonitorSeries,
  type MonitorService,
  type MonitorServices,
} from "./api";

/**
 * The `/admin` API, which only the admin page's own server has. Every call
 * 403s for an account that is not an admin.
 *
 * Access levels only ever go to 0 (restore) or negative (ban) from here; the
 * server refuses anything positive, so there is deliberately no "promote".
 */
export const adminApi = {
  accounts: (q: string, offset: number, limit: number, sort: AdminSortKey, dir: AdminSortDir) =>
    request<AdminAccountList>(
      `/admin/accounts?q=${encodeURIComponent(q)}&offset=${offset}&limit=${limit}` +
        `&sort=${sort}&dir=${dir}`,
    ),

  account: (email: string) =>
    request<AdminAccountDetail>(`/admin/accounts/${encodeURIComponent(email)}`),

  verifyMaster: (email: string) =>
    post<void>(`/admin/accounts/${encodeURIComponent(email)}/verify`, {}),

  setMasterAccessLevel: (email: string, level: number) =>
    post<void>(`/admin/accounts/${encodeURIComponent(email)}/access-level`, { level }),

  searchGameAccounts: (q: string, limit: number) =>
    request<AdminGameAccount[]>(`/admin/game-accounts?q=${encodeURIComponent(q)}&limit=${limit}`),

  /** Creates a game account under the admin's own master, at the admin's
   *  access level — a GM game account. */
  createGameAccount: (login: string, password: string) =>
    post<void>(`/admin/game-accounts`, { login, password }),

  setGameAccountAccessLevel: (login: string, level: number) =>
    post<void>(`/admin/game-accounts/${encodeURIComponent(login)}/access-level`, { level }),

  setGameAccountPassword: (login: string, password: string) =>
    post<void>(`/admin/game-accounts/${encodeURIComponent(login)}/password`, { password }),

  monitor: {
    services: () => request<MonitorServices>("/admin/monitor/services"),

    series: (service: MonitorService, from: number, to: number, maxPoints: number) =>
      request<MonitorSeries>(
        `/admin/monitor/series?service=${service}&from=${from}&to=${to}&maxPoints=${maxPoints}`,
      ),

    clients: () => request<ConnectedClients>("/admin/monitor/clients"),

    /** Closes one connection; 404 when it already left. Recorded in gmaudit. */
    disconnect: (c: ConnectedClient) =>
      post<void>("/admin/monitor/clients/disconnect", {
        service: c.service,
        id: c.id,
        connectedMs: c.connectedMs,
        ip: c.ip,
        account: c.account,
      }),
  },

  /** The login server's IP ban list. Every change is recorded in gmaudit. */
  ipBans: {
    list: () => request<IpBans>("/admin/ip-bans"),

    /** Bans `ip` (replacing a ban already on it); with `disconnect`, also
     *  closes every connection it covers, on both servers. */
    create: (ban: IpBanInput, disconnect: boolean) =>
      post<IpBanCreated>("/admin/ip-bans", { ...ban, disconnect }),

    update: (ip: string, ban: IpBanInput) =>
      put<IpBan>(`/admin/ip-bans/${encodeURIComponent(ip)}`, ban),

    remove: (ip: string) => del<void>(`/admin/ip-bans/${encodeURIComponent(ip)}`),
  },

  logs: {
    streams: () => request<LogStreams>("/admin/logs/streams"),

    /** Every call is recorded server-side in the gmaudit log. */
    search: (p: LogSearchParams) => {
      const qs = new URLSearchParams({
        service: p.service,
        stream: p.stream,
        from: String(p.from),
        to: String(p.to),
        q: p.q,
        regex: String(p.regex),
      });
      if (p.level) qs.set("level", p.level);
      if (p.limit) qs.set("limit", String(p.limit));
      if (p.cursor) qs.set("cursor", p.cursor);
      return request<LogSearchResult>(`/admin/logs/search?${qs}`);
    },
  },
};
