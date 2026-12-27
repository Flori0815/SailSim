// Prüft die gebaute Seite im Browser: Anzeige gegen die native Rechnung, Wende, Halse,
// Handbetrieb, Schalter, Handyformat, Rechenleistung. Bilder nach SHOTS, falls gesetzt.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { preview } from "vite";

const { chromium, devices } = createRequire(import.meta.url)("playwright");
const root = fileURLToPath(new URL("../..", import.meta.url));
const shots = process.env.SHOTS;
const port = Number(process.env.PORT ?? 4179);

const server = await preview({ root: `${root}web`, preview: { port, strictPort: true, host: "127.0.0.1" } });
const browser = await chromium.launch({ args: ["--enable-unsafe-swiftshader"] });

async function open(options, host, query = "") {
  const context = await browser.newContext({ locale: "de-DE", ...options });
  // Wie auf dem öffentlichen Server: Tabellen von GitHub, hier aus der lokalen Kopie
  let remote = 0;
  await context.route("https://raw.githubusercontent.com/**", (r) => {
    remote++;
    return r.fulfill({
      headers: { "access-control-allow-origin": "*" },
      body: readFileSync(`${root}data/orc/${r.request().url().split("/").pop()}`),
    });
  });
  const page = await context.newPage();
  // Software-Rendering schafft wenige Bilder je Sekunde, Klicks warten darauf
  page.setDefaultTimeout(20000);
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  await page.goto(`http://${host}:${port}/${query}`);
  await page
    .waitForFunction(() => /\d/.test(document.querySelector("#g-speed")?.textContent ?? ""), null, { timeout: 15000 })
    .catch(async () => assert.fail(`Start: ${await page.textContent("#notice")} ${errors.join(" ")}`));
  const gauge = (k) =>
    page.$eval(`#g-${k}`, (e) => parseFloat(e.firstChild.data.replace("−", "-").replace(",", ".")));
  const click = (name) => page.getByRole("button", { name, exact: true }).click();
  const slide = (name, v) =>
    page.getByRole("slider", { name, exact: true }).evaluate((e, v) => {
      e.value = v;
      e.dispatchEvent(new Event("input", { bubbles: true }));
    }, v);
  const until = async (what, test, ms = 30000) => {
    const end = Date.now() + ms;
    while (Date.now() < end) {
      if (await test()) return;
      await page.waitForTimeout(200);
    }
    assert.fail(`${what} nicht erreicht: ${await page.$eval("#gauges", (e) => e.innerText.replace(/\n+/g, " "))}`);
  };
  const shot = (n) => shots && page.screenshot({ path: `${shots}/${n}.png` });
  return { page, errors, gauge, click, slide, until, shot, remote: () => remote, close: () => context.close() };
}

