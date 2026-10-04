import { build } from "esbuild";
import { cp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "..");
const targets = ["chrome", "firefox"];

for (const target of targets) {
  const outdir = resolve(root, "build", target);
  await rm(outdir, { recursive: true, force: true });
  await mkdir(outdir, { recursive: true });
  await build({
    entryPoints: {
      background: resolve(root, "src/background.ts"),
      content: resolve(root, "src/content.ts"),
      options: resolve(root, "src/options.ts"),
    },
    bundle: true,
    format: target === "chrome" ? "esm" : "iife",
    target: target === "chrome" ? "chrome120" : "firefox121",
    outdir,
  });
  await cp(resolve(root, "static"), outdir, { recursive: true });
  const manifest = await readFile(resolve(root, "manifests", `${target}.json`), "utf8");
  await writeFile(resolve(outdir, "manifest.json"), manifest);
}

