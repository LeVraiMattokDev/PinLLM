import { readFile, writeFile } from "node:fs/promises";

const publicKey = process.env.TAURI_UPDATER_PUBLIC_KEY;
if (!publicKey) throw new Error("TAURI_UPDATER_PUBLIC_KEY est requis");
const source = await readFile(
  new URL("../src-tauri/tauri.release.conf.json.example", import.meta.url),
  "utf8"
);
await writeFile(
  new URL("../src-tauri/tauri.release.conf.json", import.meta.url),
  source.replace("__TAURI_UPDATER_PUBLIC_KEY__", publicKey),
  "utf8"
);