async function desktop() {
  const t = await open({ viewport: { width: 1360, height: 860 } }, "127.0.0.1");
  assert.equal(t.remote(), 6, "Tabellen kommen von der Quelle");

  // Verglichen wird der eingeschwungene Zustand: Die CLI startet aus dem Stand.
  // Fester Trimm, damit die native Rechnung dasselbe rechnet (Grundtrimm der CLI)
  for (const [k, v] of [["Großschot", 10], ["Fockschot", 14], ["Twist Groß", 10], ["Twist Fock", 10], ["Wölbung Groß", 10], ["Wölbung Fock", 12]])
    await t.slide(k, v);
  await t.click("10×");
  await t.page.waitForTimeout(9000);
  const native = execFileSync(`${root}target/release/sailsim`, ["series-segel", "10", "50", "1", "2", "140"], { cwd: root, encoding: "utf8", maxBuffer: 2 ** 26 });
  const lines = native.trim().split("\n").filter((l) => !l.startsWith("#"));
  const last = Object.fromEntries(lines[0].split(",").map((k, i) => [k, Number(lines.at(-1).split(",")[i])]));
  const want = [last.speed / (1852 / 3600), (last.heel * 180) / Math.PI];
  const got = [await t.gauge("speed"), await t.gauge("heel")];
  console.log(`Fahrt, Krängung: Seite ${got}, nativ ${want.map((x) => x.toFixed(2))}`);
  assert.ok(Math.abs(got[0] - want[0]) < 0.06 && Math.abs(got[1] - want[1]) < 0.15);

  // Komponente abschalten wirkt
  await t.page.getByRole("checkbox", { name: "Fock (Streifen)" }).uncheck();
  const slower = got[0] - 0.5;
  await t.until("langsamer ohne Fock", async () => (await t.gauge("speed")) < slower);
  await t.page.getByRole("checkbox", { name: "Fock (Streifen)" }).check();
  await t.page.getByRole("checkbox", { name: "Trimmhilfe" }).check();
  await t.until("Fahrt mit Trimmhilfe", async () => (await t.gauge("speed")) > 6.5);
  await t.shot("desktop");

  await t.click("Wenden");
  await t.until("Wende", async () => Math.abs((await t.gauge("twa")) + 50) < 3 && (await t.gauge("speed")) > 6.5);
  await t.click("Quer");
  await t.click("Von Luv");
  await t.shot("nach-wende");

  await t.slide("Sollkurs", 150);
  await t.until("Raumschotskurs", async () => Math.abs((await t.gauge("twa")) + 150) < 3);
  await t.click("Halsen");
  await t.until("Halse", async () => Math.abs((await t.gauge("twa")) - 150) < 3 && (await t.gauge("speed")) > 5);
  await t.click("Von achtern");
  await t.click("Krängend");
  await t.shot("nach-halse");

  // Handruder: Steuerbord vergrößert den Kurs
  await t.click("1×");
  await t.click("Hand");
  await t.slide("Ruder", 0);
  const before = await t.gauge("course");
  await t.slide("Ruder", 15);
  await t.until("Drehung nach Steuerbord", async () => {
    const d = (((await t.gauge("course")) - before + 540) % 360) - 180;
    return d > 10 && d < 120;
  });

  await t.click("Rechenleistung messen");
  await t.page.waitForSelector("#bench[data-factor]", { timeout: 15000 });
  console.log(await t.page.textContent("#bench"));
  const factor = Number(await t.page.getAttribute("#bench", "data-factor"));
  if (process.env.MIN_FACTOR) assert.ok(factor >= Number(process.env.MIN_FACTOR), `nur ${factor}-fach`);

  await t.click("Neu starten");
  await t.click("Pause");
  assert.deepEqual(t.errors, []);
  await t.close();
}

async function phone() {
  const t = await open(devices["Pixel 7"], "localhost");
  assert.equal(t.remote(), 0, "lokale Kopie wird bevorzugt");
  await t.click("3×");
  await t.page.waitForTimeout(3000);
  const wide = await t.page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
  assert.ok(wide <= 0, `${wide} px zu breit`);
  await t.page.evaluate(() => scrollTo(0, 0));
  await t.shot("handy");
  if (shots) await t.page.screenshot({ path: `${shots}/handy-ganz.png`, fullPage: true });
  assert.deepEqual(t.errors, []);
  await t.close();
}

