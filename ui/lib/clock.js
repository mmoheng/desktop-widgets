const DAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

export function formatTime(date) {
  const minutes = String(date.getMinutes()).padStart(2, "0");
  return `${date.getHours() % 12 || 12}:${minutes}`;
}

export function formatDate(date) {
  return `${DAYS[date.getDay()]} ${MONTHS[date.getMonth()]} ${date.getDate()}`;
}

export function msToNextSecond(date) {
  return 1000 - date.getMilliseconds();
}
