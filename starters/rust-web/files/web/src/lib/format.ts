const local = new Intl.DateTimeFormat("en", { dateStyle: "medium" });
const utc = new Intl.DateTimeFormat("en", { dateStyle: "medium", timeZone: "UTC" });

/** An instant (`2026-11-11T08:30:00.000Z`) or a calendar date (`2026-11-11`) as `Nov 11, 2026`. */
export function formatDay(value: string): string {
  const isCalendarDate = !value.includes("T");
  return (isCalendarDate ? utc : local).format(new Date(value));
}
