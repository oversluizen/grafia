// Automated Headless Chrome E2E Verification for Grafia WASM Studio App (`SPEC-019` Fase 15 `M15.5`)
// Zero external npm dependencies: uses Node.js built-in http, fs, child_process, and WebSocket (CDP).

import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import os from "node:os";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const distDir = path.resolve(__dirname, "..", "dist");

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".wasm": "application/wasm",
  ".json": "application/json; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".png": "image/png",
  ".svg": "image/svg+xml",
};

function findChrome() {
  const candidates = [
    process.env.CHROME_PATH,
    "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
    "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe",
    "/usr/bin/google-chrome",
    "/usr/bin/chromium-browser",
    "/usr/bin/chromium",
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  ].filter(Boolean);
  for (const c of candidates) {
    if (fs.existsSync(c)) return c;
  }
  throw new Error("No Chrome/Chromium/Edge binary found for WASM E2E verification");
}

function startStaticServer() {
  const served = [];
  const failed = [];
  const server = http.createServer((req, res) => {
    const cleanUrl = (req.url || "/").split("?")[0];
    const rel = cleanUrl === "/" ? "index.html" : cleanUrl.replace(/^\/+/, "");
    const full = path.resolve(distDir, rel);
    if (!full.startsWith(distDir) || !fs.existsSync(full) || fs.statSync(full).isDirectory()) {
      failed.push({ url: cleanUrl, status: 404 });
      res.writeHead(404);
      res.end("Not Found");
      return;
    }
    const ext = path.extname(full).toLowerCase();
    served.push(rel);
    res.writeHead(200, { "Content-Type": MIME[ext] || "application/octet-stream" });
    fs.createReadStream(full).pipe(res);
  });
  return new Promise((resolve) => {
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      resolve({ server, port, served, failed });
    });
  });
}

