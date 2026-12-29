import test from "node:test";
import assert from "node:assert/strict";
import { formatTime, formatDate, msToNextSecond } from "../ui/lib/clock.js";

const at = (h, m) => new Date(2026, 11, 28, h, m);

test("midnight and noon read 12", () => {
  assert.equal(formatTime(at(0, 5)), "12:05");
  assert.equal(formatTime(at(12, 0)), "12:00");
});
test("evening uses 12-hour time", () => assert.equal(formatTime(at(20, 22)), "8:22"));
test("date is short weekday, month, day", () => assert.equal(formatDate(at(20, 22)), "Mon Dec 28"));
test("next tick lands on the second", () =>
  assert.equal(msToNextSecond(new Date(2026, 11, 28, 1, 1, 1, 250)), 750));
