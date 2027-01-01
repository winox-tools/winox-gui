const dayMs = 86_400_000;
const recentDays = 7;
const dateFormat = new Intl.DateTimeFormat('ru-RU', {
  day: '2-digit',
  month: '2-digit',
  year: 'numeric',
  timeZone: 'UTC',
});

export function parseInstallDate(value) {
  const match = /^(\d{4})(\d{2})(\d{2})$/.exec(value ?? '');
  if (!match) return null;

  const [, year, month, day] = match.map(Number);
  const time = Date.UTC(year, month - 1, day);
  const date = new Date(time);
  if (
    date.getUTCFullYear() !== year ||
    date.getUTCMonth() !== month - 1 ||
    date.getUTCDate() !== day
  ) {
    return null;
  }
  return time;
}

export function formatInstallDate(time) {
  return time == null ? '—' : dateFormat.format(time);
}

export function isRecentInstall(time, today = new Date()) {
  if (time == null) return false;
  const localDay = Date.UTC(
    today.getFullYear(),
    today.getMonth(),
    today.getDate(),
  );
  const age = (localDay - time) / dayMs;
  return age >= 0 && age < recentDays;
}
