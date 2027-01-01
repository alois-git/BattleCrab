/**
 * The public website must contain nothing of the admin page
 * (docs/DASHBOARD.md §16.7). Requires a built frontend (`bun run build`).
 */
import { expect, test } from "bun:test";
import { Glob } from "bun";

async function scriptsOf(folder: string): Promise<string> {
  const root = new URL(`../${folder}`, import.meta.url).pathname;
  const files = await Array.fromAsync(new Glob("*.js").scan(root));
  const texts = await Promise.all(files.map((file) => Bun.file(`${root}/${file}`).text()));
  return texts.join("\n");
}

const built = await Bun.file(
  new URL("../dist-admin/index.html", import.meta.url).pathname,
).exists();

test.skipIf(!built)("only the admin page knows the admin API", async () => {
  const adminCalls = ["/admin/accounts", "/admin/monitor", "/admin/ip-bans", "/admin/logs"];
  const website = await scriptsOf("dist");
  const adminPage = await scriptsOf("dist-admin");
  expect(website.length).toBeGreaterThan(0);
  for (const call of adminCalls) {
    expect(website).not.toContain(call);
    expect(adminPage).toContain(call);
  }
});