/** Reffen, Fock rollen, Code 0 mit und ohne Fock */
async function sails() {
  const t = await open({ viewport: { width: 1360, height: 860 } }, "localhost", "?boot=obrigado");
  const force = (name) =>
    t.page.locator("#rows tr", { hasText: name }).evaluate((e) => (e.hidden ? 0 : parseFloat(e.lastChild.textContent.replace("−", "-").replace(".", ""))));
  await t.slide("Stärke", 16);
  await t.click("10×");
  await t.page.waitForTimeout(5000);
  const full = await t.gauge("heel");
  await t.click("2. Reff");
  await t.slide("Fock", 0.6);
  await t.until("weniger Krängung", async () => (await t.gauge("heel")) < full - 8);
  console.log(`Reffen bei 16 kn: ${full}° -> ${await t.gauge("heel")}°`);
  await t.shot("gerefft");

  await t.click("Voll");
  await t.slide("Fock", 1);
  await t.slide("Stärke", 8);
  await t.slide("Sollkurs", 280);
  await t.page.waitForTimeout(5000);
  const jib = await t.gauge("speed");
  await t.page.getByRole("checkbox", { name: "Code 0 setzen" }).check();
  await t.page.waitForTimeout(6000);
  assert.ok((await force("Code 0")) > 100 && Math.abs(await force("Fock (Streifen)")) < 1, "Code 0 zieht, Fock ist eingerollt");
  assert.ok(await t.page.getByRole("slider", { name: "Fockschot" }).isHidden());
  const zero = await t.gauge("speed");
  await t.shot("code0");
  await t.click("Fock stehen lassen");
  await t.page.waitForTimeout(5000);
  assert.ok(Math.abs(await force("Fock (Streifen)")) > 10, "Fock steht hinter dem Code 0");
  await t.shot("code0-mit-fock");
  console.log(`8 kn, TWA 80°: Fock ${jib} kn, Code 0 ${zero} kn, beide ${await t.gauge("speed")} kn`);
  assert.ok(zero > jib);
  assert.deepEqual(t.errors, []);
  await t.close();
}

/** Strom: Stromdreieck, Wind übers Wasser, abgewiesene Wellen */
async function current() {
  const t = await open({ viewport: { width: 1360, height: 860 } }, "localhost", "?boot=obrigado");
  assert.ok(await t.page.locator("#g-sog").evaluate((e) => e.parentElement.hidden), "ohne Strom keine Anzeige über Grund");
  await t.slide("Strom", 2);
  await t.slide("Setzt nach", 180);
  await t.click("10×");
  await t.page.waitForTimeout(9000);
  // Kurs Nordwest, Strom nach Süd: Wind aus Nord nimmt um 2 kn ab
  assert.match(await t.page.locator("fieldset", { hasText: "Strömung" }).innerText(), /mit 8,0 kn aus 000°/);
  const [v, c, sog, cog] = [await t.gauge("speed"), await t.gauge("course"), await t.gauge("sog"), await t.gauge("cog")];
  const rad = Math.PI / 180;
  const [n, e] = [v * Math.cos(c * rad) - 2, v * Math.sin(c * rad)];
  console.log(`Strom 2 kn nach Süd: ${v} kn auf ${c}° -> über Grund ${sog} kn auf ${cog}°`);
  assert.ok(Math.abs(sog - Math.hypot(n, e)) < 0.12 && Math.abs(cog - ((Math.atan2(e, n) / rad + 360) % 360)) < 1.5);
  await t.slide("Strom", 4);
  await t.slide("Setzt nach", 0);
  await t.slide("Höhe", 0.5);
  await t.page.getByText("brechen vorher").waitFor();
  await t.shot("strom");
  assert.deepEqual(t.errors, []);
  await t.close();
}

