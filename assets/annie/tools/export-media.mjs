import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const [, , executable] = process.argv;
if (!executable || !path.isAbsolute(executable)) throw new Error("Pass the absolute path to Chrome or Edge.");
const here = path.dirname(fileURLToPath(import.meta.url));
const library = path.dirname(here);
const media = path.join(library, "studio/examples/box-width");
const asset = path.join(library, "reference/annie-sprite.png");
const image = "data:image/png;base64," + fs.readFileSync(asset).toString("base64");
const audio = fs.readFileSync(path.join(media, "box-width-cues.wav")).toString("base64");

// Only the child we started inherits these DevTools pipes. There is no
// listening debug port, page discovery request or network-supplied endpoint.
async function* messages(pipe) {
  let pending = "";
  for await (const chunk of pipe.setEncoding("utf8")) {
    pending += chunk;
    if (pending.length > 64 * 1024 * 1024) throw new Error("Oversized browser reply");
    for (let end; (end = pending.indexOf("\0")) !== -1;) {
      const frame = pending.slice(0, end);
      pending = pending.slice(end + 1);
      if (frame) yield JSON.parse(frame);
    }
  }
}

const temporary = fs.realpathSync(os.tmpdir());
const profile = fs.mkdtempSync(path.join(temporary, "annie-repertoire-"));
const browser = spawn(executable, [
  "--headless", "--disable-gpu", "--no-first-run", "--disable-background-networking",
  "--disable-background-timer-throttling", "--disable-renderer-backgrounding",
  "--autoplay-policy=no-user-gesture-required", "--remote-debugging-pipe",
  "--user-data-dir=" + profile, "about:blank",
], {windowsHide: true, stdio: ["ignore", "ignore", "ignore", "pipe", "pipe"]});
const exited = new Promise(resolve => {
  browser.once("exit", () => resolve(true));
  browser.once("error", () => resolve(true));
});
const input = browser.stdio[3];
const replies = messages(browser.stdio[4]);
const timeout = setTimeout(() => browser.kill(), 60000);
let serial = 0;
async function call(method, params, sessionId) {
  const id = ++serial;
  input.write(JSON.stringify({id, method, params, sessionId}) + "\0");
  for (;;) {
    const {done, value} = await replies.next();
    if (done) throw new Error("Browser stopped during " + method);
    if (value.id !== id) continue; // Unsolicited DevTools notifications.
    if (value.error || value.result?.exceptionDetails) {
      throw new Error(value.error?.message ||
        value.result.exceptionDetails.exception?.description || "Browser evaluation failed");
    }
    return value.result;
  }
}

try {
  const {targetId} = await call("Target.createTarget", {url: "about:blank"});
  const {sessionId} = await call("Target.attachToTarget", {targetId, flatten: true});
  await call("Runtime.evaluate", {
    expression: fs.readFileSync(path.join(here, "box-media.js"), "utf8"),
  }, sessionId);
  const result = await call("Runtime.evaluate", {
    expression: "window.exportAnnie(" + JSON.stringify({image, audio}) + ")",
    awaitPromise: true, returnByValue: true,
  }, sessionId);
  // The Rust exporter validates all seven outputs before creating a directory.
  process.stdout.write(JSON.stringify(result.result.value));
} finally {
  clearTimeout(timeout);
  if (input.writable) {
    input.end(JSON.stringify({id: ++serial, method: "Browser.close"}) + "\0");
  }
  let stopped = await Promise.race([exited,delay(3000,false)]);
  if (!stopped) {
    browser.kill();
    stopped = await Promise.race([exited,delay(3000,false)]);
  }
  if (stopped && path.dirname(fs.realpathSync(profile)) === temporary &&
      path.basename(profile).startsWith("annie-repertoire-")) {
    fs.rmSync(profile,{recursive:true,force:true,maxRetries:5,retryDelay:200});
  }
}
