// ISO 8601 week number - the week numbering used in Sweden (weeks start on
// Monday, and week 1 is the week containing the year's first Thursday).
export function isoWeek(date: Date): number {
  const d = new Date(Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()));
  // Move to the Thursday of this week: that day's year is the week's year.
  const day = d.getUTCDay() || 7;
  d.setUTCDate(d.getUTCDate() + 4 - day);
  const yearStart = Date.UTC(d.getUTCFullYear(), 0, 1);
  return Math.ceil(((d.getTime() - yearStart) / 86_400_000 + 1) / 7);
}

// Week folders are notes titled "v" plus two digits, e.g. "v46".
export const WEEK_FOLDER_TITLE = /^v\d{2}$/i;

export const weekFolderTitle = (date: Date = new Date()): string => `v${String(isoWeek(date)).padStart(2, '0')}`;
