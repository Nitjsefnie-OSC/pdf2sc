// The one place that counts, a Durable Object, so that no limit is passed by two sendings at once. It knows each
// sending by its code and its size. The address (IP) of a sender is never stored: only its keyed hash, with a random key
// of the day, and both are deleted when the day is over. Original code; Cloudflare's public documentation.

import { DurableObject } from "cloudflare:workers";
import { network } from "./check.js";
import { ALL_PER_DAY, BUCKET, BYTES, BYTES_IN_RESERVE, DAY_MS, KEEP_DAYS, RESERVE, SENDER_MISSES, SENDER_PER_DAY, UNFINISHED_MS } from "./limits.js";

const WAITING = 0;
const COMING = 1;
const HERE = 2;

export class Counter extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    this.sql = ctx.storage.sql;
    this.sql.exec(`
      CREATE TABLE IF NOT EXISTS sent (code TEXT PRIMARY KEY, at INTEGER, drawing INTEGER, step INTEGER,
        drawing_is INTEGER, step_is INTEGER, whole INTEGER, gone INTEGER);
      CREATE TABLE IF NOT EXISTS days (day INTEGER PRIMARY KEY, salt BLOB, sendings INTEGER, bytes INTEGER);
      CREATE TABLE IF NOT EXISTS senders (who TEXT PRIMARY KEY, sendings INTEGER, bytes INTEGER, misses INTEGER);`);
  }

  one(query, ...values) {
    return this.sql.exec(query, ...values).toArray()[0];
  }

  // The row of today. The first call of a day forgets the day before, with its key and its senders.
  today(now) {
    const day = Math.floor(now / DAY_MS);
    if (!this.one("SELECT day FROM days WHERE day = ?", day)) {
      this.sql.exec("DELETE FROM days");
      this.sql.exec("DELETE FROM senders");
      this.sql.exec("INSERT INTO days VALUES (?, ?, 0, 0)", day, crypto.getRandomValues(new Uint8Array(32)));
    }
    return this.one("SELECT * FROM days");
  }

  async who(ip, now) {
    const key = await crypto.subtle.importKey("raw", this.today(now).salt, { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
    const sum = await crypto.subtle.sign("HMAC", key, new TextEncoder().encode(network(ip)));
    return Array.from(new Uint8Array(sum, 0, 16), (b) => b.toString(16).padStart(2, "0")).join("");
  }

  // "ok" and the room is taken, or why there is none: "sender", "large", "day" or "full". After who() nothing waits, so no
  // other call comes between the look and the count.
  async reserve(code, ip, sizes, now) {
    const who = await this.who(ip, now);
    const day = this.today(now);
    const bytes = sizes.drawing + sizes.step;
    const total = (this.one("SELECT SUM(drawing + step) AS total FROM sent").total ?? 0) + bytes;
    const most = total > BUCKET - RESERVE ? BYTES_IN_RESERVE : BYTES;
    const sender = this.one("SELECT * FROM senders WHERE who = ?", who);
    if (total > BUCKET) return "full";
    if (bytes > most.sender) return "large";
    if ((sender?.sendings ?? 0) >= SENDER_PER_DAY || (sender?.bytes ?? 0) + bytes > most.sender) return "sender";
    if (day.sendings >= ALL_PER_DAY || day.bytes + bytes > most.all) return "day";
    this.sql.exec("INSERT INTO senders VALUES (?, 1, ?, 0) ON CONFLICT (who) DO UPDATE SET sendings = sendings + 1, bytes = bytes + excluded.bytes", who, bytes);
    this.sql.exec("UPDATE days SET sendings = sendings + 1, bytes = bytes + ?", bytes);
    this.sql.exec("INSERT INTO sent VALUES (?, ?, ?, ?, ?, ?, 0, 0)", code, now, sizes.drawing, sizes.step, WAITING, sizes.step ? WAITING : HERE);
    return "ok";
  }

  // A file may come once, and only with the size that the form said.
  begin(code, role, size) {
    const row = this.one("SELECT * FROM sent WHERE code = ? AND gone = 0", code);
    if (!row) return "unknown";
    if (row[`${role}_is`] !== WAITING) return "twice";
    if (row[role] !== size) return "size";
    this.set(code, role, COMING);
    return "ok";
  }

  // False when the sending was deleted while the file came in.
  arrived(code, role) {
    if (!this.one("SELECT code FROM sent WHERE code = ? AND gone = 0", code)) return false;
    this.set(code, role, HERE);
    return true;
  }

  // Whether all files are here, so that the page may confirm: "ok", "files" or "unknown".
  ready(code) {
    const row = this.one("SELECT * FROM sent WHERE code = ? AND gone = 0", code);
    if (!row) return "unknown";
    return row.drawing_is === HERE && row.step_is === HERE ? "ok" : "files";
  }

  // From here on the sending counts, and the night leaves it. False when it was deleted meanwhile.
  confirm(code) {
    if (this.ready(code) !== "ok") return false;
    this.sql.exec("UPDATE sent SET whole = 1 WHERE code = ?", code);
    return true;
  }

  set(code, role, state) {
    this.sql.exec(role === "step" ? "UPDATE sent SET step_is = ? WHERE code = ?" : "UPDATE sent SET drawing_is = ? WHERE code = ?", state, code);
  }

  // Marks a sending as gone. Its files are deleted next, then comes remove(). When that stops half way, old() names it
  // again in the night. A right code is always accepted; only wrong ones are counted.
  async forget(code, ip, now) {
    const who = await this.who(ip, now);
    const row = this.one("SELECT * FROM sent WHERE code = ?", code);
    if (!row) {
      if ((this.one("SELECT misses FROM senders WHERE who = ?", who)?.misses ?? 0) >= SENDER_MISSES) return "sender";
      this.sql.exec("INSERT INTO senders VALUES (?, 0, 0, 1) ON CONFLICT (who) DO UPDATE SET misses = misses + 1", who);
      return "unknown";
    }
    if (!row.gone) this.giveBack(row, who, now);
    this.sql.exec("UPDATE sent SET gone = 1 WHERE code = ?", code);
    return "ok";
  }

  // What came today and goes again takes no room of today, so that a person whose connection broke can send once more.
  // The number of sendings stays counted.
  giveBack(row, who, now) {
    if (Math.floor(row.at / DAY_MS) !== Math.floor(now / DAY_MS)) return;
    const bytes = row.drawing + row.step;
    this.sql.exec("UPDATE days SET bytes = MAX(0, bytes - ?)", bytes);
    this.sql.exec("UPDATE senders SET bytes = MAX(0, bytes - ?) WHERE who = ?", bytes, who);
  }

  remove(codes) {
    for (const code of codes) this.sql.exec("DELETE FROM sent WHERE code = ?", code);
  }

  // The same after a delete by the person. While a file still comes in, the row stays, marked as gone: should the Worker
  // be ended before it looks at that file, the night deletes it.
  removeUnlessComing(code) {
    this.sql.exec("DELETE FROM sent WHERE code = ? AND drawing_is != ? AND step_is != ?", code, COMING, COMING);
  }

  // What has to go tonight: old, deleted, or never confirmed. It is marked as gone here, so that no confirmation comes
  // between this and the deleting. At most 200, because R2 deletes 1000 names in one call and a sending can have five.
  // This also forgets the senders of yesterday when nobody came today.
  old(now) {
    this.today(now);
    const rows = this.sql.exec(
      "SELECT code FROM sent WHERE gone = 1 OR at < ? OR (at < ? AND whole = 0) ORDER BY at LIMIT 200",
      now - KEEP_DAYS * DAY_MS, now - UNFINISHED_MS);
    const codes = rows.toArray().map((r) => r.code);
    for (const code of codes) this.sql.exec("UPDATE sent SET gone = 1 WHERE code = ?", code);
    return codes;
  }
}
