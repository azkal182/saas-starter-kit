import { mkdir, readFile, rm, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const appRoot = path.resolve(__dirname, "..");
const distDir = path.join(appRoot, "dist");
const ssrDir = path.join(appRoot, "dist-ssr");

function escapeHtml(value) {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function normalizePath(routePath) {
  if (routePath === "/") return "/";
  return routePath.replace(/\/+$/, "");
}

async function main() {
  const templatePath = path.join(distDir, "index.html");
  const template = await readFile(templatePath, "utf8");

  const entryUrl = pathToFileURL(
    path.join(ssrDir, "entry-prerender.js"),
  ).href;
  const { getPrerenderRoutes, renderMarketingRoute } = await import(entryUrl);

  const routes = getPrerenderRoutes();
  for (const routePath of routes) {
    const { html, title, description } = await renderMarketingRoute(routePath);
    if (!html || html.trim().length === 0) {
      throw new Error(`Prerendered HTML for ${routePath} was empty.`);
    }

    const normalized = normalizePath(routePath);
    let documentHtml = template.replace(
      '<div id="root"></div>',
      `<div id="root" data-prerendered-path="${escapeHtml(normalized)}">${html}</div>`,
    );
    documentHtml = documentHtml.replace(
      /<title>.*?<\/title>/s,
      `<title>${escapeHtml(title)}</title>`,
    );
    documentHtml = documentHtml.replace(
      /<meta\s+name="description"\s+content="[^"]*"\s*\/>/s,
      `<meta name="description" content="${escapeHtml(description)}" />`,
    );

    if (routePath === "/") {
      await writeFile(templatePath, documentHtml, "utf8");
    } else {
      const targetDir = path.join(distDir, routePath.replace(/^\//, ""));
      await mkdir(targetDir, { recursive: true });
      await writeFile(path.join(targetDir, "index.html"), documentHtml, "utf8");
    }
    console.log(`Prerendered Marketing route: ${routePath}`);
  }

  await rm(ssrDir, { recursive: true, force: true });
}

main().catch((error) => {
  console.error("Marketing prerender failed:", error);
  process.exit(1);
});
