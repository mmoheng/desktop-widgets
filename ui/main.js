import { formatDate, formatTime, msToNextSecond } from "./lib/clock.js";

const time = document.querySelector("#time");
const date = document.querySelector("#date");

function setText(element, text) {
  if (element.textContent !== text) element.textContent = text;
}

// Reads the system time on every tick, so it corrects itself after sleep.
function tick() {
  const now = new Date();
  setText(time, formatTime(now));
  setText(date, formatDate(now));
  setTimeout(tick, msToNextSecond(now));
}

tick();