/** Zweites Boot über die Adresse, dazu die Lizenztexte */
async function obrigado() {
  const t = await open({ viewport: { width: 1360, height: 860 } }, "localhost", "?boot=obrigado");
  assert.equal(await t.page.getByRole("button", { name: "Obrigado" }).getAttribute("aria-pressed"), "true");
  await t.click("10×");
  await t.until("Fahrt der Obrigado", async () => (await t.gauge("speed")) > 5.5);
  await t.page.waitForTimeout(6000);
  console.log(`Obrigado: ${await t.gauge("speed")} kn, ${await t.gauge("heel")}° Krängung bei 10 kn, TWA 50°`);
  const v = await t.gauge("speed");
  assert.ok(v > 5.5 && v < 7.5);
  await t.shot("obrigado");
  await t.click("Wenden");
  await t.until("Wende", async () => Math.abs((await t.gauge("twa")) + 50) < 3 && (await t.gauge("speed")) > 5.5);

  // Seegang: Das Boot bewegt sich, bleibt aber auf Kurs und in Fahrt
  await t.slide("Höhe", 1.5);
  assert.match(await t.page.getByRole("slider", { name: "Periode" }).getAttribute("aria-valuetext"), /4,5/);
  await t.click("3×");
  await t.page.waitForTimeout(6000);
  const heel = [];
  for (let i = 0; i < 25; i++) {
    heel.push(await t.gauge("heel"));
    await t.page.waitForTimeout(120);
  }
  const swing = Math.max(...heel) - Math.min(...heel);
  console.log(`Seegang 1,5 m: Krängung schwankt um ${swing.toFixed(1)}°, ${await t.gauge("speed")} kn, ${await t.page.textContent("#rate")}`);
  assert.ok(swing > 2 && swing < 60);
  assert.ok((await t.page.textContent("#rows")).includes("Beugung der Wellen"));
  // Bugansicht in Zeitlupe, an Bord, Rechennetz
  await t.click("⅓×");
  for (const [name, file] of [["Bug", "bug"], ["An Bord", "an-bord"]]) {
    await t.click(name);
    await t.page.waitForTimeout(3000);
    await t.shot(file);
  }
  await t.page.getByRole("checkbox", { name: "Rechenmodell zeigen" }).check();
  await t.click("Von Lee");
  await t.page.waitForTimeout(500);
  await t.shot("rechennetz");
  await t.page.getByRole("checkbox", { name: "Rechenmodell zeigen" }).uncheck();
  await t.click("Rechenleistung messen");
  await t.page.waitForSelector("#bench[data-factor]", { timeout: 15000 });
  console.log(`im Seegang: ${await t.page.textContent("#bench")}`);
  const text = await (await t.page.request.get(`http://localhost:${port}/lizenzen.txt`)).text();
  assert.ok(text.includes("Marin Lauber") && text.includes("three.js authors"));
  await t.click("YD-41");
  await t.page.waitForURL(/boot=yd41/);
  assert.deepEqual(t.errors, []);
  await t.close();
}

