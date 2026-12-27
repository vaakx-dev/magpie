((x, y, action) => {
  const key = Symbol.for("magpie.autoPictureInPicture");
  const playing = (video) => !video.paused && !video.ended && video.readyState >= 2 && video.videoWidth > 0;
  const release = (owner) => {
    if (document[key] === owner) delete document[key];
  };
  const dock = async () => {
    const owner = document[key];
    if (!owner) return false;
    owner.returned = true;
    await owner.request;
    if (!owner.returned || owner !== document[key] || document.pictureInPictureElement !== owner.video) return false;
    await document.exitPictureInPicture();
    release(owner);
    return true;
  };
  const float = async () => {
    if (document[key]) {
      document[key].returned = false;
      return false;
    }
    if (document.pictureInPictureElement || window.documentPictureInPicture?.window) return false;
    const video = Array.from(document.querySelectorAll("video")).find(
      (video) => playing(video) && !video.disablePictureInPicture,
    );
    if (!video) return false;
    if (!document.pictureInPictureEnabled) throw new Error("Picture-in-picture is unavailable on this page");
    const owner = { video, request: video.requestPictureInPicture() };
    document[key] = owner;
    const leave = () => release(owner);
    video.addEventListener("leavepictureinpicture", leave, { once: true });
    try {
      await owner.request;
      return true;
    } catch (error) {
      video.removeEventListener("leavepictureinpicture", leave);
      release(owner);
      throw error;
    }
  };
  if (action === "float") return float();
  if (action === "dock") return dock();
  const atPoint = document.elementsFromPoint(x, y).find((element) => element instanceof HTMLVideoElement);
  const main = document.querySelector("video.html5-main-video") || document.querySelector("video");
  const watching = location.hostname.endsWith("youtube.com") && location.pathname === "/watch";
  if (action === "find") return Boolean(atPoint) || (watching && Boolean(main) && playing(main));
  const toggled = document.pictureInPictureElement
    ? document.exitPictureInPicture()
    : (atPoint || main)?.requestPictureInPicture();
  toggled?.catch((error) => console.error("Magpie picture-in-picture failed", error));
  return Boolean(toggled);
})
