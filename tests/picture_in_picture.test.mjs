import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";

const script = readFileSync(new URL("../src/webview/picture_in_picture.js", import.meta.url), "utf8");

function page() {
  const videos = [];
  const document = {
    pictureInPictureEnabled: true,
    pictureInPictureElement: null,
    querySelectorAll: () => videos,
    querySelector: () => videos[0],
    elementsFromPoint: () => videos,
    async exitPictureInPicture() {
      const video = document.pictureInPictureElement;
      document.pictureInPictureElement = null;
      video.dispatchEvent(new Event("leavepictureinpicture"));
    },
  };
  class Video extends EventTarget {
    readyState = 4;
    videoWidth = 640;
    async requestPictureInPicture() {
      document.pictureInPictureElement = this;
    }
  }
  const window = {};
  const context = { document, window, HTMLVideoElement: Video, location: new URL("https://media.example") };
  const run = (action) => runInNewContext(script, context)(0, 0, action);
  const add = (properties) => {
    const video = Object.assign(new Video(), properties);
    videos.push(video);
    return video;
  };
  return { add, run, document, window };
}

test("only playable video floats and a return docks it once", async () => {
  const { add, run, document } = page();
  add({ paused: true });
  add({ ended: true });
  add({ readyState: 1 });
  add({ disablePictureInPicture: true });
  assert.equal(await run("float"), false);
  const playing = add();
  assert.equal(await run("float"), true);
  assert.equal(document.pictureInPictureElement, playing);
  assert.equal(await run("dock"), true);
  assert.equal(document.pictureInPictureElement, null);
  assert.equal(await run("dock"), false);
});

test("manual PiP remains independent even after a manual exit and re-entry on the same video", async () => {
  const { add, run, document, window } = page();
  const video = add();
  window.documentPictureInPicture = { window: {} };
  assert.equal(await run("float"), false);
  window.documentPictureInPicture.window = null;
  await run("float");
  run("toggle");
  run("toggle");
  assert.equal(await run("float"), false);
  assert.equal(await run("dock"), false);
  assert.equal(document.pictureInPictureElement, video);
});

test("return while entry is pending docks only after entry completes", async () => {
  const { add, run, document } = page();
  const entry = Promise.withResolvers();
  const video = add({ async requestPictureInPicture() {
    await entry.promise;
    document.pictureInPictureElement = this;
  } });
  const floating = run("float");
  const docking = run("dock");
  entry.resolve();
  await floating;
  assert.equal(await docking, true);
  assert.notEqual(document.pictureInPictureElement, video);
});

test("denied entry reports the error and leaves the next switch eligible", async () => {
  const { add, run, document } = page();
  const video = add({ async requestPictureInPicture() { throw new Error("Denied"); } });
  await assert.rejects(run("float"), /Denied/);
  assert.equal(await run("dock"), false);
  delete video.requestPictureInPicture;
  await run("float");
  assert.equal(document.pictureInPictureElement, video);
});