/** Link aus dem Törnplaner: Bedingungen, Vergleich mit dem Plan, weiter zum nächsten Abschnitt, Böe */
async function route() {
  const legs = [
    // Westwind 14 kn, Strom 1 kn nach Nord, Wind von Backbord
    "1782900000,1782903600,reff1,14,270,20,-60,0.6,3.5,280,1,0,6.6,6.9,18",
    "1782903600,1782903600,fock,14,270,20,-90,0,3,280,0,0,5,5,8",
    "1782903600,1782907200,motor,8,90,10,10,0,3,90,0,0,5.5,5.5,0",
  ].join("_");
  const link = (l) => `?boot=obrigado#titel=${encodeURIComponent("Kiel → <b>Marstal")}&i=0&route=${l}`;
  const t = await open({ viewport: { width: 1360, height: 860 } }, "localhost", link(legs));
  const card = t.page.locator("#leg");
  assert.match(await card.innerText(), /Abschnitt 1 von 3[^]*Kiel → <b>Marstal[^]*1\. Reff, Fock voll[^]*Wellen 0,6 m aus 280°[^]*Strom 1,0 kn nach 000°/);
  assert.ok(await t.page.locator("#forces").isHidden());
  const value = (name) => t.page.getByRole("slider", { name, exact: true, includeHidden: true }).inputValue();
  assert.deepEqual([await value("Stärke"), await value("Höhe"), await value("Strom")], ["14", "0.6", "1"]);
  await t.shot("abschnitt");
  await t.page.getByText("Alle Regler und Kräfte").click();
  await t.click("10×");
  await t.until("Windwinkel wie geplant", async () => Math.abs((await t.gauge("twa")) + 60) < 3);
  await t.page.waitForFunction(() => /kn/.test(document.querySelector("#leg tbody td:last-child").textContent));
  await t.page.waitForTimeout(3000);
  console.log(`Abschnitt: ${(await card.locator("tbody").innerText()).replace(/\s+/g, " ")}`);
  await t.click("Böe 20 kn");
  assert.equal(await value("Stärke"), "20");
  await t.click("Nächster ›");
  await t.until("Nur Fock", async () => (await t.page.locator("#rows tr", { hasText: "Groß" }).first().evaluate((e) => e.hidden || Math.abs(parseFloat(e.lastChild.textContent.replace("−", "-"))) < 5)) && (await t.gauge("speed")) > 3);
  assert.equal(await value("Großschot"), "0", "Ohne Groß liegt der Baum in der Mitte");
  await t.shot("nur-fock");
  await t.click("Nächster ›");
  assert.match(await card.innerText(), /Abschnitt 3 von 3[^]*· Motor[^]*Der Motor hält die geplante Fahrt/);
  assert.match(t.page.url(), /i=2&route=/);
  await t.until("Motorfahrt gegenan", async () => Math.abs((await t.gauge("twa")) - 10) < 3 && Math.abs((await t.gauge("speed")) - 5.5) < 0.2 && Math.abs(await t.gauge("heel")) < 2);
  assert.deepEqual([await value("Fock"), await value("Motor")], ["0", "5.5"]);
  await t.shot("motor");
  assert.deepEqual(t.errors, []);
  await t.close();
  // Jede Segelstellung des Planers kommt an, auch mit Unterstrich im Namen
  const sails = ["voll", "reff1", "reff1_fock80", "reff2_fock80", "reff2_fock60", "reff2_fock40", "code0", "fock", "motor"];
  const each = await open({}, "localhost", link(sails.map((s) => `1782900000,1782903600,${s},14,270,20,-60,0,3,280,0,0,6,6,18`).join("_")));
  const names = [];
  for (let i = 1; i <= sails.length; i++) {
    const text = await each.page.locator("#leg").innerText();
    assert.match(text, new RegExp(`Abschnitt ${i} von ${sails.length}`));
    names.push(text.match(/· (.*)/)[1]);
    if (i < sails.length) await each.click("Nächster ›");
  }
  assert.deepEqual(names, ["Groß voll, Fock", "1. Reff, Fock voll", "1. Reff, Fock 80 %", "2. Reff, Fock 80 %", "2. Reff, Fock 60 %", "2. Reff, Fock 40 %", "Groß voll, Code 0", "Nur Fock", "Motor"]);
  // Weiterblättern schreibt die Adresse neu, auch die muss sich wieder öffnen lassen
  await each.page.reload();
  await each.page.getByText(`Abschnitt ${sails.length} von ${sails.length}`).waitFor();
  assert.deepEqual(each.errors, []);
  await each.close();
  const bad = await open({}, "localhost", link("1,2,anderes"));
  await bad.page.getByText("Der Link zur Route ist unvollständig").waitFor();
  assert.equal(await bad.page.locator("#leg").count(), 0);
  await bad.close();
}

async function offline() {
  const context = await browser.newContext();
  await context.route("https://raw.githubusercontent.com/**", (r) => r.abort());
  const page = await context.newPage();
  await page.goto(`http://127.0.0.1:${port}/`);
  await page.getByText("Start fehlgeschlagen").waitFor({ timeout: 15000 });
  await context.close();
}

try {
  // Mit Namen als Argument nur diese Teile, z. B. `node test/smoke.mjs sails`
  const only = process.argv.slice(2);
  const parts = { desktop, obrigado, sails, current, route, phone, offline };
  for (const [name, part] of Object.entries(parts)) if (!only.length || only.includes(name)) await part();
  console.log(`Oberfläche: ${only.join(", ") || "alles"} in Ordnung`);
} finally {
  await browser.close();
  await new Promise((r) => server.httpServer.close(r));
}
