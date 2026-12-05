import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const [, , executable] = process.argv;
if (!executable) throw new Error("Pass the absolute path to Chrome or Edge.");
const here = path.dirname(fileURLToPath(import.meta.url));
const library = path.dirname(here);
const media = path.join(library, "studio/examples/box-width");
const atlasDirectory = path.join(library, "studio/2d");
const asset = path.resolve(library, "../../docs/agentic/annie-concepts/v2/annie-sprite.png");
const image = "data:image/png;base64," + fs.readFileSync(asset).toString("base64");
const audio = fs.readFileSync(path.join(media, "box-width-cues.wav")).toString("base64");

function receive(socket, message, limit = 45000) {
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      socket.removeEventListener("message", read);
      reject(new Error("Browser timed out on " + message.method));
    }, limit);
    function read(event) {
      const response = JSON.parse(event.data);
      if (response.id !== message.id) return;
      clearTimeout(timer);
      socket.removeEventListener("message", read);
      if (response.error || response.result?.exceptionDetails) {
        const error = response.error?.message || response.result.exceptionDetails.exception?.description;
        reject(new Error(error || "Browser evaluation failed"));
      } else {
        resolve(response.result);
      }
    }
    socket.addEventListener("message", read);
    socket.send(JSON.stringify(message));
  });
}

function writeMedia(file, data, kind) {
  const separator = data.indexOf(";base64,");
  if (separator < 0 || !data.startsWith("data:" + kind)) {
    throw new Error("Unexpected output format for " + file);
  }
  const bytes = Buffer.from(data.slice(separator + 8), "base64");
  if (bytes.length < 256 || bytes.length > 8 * 1024 * 1024) {
    throw new Error("Unexpected output size for " + file);
  }
  fs.writeFileSync(file, bytes);
}

const temporary = fs.realpathSync(os.tmpdir());
const profile = fs.mkdtempSync(path.join(temporary, "annie-repertoire-"));
const browser = spawn(executable, [
  "--headless", "--disable-gpu", "--no-first-run", "--disable-background-networking",
  "--disable-background-timer-throttling", "--disable-renderer-backgrounding",
  "--autoplay-policy=no-user-gesture-required", "--remote-debugging-port=0",
  "--user-data-dir=" + profile, "about:blank",
], {windowsHide: true, stdio: "ignore"});
const exited = new Promise(resolve => {
  browser.once("exit", () => resolve(true));
  browser.once("error", () => resolve(true));
});
let socket;
try {
  const portFile = path.join(profile, "DevToolsActivePort");
  for (let i = 0; i < 120 && !fs.existsSync(portFile); i++) await delay(50);
  const port = Number(fs.readFileSync(portFile, "utf8").split(/\r?\n/, 1)[0]);
  const pages = await (await fetch("http://127.0.0.1:" + port + "/json/list")).json();
  socket = new WebSocket(pages.find(target => target.type === "page").webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    socket.addEventListener("open", resolve, {once:true});
    socket.addEventListener("error", reject, {once:true});
  });
  await receive(socket, {id:1,method:"Runtime.evaluate",params:{
    expression:fs.readFileSync(path.join(here,"box-media.js"),"utf8"),
  }});
  const result = await receive(socket, {id:2,method:"Runtime.evaluate",params:{
    expression:"window.exportAnnie(" + JSON.stringify({image,audio}) + ")",
    awaitPromise:true,returnByValue:true,
  }});
  const data = result.result.value;
  writeMedia(path.join(atlasDirectory,"annie-atlas.png"),data.game.image,"image/png");
  fs.writeFileSync(path.join(atlasDirectory,"annie-atlas.json"),JSON.stringify(data.game.metadata,null,2)+"\n");
  writeMedia(path.join(media,"box-width-before.png"),data.before,"image/png");
  writeMedia(path.join(media,"box-width-after.png"),data.after,"image/png");
  writeMedia(path.join(media,"box-width.gif"),data.gif,"image/gif");
  writeMedia(path.join(media,"box-width.webm"),data.video,"video/webm");
  writeMedia(path.join(media,"box-width.mp4"),data.mobile,"video/mp4");
  console.log("Exported the atlas and the curated box-width media.");
} finally {
  if (socket?.readyState === WebSocket.OPEN) {
    socket.send(JSON.stringify({id:3,method:"Browser.close"}));
    socket.close();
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
