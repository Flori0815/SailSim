import { createReadStream, existsSync, readFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import { defineConfig, type Connect } from "vite";

// Liegen die ORC-Tabellen lokal vor (scripts/fetch_orc.sh), liefert der
// Entwicklungsserver sie aus. In den Build kommen sie nie: Rechte unklar.
const orc: Connect.NextHandleFunction = (req, res, next) => {
  const url = (req.url ?? "").split("?")[0];
  if (!url.startsWith("/orc/")) return next();
  const file = resolve(import.meta.dirname, "../data/orc", basename(url));
  if (!existsSync(file)) {
    res.statusCode = 404;
    return res.end();
  }
  createReadStream(file).pipe(res);
};

export default defineConfig({
  base: "./",
  worker: { format: "es" },
  build: { chunkSizeWarningLimit: 900 },
  server: { fs: { allow: [".."] } },
  plugins: [
    {
      // Lizenztexte der ausgelieferten Fremdanteile
      name: "lizenzen",
      apply: "build",
      generateBundle() {
        const read = (f: string) => readFileSync(resolve(import.meta.dirname, f), "utf8");
        const source = `${read("../THIRD_PARTY.md")}\n# three.js\n\n${read("node_modules/three/LICENSE")}`;
        this.emitFile({ type: "asset", fileName: "lizenzen.txt", source });
      },
    },
    {
      name: "orc-lokal",
      configureServer: (s) => void s.middlewares.use(orc),
      configurePreviewServer: (s) => void s.middlewares.use(orc),
    },
  ],
});
