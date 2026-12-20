// Vision Client cosmetics backend - zero dependencies, Node 18+.
// Every cosmetic is free: there is no payment, ownership check, or unlock.
// It only remembers what each player has equipped, keyed by Minecraft UUID,
// so the in-game mod can show everyone's outfit to each other.
//
// Run:  node server.js            (PORT env var, default 3210)
// Host it anywhere Node runs (FIRE's panel hosting works: no npm install).
//
// API:
//   GET  /catalog                 -> full free catalog
//   GET  /player/:uuid            -> { uuid, equipped: { cape, aura, wings, ... } }
//   POST /player/:uuid/equip      -> body { slot, itemId }  (itemId null = unequip)
//   GET  /players?uuids=a,b,c     -> outfits for many players at once (mod sync)

const http = require("http");
const fs = require("fs");
const path = require("path");

const PORT = process.env.PORT || 3210;
const catalog = JSON.parse(
  fs.readFileSync(path.join(__dirname, "..", "catalog.json"), "utf8")
);
const byId = new Map(catalog.items.map((i) => [i.id, i]));
const DATA_FILE = path.join(__dirname, "data.json");
let players = {};
try { players = JSON.parse(fs.readFileSync(DATA_FILE, "utf8")); } catch {}

const SLOTS = ["cape", "aura", "wings", "hat", "emote", "pet", "shoulder",
               "nameplate", "backpack", "boots", "glove", "glasses"];
const UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

function save() {
  fs.writeFileSync(DATA_FILE, JSON.stringify(players, null, 2));
}
function outfit(uuid) {
  return { uuid, equipped: players[uuid] || {} };
}
function send(res, code, obj) {
  const body = JSON.stringify(obj);
  res.writeHead(code, {
    "Content-Type": "application/json",
    "Access-Control-Allow-Origin": "*",
    "Access-Control-Allow-Headers": "Content-Type",
    "Access-Control-Allow-Methods": "GET,POST,OPTIONS",
  });
  res.end(body);
}

const server = http.createServer((req, res) => {
  const url = new URL(req.url, "http://localhost");
  if (req.method === "OPTIONS") return send(res, 204, {});

  if (req.method === "GET" && url.pathname === "/catalog") {
    return send(res, 200, catalog);
  }
  if (req.method === "GET" && url.pathname === "/players") {
    const uuids = (url.searchParams.get("uuids") || "")
      .split(",").filter((u) => UUID_RE.test(u)).slice(0, 100);
    return send(res, 200, { players: uuids.map(outfit) });
  }
  const m = url.pathname.match(/^\/player\/([^/]+)(\/equip)?$/);
  if (m) {
    const uuid = m[1].toLowerCase();
    if (!UUID_RE.test(uuid)) return send(res, 400, { error: "invalid uuid" });
    if (req.method === "GET" && !m[2]) return send(res, 200, outfit(uuid));
    if (req.method === "POST" && m[2]) {
      let raw = "";
      req.on("data", (c) => { raw += c; if (raw.length > 4096) req.destroy(); });
      req.on("end", () => {
        let body;
        try { body = JSON.parse(raw); } catch {
          return send(res, 400, { error: "invalid json" });
        }
        const { slot, itemId } = body;
        if (!SLOTS.includes(slot)) return send(res, 400, { error: "invalid slot" });
        if (itemId !== null && itemId !== undefined) {
          const item = byId.get(itemId);
          if (!item) return send(res, 400, { error: "unknown item" });
          if (item.type !== slot) return send(res, 400, { error: "item does not fit slot" });
        }
        players[uuid] = players[uuid] || {};
        if (itemId) players[uuid][slot] = itemId;
        else delete players[uuid][slot];
        save();
        return send(res, 200, outfit(uuid));
      });
      return;
    }
  }
  send(res, 404, { error: "not found" });
});

server.listen(PORT, () =>
  console.log(`Vision cosmetics backend on :${PORT} (${catalog.items.length} free items)`)
);