async function run() {
  const chromeBin = findChrome();
  const { server, port, served, failed } = await startStaticServer();
  const userDataDir = fs.mkdtempSync(path.join(os.tmpdir(), "grafia-wasm-e2e-"));
  const debugPort = 9222 + Math.floor(Math.random() * 500);
  const chrome = spawn(
    chromeBin,
    [
      "--headless=new",
      `--remote-debugging-port=${debugPort}`,
      `--user-data-dir=${userDataDir}`,
      "--window-size=1280,800",
      "--no-first-run",
      "--no-default-browser-check",
      "--disable-gpu-sandbox",
      "--enable-webgl",
      "--ignore-gpu-blocklist",
      "--use-gl=angle",
      "--use-angle=swiftshader",
      "--enable-unsafe-swiftshader",
      "about:blank",
    ],
    { stdio: "ignore" }
  );

  const consoleErrors = [];
  const pageExceptions = [];
  let ws;
  try {
    let targetWsUrl = null;
    for (let i = 0; i < 40; i++) {
      try {
        const resp = await fetch(`http://127.0.0.1:${debugPort}/json/list`);
        const pages = await resp.json();
        const page = pages.find((p) => p.type === "page" && p.webSocketDebuggerUrl);
        if (page) {
          targetWsUrl = page.webSocketDebuggerUrl;
          break;
        }
      } catch {
        // waiting for Chrome CDP endpoint
      }
      await new Promise((r) => setTimeout(r, 150));
    }
    if (!targetWsUrl) throw new Error("Timed out waiting for Chrome DevTools Protocol");

    ws = new WebSocket(targetWsUrl);
    await new Promise((res, rej) => {
      ws.addEventListener("open", res, { once: true });
      ws.addEventListener("error", rej, { once: true });
    });

    let msgId = 1;
    const pending = new Map();
    ws.addEventListener("message", (ev) => {
      const data = JSON.parse(ev.data.toString());
      if (data.id && pending.has(data.id)) {
        const { resolve, reject } = pending.get(data.id);
        pending.delete(data.id);
        if (data.error) reject(new Error(data.error.message));
        else resolve(data.result);
      } else if (data.method === "Runtime.consoleAPICalled" && data.params.type === "error") {
        consoleErrors.push(
          (data.params.args || []).map((a) => a.value ?? a.description ?? "").join(" ")
        );
      } else if (data.method === "Runtime.exceptionThrown") {
        const ex = data.params.exceptionDetails;
        pageExceptions.push(ex?.exception?.description || ex?.text || "Unknown exception");
      }
    });

    const cdp = (method, params = {}) =>
      new Promise((resolve, reject) => {
        const id = msgId++;
        pending.set(id, { resolve, reject });
        ws.send(JSON.stringify({ id, method, params }));
      });

    await cdp("Page.enable");
    await cdp("Runtime.enable");
    await cdp("Page.navigate", { url: `http://127.0.0.1:${port}/index.html` });

    // Wait up to 15s for WASM canvas boot & non-zero canvas size
    let bootInfo = null;
    for (let i = 0; i < 60; i++) {
      await new Promise((r) => setTimeout(r, 250));
      const evalRes = await cdp("Runtime.evaluate", {
        returnByValue: true,
        expression: `(() => {
          const canvas = document.querySelector('canvas');
          const csp = document.querySelector('meta[http-equiv="Content-Security-Policy"]')?.getAttribute('content') || '';
          const loader = document.getElementById('loading_text') || document.getElementById('center_text');
          const loaderVisible = loader ? getComputedStyle(loader).display !== 'none' && loader.offsetParent !== null : false;
          return {
            hasCanvas: !!canvas,
            w: canvas ? canvas.width : 0,
            h: canvas ? canvas.height : 0,
            cspLen: csp.length,
            hasDefaultSrcSelf: csp.includes("default-src 'self'"),
            loaderVisible,
          };
        })()`,
      });
      const v = evalRes?.result?.value;
      if (v && v.hasCanvas && v.w >= 600 && v.h >= 400 && !v.loaderVisible) {
        bootInfo = v;
        break;
      }
      bootInfo = v;
    }

    // Exercise live pointer + keyboard events through WASM eframe loop
    await cdp("Input.dispatchMouseEvent", { type: "mouseMoved", x: 640, y: 400 });
    await cdp("Input.dispatchMouseEvent", { type: "mousePressed", x: 640, y: 400, button: "left", clickCount: 1 });
    await cdp("Input.dispatchMouseEvent", { type: "mouseMoved", x: 680, y: 420, button: "left" });
    await cdp("Input.dispatchMouseEvent", { type: "mouseReleased", x: 680, y: 420, button: "left", clickCount: 1 });
    await cdp("Input.dispatchKeyEvent", { type: "keyDown", key: "v", code: "KeyV" });
    await cdp("Input.dispatchKeyEvent", { type: "keyUp", key: "v", code: "KeyV" });
    await new Promise((r) => setTimeout(r, 500));

    // Capture a screenshot via CDP and verify PNG non-trivial output size
    const shot = await cdp("Page.captureScreenshot", { format: "png" });
    const pngBytes = Buffer.from(shot.data, "base64").length;

    const report = {
      chromeBin,
      servedFiles: [...new Set(served)],
      httpFailures: failed,
      bootInfo,
      screenshotPngBytes: pngBytes,
      consoleErrors,
      pageExceptions,
    };
    console.log(JSON.stringify(report, null, 2));

    if (failed.length > 0) throw new Error(`HTTP 404 failures: ${JSON.stringify(failed)}`);
    if (!served.includes("vector_canvas_demo_bg.wasm")) {
      throw new Error("WASM binary vector_canvas_demo_bg.wasm was never fetched!");
    }
    if (!bootInfo?.hasCanvas || bootInfo.w <= 0 || bootInfo.h <= 0) {
      throw new Error(`Canvas did not boot cleanly: ${JSON.stringify(bootInfo)}`);
    }
    if (!bootInfo.hasDefaultSrcSelf) {
      throw new Error("Strict CSP meta tag missing default-src 'self'");
    }
    if (pngBytes < 5000) {
      throw new Error(`Rendered screenshot unexpectedly tiny (${pngBytes} bytes)`);
    }
    if (consoleErrors.length > 0 || pageExceptions.length > 0) {
      throw new Error(
        `Browser runtime errors detected: console=${JSON.stringify(consoleErrors)} exceptions=${JSON.stringify(pageExceptions)}`
      );
    }
  } finally {
    if (ws && ws.readyState === WebSocket.OPEN) ws.close();
    chrome.kill();
    server.close();
    await new Promise((r) => setTimeout(r, 250));
    try {
      fs.rmSync(userDataDir, { recursive: true, force: true });
    } catch {
      // Windows Chrome profile lock cleanup best-effort
    }
  }
}

run().catch((err) => {
  console.error("WASM_E2E_FAILED:", err);
  process.exit(1);
});
