// Where the drawing stands on a narrow page, and the buttons that zoom it (#2). Original code.

import { $, app } from "./work.js";

export function startLayout() {
  // On a narrow page the drawing stays on top when 34 lines of letters have room there beside the
  // legend, and nothing scrolls to a place under it. A media query does not know how large the letters are now.
  const root = document.documentElement;
  const stage = document.querySelector(".stage");
  const layout = () => {
    const letters = parseFloat(getComputedStyle(root).fontSize);
    const narrow = !matchMedia("(min-width: 62rem)").matches;
    const room = innerHeight - $("legend").offsetHeight >= 34 * letters;
    root.classList.toggle("over", narrow && room);
    root.classList.toggle("tight", narrow && !room);
    root.style.scrollPaddingTop = narrow && room ? `${stage.offsetHeight + 8}px` : "";
  };
  new ResizeObserver(layout).observe(stage);
  addEventListener("resize", layout);
  $("zoom-in").onclick = () => app.stage.zoomBy(1.5);
  $("zoom-out").onclick = () => app.stage.zoomBy(1 / 1.5);
  $("zoom-fit").onclick = () => app.stage.fit();
}
